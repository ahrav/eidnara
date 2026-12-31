#!/bin/bash
# replay.sh: the second operator's looks once more with the prototype's program, over data root b as the default
# branch's build left it: its daemon is stopped, and the prototype's daemon is started over the same root, as the README's
# pinned-build section gives a root to a later build (seat h407). Nothing is written to the store by these lines.
S=/data/tsw/tmp/h407.idhBxC
export ROOT=b OUT=$S/out2 LOG=$S/out2/replay.log
T=$S/rig/t.sh; W="host workspace"
$T R00 "second, default branch's program" "host stop"
export EH=$S/proto-payload/payload/bin/eidnara-host
digest=$(head -c -1 $S/proto-payload/payload-manifest.json | sha256sum | cut -d ' ' -f 1)
$T R01 "second, prototype" "host start --payload-dir $S/proto-payload --payload-manifest-digest $digest < /dev/null"
sleep 3
$T R02 "second, prototype" "host --version"
for ws in w-stand w-back w-out w-erase w-gone w-again w-near w-nobody w-stnad; do $T R1-$ws "second, prototype" "$W show --workspace $ws"; done
$T R1-proj "second, prototype" "$W show --workspace any --directory \$P/proj"
$T R1-pnear "second, prototype" "$W show --workspace any --directory \$P/pnear"
$S/rig/near.sh "behind the prototype's looks"
