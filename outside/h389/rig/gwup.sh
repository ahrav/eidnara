#!/bin/bash
# gwup.sh <name> <root> : the detached pair behind `gw.sh up`: a holder of the input's write end, and the gateway.
S=/data/tsw/tmp/h389.lhcnPC
name=$1; root=$2; G=$S/gw/$name
sleep 100000 > $G/in &
echo $! > $G/holder.pid
$S/rig/host.sh $root gateway < $G/in > $G/out 2> $G/err
echo $? > $G/status
