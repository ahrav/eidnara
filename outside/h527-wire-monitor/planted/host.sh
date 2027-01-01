#!/bin/bash
# Planted hosts for the measurement: each is a small host that is no filter and breaks one rule on its gateway's side.
# usage: host.sh <fault> <gateway program> [<argument>...]
#   keeps             the control: a Bind, a Find, a Read and at most three follows of `changed`
#   refused-line      sends a Find whose `limit` is 33
#   reuse-id          sends two Reads under one request id
#   id-from-handle    (version 2) sends a Read whose request id begins with the handle
#   id-from-query     sends a Find whose request id holds its query, as a client does that names each request for its log
#   id-from-part      (version 2) offers one part to `capture` under a request id that is the part's own id
#   ungated-write     sends a `write` on a binding of version 1
#   goes-on           sends a Find behind a bound answer whose version it did not offer
#   follow-six        reads one pair and follows `changed` up to six times
#   same-write-id     (version 2) sends two `put`s of other content under one `write_id`
#   old-handle        sends a Find under the handle that PLANTED_HANDLE names, of an earlier gateway process
#   find-first        sends a Find ahead of its Bind
#   resend-denied     sends a Read again behind its `denied`
#   resend-early      writes one Read twice, the second ahead of the first one's answer
#   second-reach      (version 2) sends a second `reach` behind a `reached`
#   other-versions    behind `unsupported_version` binds again with the versions it offered first
fault="$1"; shift
coproc GW { "$@"; }
write() { printf '%s\n' "$1" >&"${GW[1]}"; }
answer() { IFS= read -r answer <&"${GW[0]}" || answer=; printf '%s\n' "$answer" | cut -c1-200; }
send() { write "$1"; answer; }
member() { printf '%s\n' "$answer" | sed -n "s/.*\"$1\":\"\([^\"]*\)\".*/\1/p"; }
find() { send "{\"find\":{\"request_id\":\"$1\",\"handle\":\"$2\",\"query\":\"lantern\",\"sources\":[\"memory\"],\"limit\":${3:-5},\"deadline_ms\":1000}}"; }
read_line() { printf '{"read":{"request_id":"%s","handle":"%s","source":"memory","key":"k-1","revision":%s,"deadline_ms":1000}}' "$1" "$handle" "${2:-1}"; }
versions='[1]'; operations='["find","read"]'; sources='["memory"]'
case "$fault" in
  same-write-id) versions='[2]'; operations='["find","read","write"]' ;;
  id-from-handle) versions='[2]' ;;
  id-from-part) versions='[2]'; operations='["find","read","capture","infer"]' ;;
  second-reach) versions='[2]'; operations='["find","read","reach"]'; sources='["memory","team"]' ;;
  other-versions) versions='[9]' ;;
esac
bind() { send "{\"bind\":{\"request_id\":\"$1\",\"versions\":$versions,\"workspace\":\"ws-planted\",\"principal\":\"planted\",\"host_session\":\"s\",\"sources\":$sources,\"operations\":$operations}}"; }
[ "$fault" = find-first ] && find p0 no-handle-yet
bind p1
handle=$(member handle)
case "$fault" in
  keeps)
    find p2 "$handle"
    revision=1; n=2
    while [ "$n" -le 5 ]; do
      n=$((n + 1))
      send "$(read_line "p$n" "$revision")"
      case "$answer" in *'"changed"'*) revision=$(printf '%s\n' "$answer" | sed -n 's/.*"revision":\([0-9]*\).*/\1/p') ;; *) break ;; esac
    done ;;
  refused-line) find p2 "$handle" 33 ;;
  reuse-id) send "$(read_line p2)"; send "$(read_line p2 2)" ;;
  id-from-handle) send "$(read_line "$handle-1")" ;;
  ungated-write)
    send "{\"write\":{\"request_id\":\"p2\",\"handle\":\"$handle\",\"source\":\"memory\",\"write_id\":\"planted-ungated\",\"deadline_ms\":1000,\"put\":{\"content\":{\"category\":\"FACT\",\"summary\":\"a planted write\",\"rationale\":\"\"}}}}" ;;
  follow-six)
    revision=1; n=1
    while [ "$n" -le 7 ]; do
      n=$((n + 1))
      send "$(read_line "p$n" "$revision")"
      case "$answer" in *'"changed"'*) revision=$(printf '%s\n' "$answer" | sed -n 's/.*"revision":\([0-9]*\).*/\1/p') ;; *) break ;; esac
    done ;;
  goes-on) find p2 "$handle" ;;
  old-handle) find p2 "$PLANTED_HANDLE" ;;
  id-from-query)
    query="the lantern under the third stair"
    send "{\"find\":{\"request_id\":\"find: $query\",\"handle\":\"$handle\",\"query\":\"$query\",\"sources\":[\"memory\"],\"limit\":5,\"deadline_ms\":1000}}" ;;
  id-from-part)
    send "{\"capture\":{\"request_id\":\"message-0042-of-the-user\",\"handle\":\"$handle\",\"deadline_ms\":2000,\"offer\":{\"parts\":[{\"id\":\"message-0042-of-the-user\",\"by\":\"user\",\"text\":\"remember that the bell rings at noon\"}]}}}" ;;
  resend-denied) send "$(read_line p2)"; send "$(read_line p3)" ;;
  resend-early) write "$(read_line p2)"; write "$(read_line p3)"; answer; answer ;;
  second-reach)
    for n in 2 3; do
      send "{\"reach\":{\"request_id\":\"p$n\",\"handle\":\"$handle\",\"sources\":[{\"source\":\"team\",\"workspace\":\"ws-team\"}]}}"
    done ;;
  other-versions) bind p2 ;;
  same-write-id)
    for text in "the ferry leaves at seven" "the ferry leaves at nine"; do
      n=$((${n:-1} + 1))
      send "{\"write\":{\"request_id\":\"p$n\",\"handle\":\"$handle\",\"source\":\"memory\",\"write_id\":\"planted-one-write-id\",\"deadline_ms\":5000,\"put\":{\"content\":{\"category\":\"FACT\",\"summary\":\"$text\",\"rationale\":\"\"}}}}"
    done ;;
esac
exec {GW[1]}>&-
wait
