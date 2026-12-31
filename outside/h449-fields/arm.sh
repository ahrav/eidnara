#!/bin/sh
# The outside seat h449's start of one arm of a lattice: the comparison's arm `eidnara` with a chosen subset of six
# switches on, through the outside seat h419's `one.sh`, its overlay hook and its day.
#   arm.sh <scratch> <prefix of 3 bytes> <six bits> [further arguments of h419's run.ts, as --harness pi ...]
# The six bits stand in this order, 1 for on and 0 for off:
#   T  tool access        `eidnara_search` offered (off: the harness's own tool switch, which is OpenCode's `tools`
#                         in the project's opencode.jsonc and Pi's `--tools -<name>` at each session's opening)
#   W  memory writes      `eidnara_memory` offered (off: the same switch)
#   C  automatic capture  memory.auto_capture
#   H  history editing    compaction.enabled (off: `eidnara_reduce` is not offered either)
#   B  the block          memory.auto_inject.enabled
#   N  the search hint    memory.auto_search.enabled
# A run's name is the prefix, a dash and the bits, 10 bytes, since a request holds its arm's path and the token
# figures are the driver's estimate from the requests' bytes.
set -u
S=$1; PREFIX=$2; BITS=$3; shift 3
K=$(cd "$(dirname "$0")" && pwd)
HARNESS=opencode
case " $* " in *" --harness pi "*) HARNESS=pi ;; esac
bit() { printf '%s' "$BITS" | cut -c"$1"; }
OVERLAY=""
add() { OVERLAY="${OVERLAY:+$OVERLAY,}$1"; }
MEMORY=""
mem() { MEMORY="${MEMORY:+$MEMORY,}$1"; }
TOOLS=""
PI_MINUS=""
PI_NAMES=""
WITHOUT=""
off() {
    TOOLS="${TOOLS:+$TOOLS,}\"$1\":false"
    PI_MINUS="${PI_MINUS:+$PI_MINUS,}-$1"
    PI_NAMES="${PI_NAMES:+$PI_NAMES,}$1"
    WITHOUT="${WITHOUT:+$WITHOUT,}$1"
}
[ "$(bit 1)" = 0 ] && off eidnara_search
[ "$(bit 2)" = 0 ] && off eidnara_memory
[ "$(bit 3)" = 0 ] && { mem '"auto_capture":false'; export H419_NO_CAPTURE_WAIT=1; }
[ "$(bit 4)" = 0 ] && { add '"compaction":{"enabled":false}'; WITHOUT="${WITHOUT:+$WITHOUT,}eidnara_reduce"; }
[ "$(bit 5)" = 0 ] && mem '"auto_inject":{"enabled":false}'
[ "$(bit 6)" = 0 ] && mem '"auto_search":{"enabled":false}'
[ -n "$MEMORY" ] && add "\"memory\":{$MEMORY}"
[ -n "$OVERLAY" ] && export H419_OVERLAY="{$OVERLAY}"
set -- "$@" ${WITHOUT:+--without "$WITHOUT"}
if [ -n "$TOOLS" ] && [ "$HARNESS" = pi ]; then
    # Pi's denylist, or with H449_PI_SWITCH=tools the switch that the plugin's notice names, `--tools -<name>`.
    if [ "${H449_PI_SWITCH:-exclude}" = tools ]; then
        export H449_PI_ARGS="[\"--tools\",\"$PI_MINUS\"]"
    else
        export H449_PI_ARGS="[\"--exclude-tools\",\"$PI_NAMES\"]"
    fi
elif [ -n "$TOOLS" ]; then
    set -- "$@" --project-file "opencode.jsonc={\"tools\":{$TOOLS}}"
fi
exec "$K/../h419-system/one.sh" "$S" "$PREFIX-$BITS" "$@"
