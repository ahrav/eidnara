#!/bin/sh
# launcher.sh: stands in the place of the build's launcher for portable-conformance's BuildProvider::new.
# The gateway's serving mode runs through filter.ts in front of the build's own gateway; every other command
# (start, stop, status, search status, gateway --seed) is the build's own.
# REAL_HOST names the build's eidnara-host and FILTER names filter.ts; both are set in Launch.env.
if [ "$1" = gateway ]; then
  for arg in "$@"; do
    if [ "$arg" = --seed ]; then exec "$REAL_HOST" "$@"; fi
  done
  exec /usr/bin/bun run "$FILTER" "$REAL_HOST" "$@"
fi
exec "$REAL_HOST" "$@"
