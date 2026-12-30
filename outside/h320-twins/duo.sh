#!/bin/bash
# duo.sh <tag> <a.segments.json> <b.segments.json> <schedule file>: two twins in flight at once, their steps laid
# between each other by a schedule, the way a database's isolation tests step two sessions.
#
# A twin's file is a list of segments, each a list of piday steps. The twin opens its session, then waits at gate 1;
# behind each segment <n> it leaves the mark <x>.<n> and waits at gate <n+1>. The schedule is read line by line:
#   open                 wait until both twins have opened their session
#   go <x> <n>           let twin <x> (a or b) pass gate <n> and wait until it has done segment <n>
#   start <x> <n>        let twin <x> pass gate <n> and do not wait
#   done <x> <n>         wait until twin <x> has done segment <n>
#   both <n>             let both pass gate <n> in the same instant and wait for both
#   gate <x>             let the answers of twin <x>'s scripted extractor go (they wait from the start under H320_HELD=<x>|ab)
#   arrived <x> <k>      wait (30 s) until the <k>th extraction request has arrived at twin <x>'s model
#   stop <x> | cont <x>  SIGSTOP and SIGCONT to twin <x>'s process
#   kill <x>             SIGKILL to twin <x>'s process
#   restart              the daemon is stopped and started under both
#   sleep <seconds>
#   rows <name>          the rows of the two stores that hold a mark, into rows-<name>.txt
#   wire <x> <session> <json>   one request of a plugin's kind as twin <x> (its principal and directory), into wire.log
#   host <x> <args...>   the launcher's command under twin <x>'s data root, into host.log
#   ctl <word>           a command to fold.sh's fixture (echo, block, release, live, count), through the directory H320_CTL
#   end                  let both twins finish
# The twins (environment, with the defaults): H320_PA=ann H320_PB=bob (principals; `-` for none), H320_SA=main1
# H320_SB=main1 (session ids), H320_DA, H320_DB (project directories, default $SCR/w/acme/app), H320_RA, H320_RB (data
# roots, default one root named <tag>). Answers: $SCR/ans/<tag>/.
set -uo pipefail
. "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/env.sh"
tag="$1"; asteps="$2"; bsteps="$3"; schedule="$4"
PA="${H320_PA:-ann}"; PB="${H320_PB:-bob}"; SA="${H320_SA:-main1}"; SB="${H320_SB:-main1}"
DA="${H320_DA:-$SCR/w/acme/app}"; DB="${H320_DB:-$SCR/w/acme/app}"; RA="${H320_RA:-$tag}"; RB="${H320_RB:-$RA}"
out="$SCR/ans/$tag"; rm -rf "$out"; mkdir -p "$out/g"; g="$out/g"
# H320_NO_START=1: the daemon behind the root runs already and is not this script's to start or stop (fold.sh's fixture).
if [ "${H320_NO_START:-0}" != 1 ]; then for r in "$RA" "$RB"; do [ -d "$SCR/$r" ] || { mkdir -m 700 "$SCR/$r"; }; host "$r" status 2>/dev/null | grep -q '"state":"running"' || hstart "$r"; done; sleep 1; fi
t() { printf '%s %s\n' "$(date -u +%H:%M:%S.%3N)" "$*" >> "$out/order.log"; }
flat() { # <segments file> <letter>
  jq --arg x "$2" --arg g "$g" '[{touch: "\($g)/\($x).open"}, {hold: "\($g)/G1.\($x)"}] + ([to_entries[] | .value + [{touch: "\($g)/\($x).\(.key + 1)"}, {hold: "\($g)/G\(.key + 2).\($x)"}]] | add // [])' "$1"
}
flat "$asteps" a > "$out/a.steps.json"; flat "$bsteps" b > "$out/b.steps.json"
printf 'a\t%s\t%s\t%s\t%s\nb\t%s\t%s\t%s\t%s\n' "$PA" "$SA" "$DA" "$RA" "$PB" "$SB" "$DB" "$RB" > "$out/twins.tsv"
# H320_PRE=<program>: run with the answers directory ahead of the twins' start, as to lay a session file of a twin.
[ -n "${H320_PRE:-}" ] && "$H320_PRE" "$out"
held="${H320_HELD:-}"
launch() { # <letter> <principal> <session> <dir> <root>
  local x="$1" p="$2" s="$3" d="$4" r="$5" gate=""
  local own="H320_CONFIG_$(tr a-z A-Z <<< "$x")"   # H320_CONFIG_A, H320_CONFIG_B: members for one twin's configuration
  case "$held" in *"$x"*) gate="$g/gate-$x";; esac
  ( [ "$p" = - ] || export H320_PRINCIPAL="$p"; [ -n "${!own:-}" ] && export H320_CONFIG="${!own}"; [ -n "$gate" ] && export H320_GATE="$gate"; [ "${H320_STRACE:-0}" = 1 ] && export H320_PI_WRAP="strace -f -qq -y -s 256 -o $out/pi-$x.strace -e trace=$H320_TRACE"; H320_PIDFILE="$out/$x.pid" pi_day "$r" "$d" "$out/$x" "$s" "$out/$x.steps.json" ) > "$out/$x.log" 2>&1 &
}
launch a "$PA" "$SA" "$DA" "$RA"; ja=$!
launch b "$PB" "$SB" "$DB" "$RB"; jb=$!
sess() { [ "$1" = a ] && echo "$SA" || echo "$SB"; }
while IFS= read -r line || [ -n "$line" ]; do
  set -- $line; [ $# -eq 0 ] && continue
  case "$1" in
    \#*) ;;
    open) waitfile "$g/a.open" && waitfile "$g/b.open" && t "both open" || t "open: not both opened in 120 s" ;;
    go) touch "$g/G$3.$2"; waitfile "$g/$2.$3" && t "$2 did segment $3" || t "$2 did not finish segment $3 in 120 s" ;;
    start) touch "$g/G$3.$2"; t "$2 let into segment $3" ;;
    done) waitfile "$g/$2.$3" && t "$2 did segment $3" || t "$2 did not finish segment $3 in 120 s" ;;
    both) touch "$g/G$2.a" "$g/G$2.b"; waitfile "$g/a.$2" && waitfile "$g/b.$2" && t "both did segment $2" || t "segment $2: not both in 120 s" ;;
    gate) touch "$g/gate-$2"; t "the extractor of $2 let go" ;;
    arrived) waitfile "$out/$2/$(sess "$2").extract-arrived.$3" 30 && t "extraction request $3 is at the model of $2" || t "extraction request $3 did not arrive at the model of $2 in 30 s" ;;
    stop) kill -STOP "$(cat "$out/$2.pid")" && t "$2 stopped (SIGSTOP)" ;;
    cont) kill -CONT "$(cat "$out/$2.pid")" && t "$2 continued (SIGCONT)" ;;
    kill) kill -KILL "$(cat "$out/$2.pid")" && t "$2 killed (SIGKILL)" ;;
    restart) for r in $(printf '%s\n' "$RA" "$RB" | sort -u); do hstop "$r"; sleep 1; hstart "$r"; done; sleep 1; t "the daemon was stopped and started under both" ;;
    sleep) sleep "$2" ;;
    rows) for r in $(printf '%s\n' "$RA" "$RB" | sort -u); do "$TOOLS/rows.sh" "$SCR/$r" > "$out/rows-$2-$r.txt" 2>&1; done; t "rows dumped ($2)" ;;
    wire) x="$2"; s="$3"; shift 3; if [ "$x" = a ]; then p="$PA"; d="$DA"; r="$RA"; else p="$PB"; d="$DB"; r="$RB"; fi; [ "$p" = - ] && p=""
          answer="$(wire "$r" "$d" pi "$s" "$*" "$p" | cut -c1-600)"; printf '%s as %s on %s: %s\n  %s\n' "$(date -u +%H:%M:%S.%3N)" "$x" "$s" "$*" "$answer" >> "$out/wire.log"; t "wire as $x on $s: $* -> $(cut -c1-160 <<< "$answer")" ;;
    ctl) touch "$H320_CTL/$2"; waitfile "$H320_CTL/$2.done" 30 && t "fixture $2: $(cat "$H320_CTL/$2.done" | cut -c1-120)"; rm -f "$H320_CTL/$2.done" ;;
    host) x="$2"; shift 2; r="$RA"; [ "$x" = b ] && r="$RB"; { echo "\$ eidnara-host $* (as $x, root $r)"; host "$r" "$@" < /dev/null 2>&1; echo "exit=$?"; } >> "$out/host.log"; t "host as $x: $*" ;;
    end) for n in $(seq 1 40); do touch "$g/G$n.a" "$g/G$n.b"; done; touch "$g/gate-a" "$g/gate-b"; wait "$ja"; wait "$jb"; t "both ended" ;;
    *) t "unknown schedule word: $line" ;;
  esac
done < "$schedule"
for n in $(seq 1 40); do touch "$g/G$n.a" "$g/G$n.b"; done; touch "$g/gate-a" "$g/gate-b"; wait 2>/dev/null
if [ "${H320_ASK:-1}" = 1 ]; then H320_PA="$PA" H320_PB="$PB" H320_DA="$DA" H320_DB="$DB" H320_RA="$RA" H320_RB="$RB" "$TOOLS/ask2.sh" "$tag" > "$out/ask.log" 2>&1; t "readers asked"; fi
for r in $(printf '%s\n' "$RA" "$RB" | sort -u); do
  "$TOOLS/rows.sh" "$SCR/$r" > "$out/rows-end-$r.txt" 2>&1
  [ "${H320_NO_START:-0}" = 1 ] || { hstop "$r"; sleep 1; }
  "$TOOLS/scan.sh" "$SCR/$r" > "$out/scan-$r.tsv" 2>&1
  [ "${H320_KEEP:-0}" = 1 ] || [ "${H320_NO_START:-0}" = 1 ] || rm -rf "$SCR/$r"
done
"$TOOLS/requests.sh" "$out" "$SA" "$SB" > "$out/requests.tsv" 2>&1
"$TOOLS/count.sh" "$out" > "$out/counts.tsv" 2>&1
cat "$out/order.log"; cat "$out/a.log" "$out/b.log"
