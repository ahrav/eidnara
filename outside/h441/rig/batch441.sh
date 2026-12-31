#!/bin/bash
# h441 rig: a list of cases for one person, one after the other. usage: batch441.sh PERSON CASE...
# the second letter of a case names the day; the first letter is the build (r the release, t the tip), chosen by what is installed.
S=/data/tsw/tmp/h441.9R0oCF
U=$1; shift
case "$U" in p|q) K=pi;; *) K=oc;; esac
L='"retention": { "transient_tools": ["bash"] },'
for C in "$@"; do
  D=${C:1:1}; W=20000; TOP=""; STEPS=""
  case "$D" in
    a) TOP="$L" ;;                                             # the plain day of h415, the shell listed
    0) TOP="" ;;                                               # the plain day, no list
    b) TOP="$L"; STEPS=$S/rig/steps441/day.$K.json ;;          # the day with two searches, the shell listed
    c) TOP=""; STEPS=$S/rig/steps441/day.$K.json ;;            # the same day, no list
    w) TOP="$L"; STEPS=$S/rig/steps415/write.$K.json ;;        # a memory and a note written inside the answer, the shell listed
    v) TOP=""; STEPS=$S/rig/steps415/write.$K.json ;;          # the same, no list
    q) TOP='"retention": { "transient_tools": ["question"] },'; STEPS=$S/rig/steps415/question.oc.json ;;   # OpenCode's question tool, listed
    x) TOP="$L"; STEPS=$S/rig/steps441/upd.$K.json ;;          # the day before the update: an answer that repeats, a memory inside an answer, a fold
    k) TOP="$L \"compaction\": { \"edits\": true },"; export H415_FILLER=2 ;;    # a key that the default branch's schema holds and the release's does not
    l) TOP="$L"; STEPS=$S/rig/steps441/last.$K.json ;;         # a session that ends with an answer, the shell listed
    m) TOP=""; STEPS=$S/rig/steps441/last.$K.json ;;           # the same, no list
    u) TOP='"retention": { "transient_tools": "bash" },' ;;    # a list that is no array
    *) echo "unknown case $C"; continue ;;
  esac
  H415_STEPS=$STEPS timeout 900 $S/rig/case2.sh $U $C "$TOP" '' $W keep > $S/run/$U$C.case.log 2>&1
  echo "$(date -u +%H:%M:%S) $U$C done" >> $S/run/batch-$U.log
done
echo "$(date -u +%H:%M:%S) batch $U ended" >> $S/run/batch-$U.log
