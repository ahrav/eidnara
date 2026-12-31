#!/bin/sh
# The outside seat h449's start of one arm, in OpenCode or with `--harness pi` in Pi, with a chosen set of the defaults
# turned off, through the outside seat h419's `one.sh`, its overlay hook and its day.
#   defaults.sh <scratch> <name of 10 bytes> <letters of the defaults to turn off, or - for none> [arguments of run.ts ...]
# The defaults, each on where a person changed nothing (a member of the configuration's schema that is true, or a tool
# that the plugin offers):
#   a commit_cluster_trigger.enabled   b system_prompt_injection.enabled   c temporal_awareness
#   d compaction.enabled (with eidnara_reduce)   e todowrite.enabled   f todowrite.overlay
#   g memory.auto_inject.enabled   h memory.auto_promote   i memory.auto_capture   j memory.auto_search.enabled
#   k the tool eidnara_search   l the tool eidnara_memory   m the tool eidnara_note
set -u
S=$1; NAME=$2; OFF=$3; shift 3
K=$(cd "$(dirname "$0")" && pwd)
HARNESS=opencode
case " $* " in *" --harness pi "*) HARNESS=pi ;; esac
has() { case "$OFF" in *"$1"*) return 0 ;; esac; return 1; }
OVERLAY=""
add() { OVERLAY="${OVERLAY:+$OVERLAY,}$1"; }
MEMORY=""
mem() { MEMORY="${MEMORY:+$MEMORY,}$1"; }
TODO=""
todo() { TODO="${TODO:+$TODO,}$1"; }
TOOLS=""
NAMES=""
WITHOUT=""
off() {
    TOOLS="${TOOLS:+$TOOLS,}\"$1\":false"
    NAMES="${NAMES:+$NAMES,}$1"
    WITHOUT="${WITHOUT:+$WITHOUT,}$1"
}
has a && add '"commit_cluster_trigger":{"enabled":false}'
has b && add '"system_prompt_injection":{"enabled":false}'
has c && add '"temporal_awareness":false'
has d && { add '"compaction":{"enabled":false}'; WITHOUT="${WITHOUT:+$WITHOUT,}eidnara_reduce"; }
has e && todo '"enabled":false'
has f && todo '"overlay":false'
has g && mem '"auto_inject":{"enabled":false}'
has h && { mem '"auto_promote":false'; export H419_NO_CAPTURE_WAIT=1; }
has i && { mem '"auto_capture":false'; export H419_NO_CAPTURE_WAIT=1; }
has j && mem '"auto_search":{"enabled":false}'
has k && off eidnara_search
has l && off eidnara_memory
has m && off eidnara_note
[ -n "$TODO" ] && add "\"todowrite\":{$TODO}"
[ -n "$MEMORY" ] && add "\"memory\":{$MEMORY}"
[ -n "$OVERLAY" ] && export H419_OVERLAY="{$OVERLAY}"
if [ "$HARNESS" = pi ]; then
    # In Pi the plugin offers `todowrite` itself, and Pi's denylist is the harness's own tool switch.
    has e && WITHOUT="${WITHOUT:+$WITHOUT,}todowrite"
    [ -n "$NAMES" ] && export H449_PI_ARGS="[\"--exclude-tools\",\"$NAMES\"]"
elif [ -n "$TOOLS" ]; then
    set -- "$@" --project-file "opencode.jsonc={\"tools\":{$TOOLS}}"
fi
set -- "$@" ${WITHOUT:+--without "$WITHOUT"}
exec "$K/../h419-system/one.sh" "$S" "$NAME" "$@"
