#!/bin/bash
# org.sh <tag>: two organizations on one machine and one login, a data root and a daemon each, in flight at once. Every
# name is equal byte for byte: the project directory, the principal (pat), the harness, the session id (main1), the
# tool call ids, the workspace id of the readers. The marks differ (mirk, dovo). Both daemons and both Pi processes
# run under `strace -f`; shared.sh lists the places that both named.
set -uo pipefail
. "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/env.sh"
tag="$1"; ra="$tag-1"; rb="$tag-2"
for r in "$ra" "$rb"; do rm -rf "$SCR/$r"; mkdir -m 700 "$SCR/$r"; done
mkdir -p "$SCR/trace"
hstart_traced "$ra" "$SCR/trace/$tag.daemon-a.strace"; hstart_traced "$rb" "$SCR/trace/$tag.daemon-b.strace"
for r in "$ra" "$rb"; do for i in $(seq 1 100); do host "$r" status 2>/dev/null | grep -q '"state":"running"' && break; sleep 0.2; done; done
H320_STRACE=1 H320_PA=pat H320_PB=pat H320_RA="$ra" H320_RB="$rb" "$TOOLS/duo.sh" "$tag" "$TOOLS/meetings/org.a.json" "$TOOLS/meetings/org.b.json" "$TOOLS/meetings/roots-once.sched"
sleep 1; wait
out="$SCR/ans/$tag"
mv "$SCR/trace/$tag.daemon-a.strace" "$out/daemon-a.strace"; mv "$SCR/trace/$tag.daemon-b.strace" "$out/daemon-b.strace"
"$TOOLS/shared.sh" "$out" "$ra" "$rb" | tee "$out/facts.txt"
