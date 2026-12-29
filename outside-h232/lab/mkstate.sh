#!/bin/bash
# mkstate.sh ROOT NAME: gathers the stopped copy of ROOT's data root, its Pi and OpenCode directories and its temporary directory under <S>/NAME, for a scan
S=/data/tsw/tmp/h232.s3sLaR
root=$1; name=$2
mkdir -p $S/$name
rsync -a --delete $S/$root-stopped/ $S/$name/d/
rsync -a --delete $S/$root-pi/ $S/$name/pi/
rsync -a --delete --exclude=cache $S/$root-oc/ $S/$name/oc/
rsync -a --delete --exclude=jiti --exclude='h232-product-*' $S/t-$root/ $S/$name/tmp/
echo "$name: $(du -sh $S/$name | cut -f1)"
