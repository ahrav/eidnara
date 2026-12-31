#!/bin/bash
# morning2.sh: what the second operator does next, with a name of their own (opr-zed), since yesterday's names cannot be
# read: the README's "run the same command again" typed without yesterday's --operator (seat h407).
S=/data/tsw/tmp/h407.idhBxC
O=${OUT:-$S/out}; export LOG=$O/morning.log
T=$S/rig/t.sh; W="host workspace"
key=$(grep ' w-erase erase-2 ' $O/seed.log | grep -o 'mem_[0-9a-f]*')
$S/rig/near.sh "before the second operator's own acts"
$T M40 second "$W erase-record --workspace w-erase --key $key --operator opr-zed"
$T M41 second "$W delete-memory --workspace w-gone --operator opr-zed"
$T M42 second "$W archive --workspace w-stand --operator opr-zed"
$T M43 second "$W show --workspace w-stand"
$T M44 second "$W restore --workspace w-back --operator opr-zed"
$T M45 second "$W show --workspace w-back"
$T M46 second "$W delete-memory --workspace w-nobody --operator opr-zed"
$S/rig/near.sh "behind M40 to M46"
$T M47 second "$W restore --workspace w-near --operator opr-zed"
$T M48 second "$W show --workspace w-near"
$S/rig/near.sh "behind M47, a restore of the neighbour that no archive stood on"
