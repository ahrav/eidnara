#!/bin/bash
# cost.sh ARR K REP
#   ARR=each : K organizations as the documents prescribe today: K data roots and K daemons, one bound gateway each.
#   ARR=one  : K organizations on ONE data root and ONE daemon: K gateways, each launched for an organization of its
#              own (EIDNARA_ORGANIZATION=org<i>), all bound at once.
#   ARR=seq  : as `one`, with the K gateways one after the other (bind, find, end), so that K can pass the daemon's
#              bound of connections.
# Every organization sends the same lines: the workspace `main`, the principal `admin`, the host session `s-1`, the note
# `launch`. The daemon is the tip's release build under its production payload, started as the README's walk of the
# contract's build starts it. The gateways are $GBIN (the tip's release build for `each`, the prototype's for the others).
# Output: TSV rows on standard output, `daemon` rows and one `sum` row; the data roots are removed at the end.
set -u
arr="$1"; K="$2"; rep="$3"
S=/data/tsw/tmp/h443.hxwF8f
PAY="$S/payload-tip"
L="$PAY/payload/bin/eidnara-host"
DIGEST=$(head -c -1 "$PAY/payload-manifest.json" | sha256sum | cut -d ' ' -f 1)
GBIN="${GBIN:-$L}"
W="$S/c/$arr-$K-$rep"
rm -rf "$W"; mkdir -p "$W"
BIND='{"bind":{"request_id":"b-1","versions":[1,2],"workspace":"main","principal":"admin","host_session":"s-1","sources":["memory"],"operations":["find","read"]}}'
now_ms() { echo $(( $(date +%s%N) / 1000000 )); }
envfor() { # envfor ROOTINDEX [ORG] : prints nothing; sets the array `envv`
  local i="$1"; local org="${2:-}"
  envv=(env -i "XDG_DATA_HOME=$W/r$i" "XDG_CONFIG_HOME=$W/c$i" "HOME=$W/h$i")
  if [ -n "$org" ]; then envv+=("EIDNARA_ORGANIZATION=$org"); fi
}
start_daemon() { # start_daemon i : starts the daemon of root i; sets start_ms
  local i="$1"
  mkdir -p "$W/c$i" "$W/h$i"; mkdir -m 700 "$W/r$i"
  envfor "$i"
  local t0; t0=$(now_ms)
  "${envv[@]}" "$L" start --payload-dir "$PAY" --payload-manifest-digest "$DIGEST" < /dev/null > "$W/start$i.json" 2> "$W/start$i.err"
  local st=$?
  start_ms=$(( $(now_ms) - t0 ))
  last_started=$(now_ms)
  if [ $st -ne 0 ]; then echo "start of root $i failed ($st): $(head -c 300 "$W/start$i.json")" >&2; fi
  touch "$W/r$i/eidnara/portable-seeding.marker"
}
seed() { # seed i org text : writes the note `launch`; sets seed_ms and seed_out
  local i="$1"; local org="$2"; local text="$3"
  envfor "$i" "$org"
  local st='{"workspace":"main","existing_project":false,"write":{"put":{"name":"launch","memory":{"category":"DECISION","summary":"'"$text"'","rationale":"","source_kind":"assistant","lineage":"eidnara_memory"}}}}'
  local t0; t0=$(now_ms)
  local try
  for try in $(seq 1 120); do
    seed_out=$("${envv[@]}" "$GBIN" gateway --seed "$st" 2>&1)
    case "$seed_out" in *store_starting*|*unavailable*) sleep 0.25 ;; *) break ;; esac
  done
  seed_ms=$(( $(now_ms) - t0 ))
}
bind_gateway() { # bind_gateway g i org : starts gateway g on root i for org, sends Bind; sets bind_ms, bind_out
  local g="$1"; local i="$2"; local org="$3"
  envfor "$i" "$org"
  mkfifo "$W/g$g.in"
  local t0; t0=$(now_ms)
  ( "${envv[@]}" "$GBIN" gateway < "$W/g$g.in" > "$W/g$g.out" 2> "$W/g$g.err" & echo $! > "$W/g$g.pid" )
  local fd
  exec {fd}> "$W/g$g.in"
  gfd[$g]=$fd
  printf '%s\n' "$BIND" >&"$fd"
  await_lines "$W/g$g.out" 1 20000
  bind_ms=$(( $(now_ms) - t0 ))
  bind_out=$(head -n 1 "$W/g$g.out")
}
await_lines() { # await_lines FILE N TIMEOUT_MS
  local f="$1"; local n="$2"; local limit="$3"; local t0; t0=$(now_ms)
  while [ "$(wc -l < "$f" 2>/dev/null || echo 0)" -lt "$n" ]; do
    if [ $(( $(now_ms) - t0 )) -gt "$limit" ]; then return 1; fi
    sleep 0.005
  done
}
find_on() { # find_on g : sends one Find on gateway g; sets find_ms, find_out
  local g="$1"
  local handle; handle=$(head -n 1 "$W/g$g.out" | jq -r '.handle // empty')
  if [ -z "$handle" ]; then find_ms=-1; find_out="(not bound)"; return; fi
  local t0; t0=$(now_ms)
  printf '{"find":{"request_id":"f-1","handle":"%s","query":"release","sources":["memory"],"limit":8,"deadline_ms":5000}}\n' "$handle" >&"${gfd[$g]}"
  await_lines "$W/g$g.out" 2 10000
  find_ms=$(( $(now_ms) - t0 ))
  find_out=$(sed -n 2p "$W/g$g.out")
}
end_gateway() { # end_gateway g : closes the gateway's input and waits for its exit
  local g="$1"; local fd="${gfd[$g]}"
  exec {fd}>&-
  local pid; pid=$(cat "$W/g$g.pid")
  tail --pid="$pid" -f /dev/null 2>/dev/null
}
daemon_pid() { jq -r .pid "$W/r$1/eidnara/run/host-lifecycle.json"; }
cpu_ticks() { awk '{print $14+$15}' "/proc/$1/stat"; }
sample() { # sample i label : one TSV row of the daemon of root i
  local i="$1"; local label="$2"; local pid; pid=$(daemon_pid "$i")
  local rss anon file shm pss pssanon pssfile pssshm thr fds bytes
  rss=$(awk '/^VmRSS/{print $2}' /proc/$pid/status); anon=$(awk '/^RssAnon/{print $2}' /proc/$pid/status)
  file=$(awk '/^RssFile/{print $2}' /proc/$pid/status); shm=$(awk '/^RssShmem/{print $2}' /proc/$pid/status)
  pss=$(awk '/^Pss:/{print $2}' /proc/$pid/smaps_rollup); pssanon=$(awk '/^Pss_Anon:/{print $2}' /proc/$pid/smaps_rollup)
  pssfile=$(awk '/^Pss_File:/{print $2}' /proc/$pid/smaps_rollup); pssshm=$(awk '/^Pss_Shmem:/{print $2}' /proc/$pid/smaps_rollup)
  thr=$(awk '/^Threads/{print $2}' /proc/$pid/status); fds=$(ls /proc/$pid/fd | wc -l)
  bytes=$(du -sb "$W/r$i" | cut -f1)
  printf 'daemon\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\n' "$arr" "$K" "$rep" "$label" "$i" "$rss" "$anon" "$file" "$shm" "$pss" "$pssanon" "$pssfile" "$pssshm" "$thr" "$fds" "$bytes"
}
pss_of() { awk '/^Pss:/{print $2}' "/proc/$1/smaps_rollup" 2>/dev/null || echo 0; }
word_of() { printf '%s' "$1" | jq -r 'if .handle then "bound" else (.refusal // "no-answer") end' 2>/dev/null || echo "no-answer"; }
declare -a gfd
roots=1
if [ "$arr" = each ]; then roots=$K; fi
# 1. the daemons
start_sum=0
for i in $(seq 1 "$roots"); do
  start_daemon "$i"
  start_sum=$(( start_sum + start_ms ))
  printf 'start\t%s\t%s\t%s\t%s\t%s\n' "$arr" "$K" "$rep" "$i" "$start_ms"
done
# 2. each organization writes its note `launch`; the first write also waits for the store to answer
seed_sum=0
for o in $(seq 1 "$K"); do
  if [ "$arr" = each ]; then seed "$o" "" "org$o launches the release in month $o"; else seed 1 "org$o" "org$o launches the release in month $o"; fi
  seed_sum=$(( seed_sum + seed_ms ))
  printf 'seed\t%s\t%s\t%s\t%s\t%s\t%s\n' "$arr" "$K" "$rep" "$o" "$seed_ms" "$seed_out"
done
pss_idle=0; thr=0; fds=0; bytes=0
for i in $(seq 1 "$roots"); do
  sample "$i" idle
  pid=$(daemon_pid "$i")
  pss_idle=$(( pss_idle + $(pss_of "$pid") ))
  thr=$(( thr + $(awk '/^Threads/{print $2}' /proc/$pid/status) ))
  fds=$(( fds + $(ls /proc/$pid/fd | wc -l) ))
  bytes=$(( bytes + $(du -sb "$W/r$i" | cut -f1) ))
done
# 3. the gateways
bound=0; refused=0; pss_bound=0; pss_settled=0; gw_pss=0; bind_sum=0; find_sum=0; found=0; ticks=0
if [ "$arr" = seq ]; then
  for o in $(seq 1 "$K"); do
    bind_gateway "$o" 1 "org$o"
    w=$(word_of "$bind_out")
    if [ "$w" = bound ]; then bound=$(( bound + 1 )); else refused=$(( refused + 1 )); fi
    find_on "$o"
    n=$(printf '%s' "$find_out" | jq -r '.results | length' 2>/dev/null || echo -1)
    printf 'gateway\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\n' "$arr" "$K" "$rep" "$o" "$bind_ms" "$w" "$find_ms" "$n"
    bind_sum=$(( bind_sum + bind_ms )); find_sum=$(( find_sum + find_ms )); if [ "$n" = 1 ]; then found=$(( found + 1 )); fi
    end_gateway "$o"
  done
else
  for o in $(seq 1 "$K"); do
    if [ "$arr" = each ]; then bind_gateway "$o" "$o" ""; else bind_gateway "$o" 1 "org$o"; fi
    w=$(word_of "$bind_out")
    if [ "$w" = bound ]; then bound=$(( bound + 1 )); else refused=$(( refused + 1 )); fi
    bind_sum=$(( bind_sum + bind_ms ))
    gword[$o]=$w; gbind[$o]=$bind_ms
  done
  for i in $(seq 1 "$roots"); do
    sample "$i" bound
    pss_bound=$(( pss_bound + $(pss_of "$(daemon_pid "$i")") ))
  done
  for o in $(seq 1 "$K"); do
    gp=$(cat "$W/g$o.pid")
    if [ -d "/proc/$gp" ]; then gw_pss=$(( gw_pss + $(pss_of "$gp") )); fi
  done
  before=0
  for i in $(seq 1 "$roots"); do before=$(( before + $(cpu_ticks "$(daemon_pid "$i")") )); done
  rest=$(( 30000 - ( $(now_ms) - last_started ) ))
  if [ "$rest" -gt 0 ]; then sleep "$(printf '%d.%03d' $(( rest / 1000 )) $(( rest % 1000 )))"; fi
  before=0
  for i in $(seq 1 "$roots"); do before=$(( before + $(cpu_ticks "$(daemon_pid "$i")") )); done
  sleep 10
  after=0
  for i in $(seq 1 "$roots"); do after=$(( after + $(cpu_ticks "$(daemon_pid "$i")") )); done
  ticks=$(( after - before ))
  for i in $(seq 1 "$roots"); do
    sample "$i" settled
    pss_settled=$(( pss_settled + $(pss_of "$(daemon_pid "$i")") ))
  done
  for o in $(seq 1 "$K"); do
    find_on "$o"
    n=$(printf '%s' "$find_out" | jq -r '.results | length' 2>/dev/null || echo -1)
    printf 'gateway\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\n' "$arr" "$K" "$rep" "$o" "${gbind[$o]}" "${gword[$o]}" "$find_ms" "$n"
    if [ "$find_ms" -ge 0 ]; then find_sum=$(( find_sum + find_ms )); fi
    if [ "$n" = 1 ]; then found=$(( found + 1 )); fi
  done
  # The last first: a later gateway inherited the write ends of the earlier ones' inputs.
  for o in $(seq "$K" -1 1); do end_gateway "$o"; done
fi
# 4. stop the daemons
stop_sum=0
for i in $(seq 1 "$roots"); do
  envfor "$i"
  t0=$(now_ms)
  "${envv[@]}" "$L" stop < /dev/null > "$W/stop$i.json" 2>&1
  stop_sum=$(( stop_sum + $(now_ms) - t0 ))
done
printf 'sum\t%s\t%s\t%s\tdaemons=%s\tstart_ms=%s\tseed_ms=%s\tpss_idle_kb=%s\tpss_bound_kb=%s\tpss_settled_kb=%s\tgw_pss_kb=%s\tthreads=%s\tfds=%s\tbytes=%s\tbound=%s\trefused=%s\tbind_ms=%s\tfind_ms=%s\tfound=%s\tcpu_ticks_10s=%s\tstop_ms=%s\n' \
  "$arr" "$K" "$rep" "$roots" "$start_sum" "$seed_sum" "$pss_idle" "$pss_bound" "$pss_settled" "$gw_pss" "$thr" "$fds" "$bytes" "$bound" "$refused" "$bind_sum" "$find_sum" "$found" "$ticks" "$stop_sum"
rm -rf "$W"
