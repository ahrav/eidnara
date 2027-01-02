#!/bin/bash
# seat h714: release 1's own client program (the example client_filter of the tag) in a gateway's place before one
# build's eidnara-host, as the README's section on the pinned build words it: a call whose first argument is
# gateway and whose second is not --seed runs through the program, and every other call goes to the build unchanged.
if [ "$1" = gateway ] && [ "$2" != --seed ]; then
  exec "$H714_FILTER" "$H714_HOST" "$@"
fi
exec "$H714_HOST" "$@"
