#!/bin/bash
# Copies the seat's records into outside/h300 of the checkout, commits them on the detached head and pushes the seat's branch.
set -e
R=/home/tsw/research/outside
C=/data/tsw/checkout
mkdir -p $R/requests && cp /home/tsw/requests/OUTSIDE-use-*.md $R/requests/
cd $C
rm -rf outside/h300 && mkdir -p outside/h300
cp -a $R/README.md $R/table-notes.md $R/sentences-helper.md $R/rig $R/out $R/requests $R/peer-logs.tar.gz $R/records.tar.gz outside/h300/
git add -f outside/h300
git -c user.name="eid-1 outside seat h300" -c user.email="h300@example.invalid" commit -q -m "$1"
git log -1 --format='%H %s'
git push -u origin HEAD:refs/heads/eid-outside/eid-1/outside-h300-usability 2>&1 | tail -3
