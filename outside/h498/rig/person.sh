#!/bin/bash
# Seat h498: a person from nothing: the README's install into a directory of its own, then its three commands for Pi.
S=/data/tsw/tmp/h498.fuS1du
echo setup > $S/peer-$1/cell
bash $S/rig/install.sh $1 && bash $S/rig/setup.sh $1
echo PERSON-DONE $1
