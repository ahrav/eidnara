#!/bin/sh
# A launcher of my own, as the README's paragraph on `ThroughProgram` has one: a call whose first argument is
# `gateway` and whose second is not `--seed` runs through the client's program, with the build's `eidnara-host` and
# the call's arguments behind the program's own; every other call goes to that `eidnara-host` unchanged.
if [ "$1" = gateway ] && [ "$2" != --seed ]; then
  exec bun run "$H569_FILTER" "$H569_HOST" "$@"
fi
exec "$H569_HOST" "$@"
