#!/bin/bash
# surfaces.sh <person> <label>: the product's own commands that the README names for looking, run as the person, each with its whole output
# kept under out/surfaces/<person>-<label>/, and of each the lines that name a listed file, a document, a source or a capture.
S=/data/tsw/tmp/h573.Gg9KuU
p=$1; label=$2
source $S/rig/env.sh "$p" || exit 9
unset HTTPS_PROXY NODE_EXTRA_CA_CERTS
O=$S/out/surfaces/$p-$label; mkdir -p "$O"
cd $HOME/work/shop
one() { name=$1; shift; "$@" > "$O/$name.txt" 2>&1; echo "## $name: exit $? ($(wc -l < "$O/$name.txt") lines); lines that name a file of the list, a document, a source or a capture:"; grep -n -i -E 'zarn|ARCHITECTURE|STRUCTURE|NOTES\.md|document|project.docs|source|captur|evidence|artifact' "$O/$name.txt" | cut -c1-260 | head -12; }
one daemon-status eidnara daemon status
one daemon-doctor eidnara daemon doctor
one doctor-pi eidnara doctor --harness pi
one projects eidnara projects
one workspace-show $HOST workspace show --workspace any --directory $HOME/work/shop
one search-status $HOST search status
