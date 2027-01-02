#!/bin/bash
# seat h714: a launcher that stands before one build's eidnara-host and keeps, for each gateway that serves,
# its request lines, its answer lines and its log. Every other call goes to the build unchanged.
if [ "$1" = gateway ] && [ "$2" != --seed ]; then
  n="$H714_REC/g.$$.$(date +%s%N)"
  tee "$n.in" | "$H714_HOST" "$@" 2> >(tee "$n.err" >&2) | tee "$n.out"
  exit "${PIPESTATUS[1]}"
fi
exec "$H714_HOST" "$@"
