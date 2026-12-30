#!/bin/bash
# world.sh: the two data roots before the walk (seat h370). Every memory holds a made-up word that names its root and
# its workspace: zqAa.. alpha of root a, zqAb.. beta, zqApa.. the project p/alpha, zqApb.. p/beta, zqAa2.. alpha-2,
# zqAA.. Alpha, zqBa.. alpha of root b, zqBg.. gamma of root b, zqBqa.. the project q/alpha of root b.
S=/data/tsw/tmp/h370.YO45xI
R=$S/rig
last() { tail -1 $S/out/keys.txt | sed 's/^[^{]*//; s/}.*$/}/'; }
oid() { last | jq -r .object_id; }
rev() { last | jq -r .revision; }
# root a, the host's workspace alpha: the one that is handed over
for i in 01 02 03 04 05 06; do $R/put.sh a alpha - a$i "zqAa$i the harbor of alpha opens at $i"; done
$R/put.sh a alpha - a07 "zqAa07v1 the ferry of alpha leaves at seven"
$R/correct.sh a alpha - a07 $(oid) $(rev) "zqAa07v2 the ferry of alpha leaves at eight"
$R/put.sh a alpha - a08 "zqAa08v1 the crane of alpha lifts nine tons"
$R/correct.sh a alpha - a08 $(oid) $(rev) "zqAa08v2 the crane of alpha lifts ten tons"
$R/correct.sh a alpha - a08b $(oid) $(rev) "zqAa08v3 the crane of alpha lifts eleven tons"
$R/put.sh a alpha - a09 "zqAa09 the old pier of alpha is closed"
$R/retire.sh a alpha - a09 $(oid) $(rev)
$R/put.sh a alpha - a10 "zqAa10 alice of alpha wants her logs in metric" ',"author":"alice","own":true'
$R/put.sh a alpha - a11 "zqAa11 alice wrote that alpha ships on fridays" ',"author":"alice","own":false'
$R/put.sh a alpha - a12 "zqAa12 bob of alpha wants tabs" ',"author":"bob","own":true'
$R/put.sh a alpha - a13 "zqAa13 the passphrase of alpha was heron" 
$R/put.sh a alpha - a15 "zqSHARED15 the shared tide table hangs by the east door"
CAT=CONSTRAINT SK=user LIN=h370_host_record RAT="zqAa16rat stated by the harbor master on the quay" $R/put.sh a alpha - a16 "zqAa16 never moor at alpha in a north wind"
# root a, the neighbours
for i in 01 02 03 04 05; do $R/put.sh a beta - b$i "zqAb$i the harbor of beta opens at $i"; done
$R/put.sh a beta - b06 "zqAb06 alice of beta wants her logs in imperial" ',"author":"alice","own":true'
$R/put.sh a beta - a15 "zqSHARED15 the shared tide table hangs by the east door"
for i in 01 02 03 04 05 06; do $R/put.sh a alpha $S/p/alpha pa$i "zqApa$i the yard of the project alpha opens at $i"; done
$R/put.sh a alpha $S/p/alpha pa07 "zqApa07 alice of the project alpha wants short lines" ',"author":"alice","own":true'
for i in 01 02 03 04; do $R/put.sh a beta $S/p/beta pb$i "zqApb$i the yard of the project beta opens at $i"; done
for i in 01 02 03; do $R/put.sh a alpha-2 - a2$i "zqAa2$i the harbor of alpha-2 opens at $i"; done
for i in 01 02; do $R/put.sh a Alpha - AA$i "zqAA$i the harbor of Alpha opens at $i"; done
# root b, the other data root, as it stands before anything arrives
for i in 01 02 03 04; do $R/put.sh b alpha - Ba$i "zqBa$i the harbor of the other alpha opens at $i"; done
for i in 01 02 03; do $R/put.sh b gamma - Bg$i "zqBg$i the harbor of gamma opens at $i"; done
for i in 01 02; do $R/put.sh b alpha $S/q/alpha Bqa$i "zqBqa$i the yard of the other project alpha opens at $i"; done
