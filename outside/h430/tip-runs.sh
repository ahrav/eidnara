#!/bin/bash
# Outside seat h430: the runs of record on the build that the README's Install block makes at the tip (install-build.sh).
here=$(cd "$(dirname "$0")" && pwd)
checkout=$(cd "$here/../.." && pwd)
S=${H430_SCRATCH:?name a scratch directory of your own in H430_SCRATCH}
F=$checkout/crates/portable-conformance
C=$here/cases
cd "$here" || exit 1
./run.sh pub-v1-tip tip $F/fixtures
./run.sh pub-v2-tip tip $F/fixtures-version-2
./run.sh pub-v1-tip-through-relay tip $F/fixtures /usr/bin/bun run "$here/client/relay.ts"
./run.sh pub-v2-tip-through-relay tip $F/fixtures-version-2 /usr/bin/bun run "$here/client/relay.ts"
mkdir -p "$S/all" && cp "$C"/c1/*.json "$C"/c2/*.json "$C"/c4/*.json "$C"/c5/*.json "$C"/c5b/*.json "$S/all/"
./run.sh own-all-tip tip "$S/all"
./run.sh own-all-tip-through-relay tip "$S/all" /usr/bin/bun run "$here/client/relay.ts"
for c in c6r c6r1 c3r c4r; do ./run.sh own-$c-two-tip-marked two-tip-marked "$C/$c"; ./run.sh own-$c-tip-one-root tip "$C/$c"; done
./run.sh own-c46-tip tip "$C/c46"
for c in c1 c2 c4 c5 c5b; do rm -rf "$S/leak"; ./run.sh own-$c-tip-through-leaky tip "$C/$c" /usr/bin/bun run "$here/client/relay-leaky.ts" "$S/leak/$c"; done
mkdir -p "$S/pub-own-note" && cp "$F/fixtures-version-2/own-note.json" "$S/pub-own-note/"
rm -rf "$S/leak"; ./run.sh pub-own-note-tip-through-leaky tip "$S/pub-own-note" /usr/bin/bun run "$here/client/relay-leaky.ts" "$S/leak/a"
rm -rf "$S/leak"; ./run.sh own-note-one-find-tip-through-leaky tip "$C/own-note-one-find" /usr/bin/bun run "$here/client/relay-leaky.ts" "$S/leak/b"
rm -rf "$S/leak"; ./run.sh own-note-one-find-tip-through-relay tip "$C/own-note-one-find" /usr/bin/bun run "$here/client/relay.ts"
rm -rf "$S/leak" "$S/all" "$S/pub-own-note"
echo TIP-RUNS-DONE
