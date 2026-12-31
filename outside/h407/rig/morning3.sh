#!/bin/bash
# morning3.sh: yesterday's lines typed again as they stood, same --operator, on the workspaces as they stand today
# (seat h407): w-back is open (archived by opr-bob, restored by opr-cyd), w-again holds 3 new memories behind its delete.
S=/data/tsw/tmp/h407.idhBxC
O=${OUT:-$S/out}; export LOG=$O/morning.log
T=$S/rig/t.sh; W="host workspace"
key=$(grep ' w-erase erase-2 ' $O/seed.log | grep -o 'mem_[0-9a-f]*')
$T M50 second "$W archive --workspace w-back --operator opr-bob"
$T M51 second "$W show --workspace w-back"
$T M52 second "$W restore --workspace w-back --operator opr-cyd"
$T M53 second "$W show --workspace w-back"
$T M54 second "$W delete-memory --workspace w-again --operator opr-ida"
$T M55 second "$W show --workspace w-again"
$T M56 second "$W erase-record --workspace w-erase --key $key --operator opr-gus"
$S/rig/near.sh "behind M50 to M56"
