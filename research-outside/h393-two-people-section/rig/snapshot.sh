#!/bin/bash
# snapshot.sh: copy the seat's research files into the checkout's tree, without the proxy's key and certificate
# and without the copies of h239's files that were only read.
set -e
D=/data/tsw/checkout/research-outside/h393-two-people-section
R=/home/tsw/research/outside
mkdir -p $D/requests
for d in rig shots runs proxy-mira proxy-otto; do
  mkdir -p $D/$d
  find $R/$d -maxdepth 1 -type f ! -name '*.pem' ! -name 'h239-*' ! -name 'scratch-path.txt' -exec cp {} $D/$d/ \;
done
cp $R/README.md $D/README.md
cp /home/tsw/requests/OUTSIDE-use-*.md $D/requests/
find $D -type f | wc -l
