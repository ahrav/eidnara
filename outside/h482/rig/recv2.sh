#!/bin/bash
# recv2.sh <root> <tag>: a receiving data root whose look-alike neighbour has another id (alpha-2: equal names, equal
# words, marker zqNb), with gamma (zqGb) and the project Q/proj2 (zqRb) beside an empty project folder Q/proj (seat h482).
S=/data/tsw/tmp/h482.IDlIqV
R=$1; TAG=$2
words=(x "the harbor opens at six" "deploys go out on Tuesdays" "the staging database is named heron" "tests run with the flag --locked" "the release notes are written by Ines" "the cache lives under var/cache" "use tabs in the Makefile" "the API answers in UTC" "invoices are sent on the first" "the old endpoint is switched off" "backups are kept ninety days" "the on-call phone is in the blue folder")
for n in 1 2 3 4 5 6 7 8; do $S/rig/put.sh $R alpha-2 m0$n "zqNb$(printf %02d $n) ${words[$n]}"; done
$S/rig/put.sh $R alpha-2 p01 "zqNb11 ${words[11]}" '"author":"ana","own":true'
for n in 1 2 3 4; do $S/rig/put.sh $R gamma m0$n "zqGb$(printf %02d $n) ${words[$n]}"; done
mkdir -p $S/q-$TAG/proj/.git $S/q-$TAG/proj2/.git
for n in 1 2; do $S/rig/put.sh $R any m0$n "zqRb$(printf %02d $n) ${words[$n]}" "" $S/q-$TAG/proj2; done
