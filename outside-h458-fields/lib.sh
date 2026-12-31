# seat h458: the helpers of every scenario. ROOT names the data root's directory under the scratch directory.
. /data/tsw/tmp/h458.eGXHmV/env.sh
W=/home/tsw/research/outside/runs.log
KDB() { echo "$XDG_DATA_HOME/eidnara/context/kernel/kernel.sqlite"; }
note() { echo "=== $* [$(date -u +%H:%M:%S)]" | tee -a $W; }
run() { echo "\$ $*" | tee -a $W; "$@" 2>&1 | tee -a $W; }
mem() { jq -c -n --arg s "$1" '{category:"RULE",summary:$s,rationale:"",source_kind:"user",lineage:"eidnara_memory"}'; }
# put <workspace> <name> <text>; correct <workspace> <object_id> <revision> <text>: one seeding statement, its answer printed
put() { local st; st=$(jq -c -n --arg w "$1" --arg n "$2" --argjson m "$(mem "$3")" '{workspace:$w,existing_project:false,write:{put:{name:$n,memory:$m}}}'); echo "\$ host gateway --seed '$st'" >> $W; host gateway --seed "$st" 2>&1 | tee -a $W; }
correct() { local st; st=$(jq -c -n --arg w "$1" --arg o "$2" --argjson r "$3" --argjson m "$(mem "$4")" '{workspace:$w,existing_project:false,write:{correct:{predecessor:{object_id:$o,revision:$r},memory:$m}}}'); echo "\$ host gateway --seed '$st'" >> $W; host gateway --seed "$st" 2>&1 | tee -a $W; }
BIND='{"versions":[1,2],"workspace":"ws-h","principal":"alice","host_session":"s-1","sources":["memory"],"operations":["find","read"]}'
CTX() { echo "$XDG_DATA_HOME/eidnara/context"; }
up() { host start --payload-dir "$tip/build" < /dev/null 2>&1 | jq -c '{command,ok,state,reason}' | tee -a $W; }
down() { host stop 2>&1 | jq -c '{command,ok,state,reason}' | tee -a $W; }
# fresh: a new, empty data root at the path of ROOT, started, with the seeding marker
fresh() { case "$XDG_DATA_HOME" in "$S"/k*) ;; *) echo "refusing $XDG_DATA_HOME"; return 1;; esac
  down >/dev/null 2>&1; rm -rf "$XDG_DATA_HOME"; mkdir -m 700 "$XDG_DATA_HOME"; up; touch "$XDG_DATA_HOME/eidnara/portable-seeding.marker"; }
# keep <name>: the README's copy of `context`, made with the daemon stopped; back <name>: that copy put in the place of `context`
keep() { down; rm -rf "$S/copy-$1"; cp -a "$(CTX)" "$S/copy-$1"; up; }
back() { down; rm -rf "$S/moved-away"; mv "$(CTX)" "$S/moved-away"; cp -a "$S/copy-$1" "$(CTX)"; rm -rf "$S/moved-away"; up; }
position() { pos position "$(KDB)" | tee -a $W; }
# pin: what the host keeps of the store; check: the three checks of the kept position against the store that now stands
pin() { pos position "$(KDB)" > "$S/host.pin"; echo "host keeps: $(cat $S/host.pin)" | tee -a $W; }
check() { local p="${1:-$S/host.pin}"; echo "\$ store_position check <kernel.sqlite> $(jq -r '[.store,.seq,.tx,.chain]|join(" ")' $p)" >> $W
  pos check "$(KDB)" $(jq -r '.store,.seq,.tx,.chain' "$p") | tee -a $W; }
# save: the pairs that the host keeps (key, revision, text), read once through a gateway
save() { : > "$S/host.pairs"; local k r t; while read -r k r; do
    t=$("$S/gw.sh" "$BIND" "read:$k:$r" | sed -n 's/^< //p' | sed -n 2p | jq -r '.content.summary // "?"'); printf '%s\t%s\t%s\n' "$k" "$r" "$t" >> "$S/host.pairs"; done
  echo "host keeps the pairs:" | tee -a $W; tee -a $W < "$S/host.pairs"; }
# readpairs: every kept pair read again under the same Bind; one line a pair with its class
readpairs() { local ops=() k r t; while IFS=$'\t' read -r k r t; do ops+=("read:$k:$r"); done < "$S/host.pairs"
  GWLOG="$S/gw.err" "$S/gw.sh" "$BIND" "${ops[@]}" > "$S/last.gw"; cat "$S/last.gw" >> $W
  sed -n 's/^< //p' "$S/last.gw" | sed -n 1p | jq -c '{bound:(.handle!=null),version,scope,refusal}' | tee -a $W
  local i=1 ans out txt cls same=0 silent=0 told=0
  while IFS=$'\t' read -r k r t; do i=$((i+1)); ans=$(sed -n 's/^< //p' "$S/last.gw" | sed -n "${i}p")
    out=$(jq -r '.outcome // .refusal // "?"' <<<"$ans"); txt=$(jq -r '.content.summary // ""' <<<"$ans")
    case "$out" in
      content) if [ "$txt" = "$t" ]; then cls="same"; same=$((same+1)); else cls="CONTENT, ANOTHER TEXT"; silent=$((silent+1)); fi ;;
      changed) local nk nr; nk=$(jq -r .key <<<"$ans"); nr=$(jq -r .revision <<<"$ans")
        txt=$("$S/gw.sh" "$BIND" "read:$nk:$nr" | tee -a $W | sed -n 's/^< //p' | sed -n 2p | jq -r '.content.summary // "?"'); cls="told changed, now revision $nr"; told=$((told+1)) ;;
      *) cls="told $out"; told=$((told+1)) ;;
    esac
    printf '  %s@%s kept "%s" | %s | "%s" | %s\n' "${k:4:6}" "$r" "$t" "$out" "$txt" "$cls" | tee -a $W
  done < "$S/host.pairs"
  echo "  pairs: $same as kept, $told told (changed or missing), $silent answered content with another text" | tee -a $W; }
# surfaces <tag>: what a host can read of the store today: Bind's answer (the handle aside), the gateway's line of the bound Bind (the two times aside), and host status
surfaces() { : > "$S/gw1.err"; GWLOG="$S/gw1.err" "$S/gw.sh" "$BIND" | sed -n 's/^< //p' | sed -n 1p > "$S/surf-$1.txt"
  grep '"outcome":"bound"' "$S/gw1.err" | sed -E 's/"(duration_us|wait_us)":[0-9]+/"\1":N/g' >> "$S/surf-$1.txt"; host status >> "$S/surf-$1.txt"
  echo "surfaces $1: sha256 $(sha256sum < "$S/surf-$1.txt" | cut -c1-16) of $(wc -c < "$S/surf-$1.txt") bytes" | tee -a $W; }
# mput / mcorrect: as put and correct, for the workspace that MAP names (the members of a seeding statement beside `write`)
mput() { local st; st=$(jq -c -n --argjson w "$MAP" --arg n "$1" --argjson m "$(mem "$2")" '$w + {write:{put:{name:$n,memory:$m}}}'); echo "\$ host gateway --seed '$st'" >> $W; host gateway --seed "$st" 2>&1 | tee -a $W; }
mcorrect() { local st; st=$(jq -c -n --argjson w "$MAP" --arg o "$1" --argjson r "$2" --argjson m "$(mem "$3")" '$w + {write:{correct:{predecessor:{object_id:$o,revision:$r},memory:$m}}}'); echo "\$ host gateway --seed '$st'" >> $W; host gateway --seed "$st" 2>&1 | tee -a $W; }
