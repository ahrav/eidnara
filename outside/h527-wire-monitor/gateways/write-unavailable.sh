#!/bin/sh
# A scripted gateway for the measurement. It binds version 2 with a capability of `memory` that lists `write`, and
# answers a `write` `unavailable` UNAVAILABLE_TIMES times (2 where unset) and then `written`. With SILENT=1 it gives a
# `write` no answer at all and reads on.
member() { printf '%s\n' "$line" | sed -n "s/.*\"$1\":\"\([^\"]*\)\".*/\1/p"; }
left=${UNAVAILABLE_TIMES:-2}
while IFS= read -r line; do
  id=$(member request_id)
  case "$line" in
    '{"bind"'*)
      printf '{"request_id":"%s","version":2,"handle":"write-unavailable-handle-01","capabilities":[{"source":"memory","operations":["find","read","write"],"retention":"durable"}],"scope":{"workspace":"%s","principal":"%s"}}\n' "$id" "$(member workspace)" "$(member principal)" ;;
    '{"write"'*)
      if [ -n "${SILENT:-}" ]; then
        :
      elif [ "$left" -gt 0 ]; then
        left=$((left - 1))
        printf '{"request_id":"%s","outcome":"unavailable"}\n' "$id"
      else
        printf '{"request_id":"%s","outcome":"written","key":"k-9","revision":1}\n' "$id"
      fi ;;
    *) printf '{"request_id":"%s","refusal":"malformed_request"}\n' "$id" ;;
  esac
done
