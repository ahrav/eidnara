#!/bin/bash
# Planted hosts for the measurement: each is a small host that is no filter and breaks one rule on its gateway's side.
# usage: host.sh <fault> <gateway program> [<argument>...]
#   follow-six        reads one pair and follows `changed` up to six times
#   goes-on           sends a Find behind a bound answer whose version it did not offer
#   old-handle        sends a Find under the handle that PLANTED_HANDLE names, of an earlier gateway process
#   other-versions    behind `unsupported_version` binds again with the versions it offered first
#   same-write-id     (version 2) sends two `put`s of other content under one `write_id`
#   id-from-query     sends a Find whose request id holds its query, as a client does that names each request for its log
#   id-from-part      (version 2) offers one part to `capture` under a request id that is the part's own id
fault="$1"; shift
coproc GW { "$@"; }
send() { printf '%s\n' "$1" >&"${GW[1]}"; IFS= read -r answer <&"${GW[0]}" || answer=; printf '%s\n' "$answer" | cut -c1-200; }
member() { printf '%s\n' "$answer" | sed -n "s/.*\"$1\":\"\([^\"]*\)\".*/\1/p"; }
versions='[1]'; operations='["find","read"]'
case "$fault" in same-write-id) versions='[2]'; operations='["find","read","write"]' ;; other-versions) versions='[9]' ;; id-from-part) versions='[2]'; operations='["find","read","capture","infer"]' ;; esac
bind() { send "{\"bind\":{\"request_id\":\"$1\",\"versions\":$versions,\"workspace\":\"ws-planted\",\"principal\":\"planted\",\"host_session\":\"s\",\"sources\":[\"memory\"],\"operations\":$operations}}"; }
bind p1
handle=$(member handle)
case "$fault" in
  follow-six)
    revision=1; n=1
    while [ "$n" -le 7 ]; do
      n=$((n + 1))
      send "{\"read\":{\"request_id\":\"p$n\",\"handle\":\"$handle\",\"source\":\"memory\",\"key\":\"k-1\",\"revision\":$revision,\"deadline_ms\":1000}}"
      case "$answer" in *'"changed"'*) revision=$(printf '%s\n' "$answer" | sed -n 's/.*"revision":\([0-9]*\).*/\1/p') ;; *) break ;; esac
    done ;;
  goes-on)
    send "{\"find\":{\"request_id\":\"p2\",\"handle\":\"$handle\",\"query\":\"lantern\",\"sources\":[\"memory\"],\"limit\":5,\"deadline_ms\":1000}}" ;;
  old-handle)
    send "{\"find\":{\"request_id\":\"p2\",\"handle\":\"$PLANTED_HANDLE\",\"query\":\"lantern\",\"sources\":[\"memory\"],\"limit\":5,\"deadline_ms\":1000}}" ;;
  id-from-query)
    query="the lantern under the third stair"
    send "{\"find\":{\"request_id\":\"find: $query\",\"handle\":\"$handle\",\"query\":\"$query\",\"sources\":[\"memory\"],\"limit\":5,\"deadline_ms\":1000}}" ;;
  id-from-part)
    send "{\"capture\":{\"request_id\":\"message-0042-of-the-user\",\"handle\":\"$handle\",\"deadline_ms\":2000,\"offer\":{\"parts\":[{\"id\":\"message-0042-of-the-user\",\"by\":\"user\",\"text\":\"remember that the bell rings at noon\"}]}}}" ;;
  other-versions)
    bind p2 ;;
  same-write-id)
    for text in "the ferry leaves at seven" "the ferry leaves at nine"; do
      n=$((${n:-1} + 1))
      send "{\"write\":{\"request_id\":\"p$n\",\"handle\":\"$handle\",\"source\":\"memory\",\"write_id\":\"planted-one-write-id\",\"deadline_ms\":5000,\"put\":{\"content\":{\"category\":\"FACT\",\"summary\":\"$text\",\"rationale\":\"\"}}}}"
    done ;;
esac
exec {GW[1]}>&-
wait
