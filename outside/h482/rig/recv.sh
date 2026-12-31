#!/bin/bash
# recv.sh <root> <letter>: a receiving data root that holds another organization's own alpha (equal id, equal names,
# equal words, marker zqN<letter>) and gamma (marker zqG<letter>), as world.sh makes the root b (seat h482).
S=/data/tsw/tmp/h482.IDlIqV
R=$1; L=$2
words=(x "the harbor opens at six" "deploys go out on Tuesdays" "the staging database is named heron" "tests run with the flag --locked" "the release notes are written by Ines" "the cache lives under var/cache" "use tabs in the Makefile" "the API answers in UTC" "invoices are sent on the first" "the old endpoint is switched off" "backups are kept ninety days" "the on-call phone is in the blue folder")
for n in 1 2 3 4 5 6 7 8; do $S/rig/put.sh $R alpha m0$n "zqN$L$(printf %02d $n) ${words[$n]}"; done
$S/rig/put.sh $R alpha p01 "zqN${L}11 ${words[11]}" '"author":"ana","own":true'
for n in 1 2 3 4; do $S/rig/put.sh $R gamma m0$n "zqG$L$(printf %02d $n) ${words[$n]}"; done
