#!/bin/bash
# first.sh: the first operator's acts on data root a, each under an --operator name of its own, each typed as the README
# and docs/portable-contract.md give the line; the neighbours are read behind each act (seat h407).
S=/data/tsw/tmp/h407.idhBxC
T=$S/rig/t.sh; W="host workspace"; R=${ROOT:-a}; O=${OUT:-$S/out}; export LOG=${LOG:-$O/acts.log}
key=$(grep ' w-erase erase-2 ' $O/seed.log | grep -o 'mem_[0-9a-f]*')
act() { $T "$1" first "$2"; $S/rig/near.sh "behind $1"; sleep 2; }
act A01 "$W archive --workspace w-stand --operator opr-ann"
act A02 "$W archive --workspace w-back --operator opr-bob"
act A03 "$W restore --workspace w-back --operator opr-cyd"
act A04 "$W archive --workspace w-out --operator opr-dee"
act A05 "$W export --workspace w-out --operator opr-eve --to \$X/w-out.mem"
act A06 "$W restore --workspace w-out --operator opr-fay"
act A07 "$W erase-record --workspace w-erase --key $key --operator opr-gus"
act A08 "$W delete-memory --workspace w-gone --operator opr-hal"
act A09 "$W delete-memory --workspace w-again --operator opr-ida"
$S/rig/seed.sh $R w-again - 3 anew | tee -a $O/seed.log | sed "s|$S|\$S|g" | sed 's/^/A10 seeded again: /' | tee -a $O/acts.log
$S/rig/near.sh "behind A10"; sleep 2
act A11 "$W archive --workspace w-stnad --operator opr-jon"
act A12 "$W archive --workspace any --directory \$P/proj --operator opr-kim"
