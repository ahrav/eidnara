#!/bin/bash
# Seat h258: the harness alone is moved, by its own update command where it has one. bash move.sh <p|o> <how...>
#   p update          : pi update (Pi's own command; it takes the newest release that pi.dev names)
#   p npm <version>   : npm install -g --ignore-scripts @earendil-works/pi-coding-agent@<version> (Pi has no command to go back)
#   o upgrade <version>: opencode upgrade <version> (OpenCode's own command)
S=/data/tsw/tmp/h258.i2UgIP
source /home/tsw/research/outside/rig/env.sh "$1" || exit 9
unset HTTPS_PROXY NODE_EXTRA_CA_CERTS
cd "$HOME" || exit 8
echo "--- before: $(date -u +%T)"
case "$1" in p) pi --version;; o) opencode --version;; esac
echo "--- the move: $*"
case "$1 $2" in
  "p update") pi update; echo "exit $?" ;;
  "p npm") npm install -g --ignore-scripts @earendil-works/pi-coding-agent@$3; echo "exit $?" ;;
  "o upgrade") opencode upgrade $3; echo "exit $?" ;;
  "o major") opencode upgrade --major; echo "exit $?" ;;
  "o npm") npm install -g opencode-ai@$3; echo "exit $?" ;;
  *) echo "no such move"; exit 7 ;;
esac
echo "--- behind: $(date -u +%T)"
case "$1" in p) pi --version; which pi;; o) opencode --version; which opencode;; esac
eidnara daemon status | head -n 3
