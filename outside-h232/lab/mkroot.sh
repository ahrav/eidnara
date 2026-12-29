#!/bin/bash
# mkroot.sh ROOT [FROM]: an equal copy of a stopped state (FROM, default state0: the day's end) under the root ROOT
S=/data/tsw/tmp/h232.s3sLaR
root=$1; from=${2:-state0}
mkdir -p $S/$root/d $S/$root-pi $S/$root-oc $S/t-$root
chmod 700 $S/$root/d
rsync -a $S/$from/d/ $S/$root/d/
rsync -a $S/$from/pi/ $S/$root-pi/
rsync -a $S/$from/oc/ $S/$root-oc/
echo "$root from $from: $(du -sh $S/$root/d | cut -f1)"
