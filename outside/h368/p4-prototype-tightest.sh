#!/bin/sh
# Prototype 3 (`tightest`): the unchanged run five times, for the report's bytes and the class of its tightest call.
S=$1
one=/data/tsw/checkout/outside/h368/one.sh
i=1
while [ "$i" -le 5 ]; do
  $one $S/p4 pinned-v1-$i pinned v1
  $one $S/p4 real-v1-$i real v1
  $one $S/p4 scripted-v1-$i scripted v1
  i=$((i + 1))
done
