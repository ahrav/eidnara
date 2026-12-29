#!/bin/bash
# Seat h258: the daemon is stopped, as a restart of the machine leaves it (README's step 3 of an update). bash stop.sh <p|o>
source /home/tsw/research/outside/rig/env.sh "$1" || exit 9
cd "$HOME" || exit 8
echo "--- $(date -u +%T) eidnara daemon stop"
eidnara daemon stop; echo "exit $?"
eidnara daemon status | head -n 2
ls "$HOME/.local/share/eidnara" 2>/dev/null
