#!/bin/sh
# A launcher that puts this host's program in the gateway's place, as the README's section on the pinned build
# gives it: a call whose first argument is `gateway` and whose second is not `--seed` runs through the program,
# with the build's `eidnara-host` and the call's arguments behind the program's own; every other call goes to
# that `eidnara-host` unchanged. H325_BUILD names the unpacked build's launcher, H325_HOST this host's directory.
if [ "$1" = gateway ] && [ "$2" != --seed ]; then
  exec bun run "$H325_HOST/src/filter.ts" "$H325_BUILD" "$@"
fi
exec "$H325_BUILD" "$@"
