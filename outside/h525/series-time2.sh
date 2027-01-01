#!/bin/sh
# Seat h525: the time of the doubled Find (road overask) against the plain one (road naive) at the tip, both in one
# run question by question, two runs one behind another on a quiet host.
set -eu
S=/data/tsw/tmp/h525.YOWu5h
export PATH=/opt/node/line-24/bin:$PATH
cd /home/tsw/research/outside
T=$S/tip-payload/payload/bin/eidnara-host
date -u
bun drive.ts time2-a $T day naive,overask --limits=5,10,16
bun drive.ts time2-b $T day naive,overask --limits=5,10,16
date -u
