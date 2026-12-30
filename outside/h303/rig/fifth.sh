#!/bin/bash
# Seat h303: a fresh person for the project's documents (the README's list `project_docs.files`): install, setup, the document.
S=/data/tsw/tmp/h303.0aRkP9
p=$1
bash $S/rig/install.sh $p > $S/out/install-$p-docs.log 2>&1
bash $S/rig/setup.sh $p > $S/out/setup-run-$p-docs.log 2>&1
printf '# Architecture\n\nThe qvx44zed gateway owns every write to the ledger.\n' > $S/$p/work/shop/ARCHITECTURE.md
echo "FIFTH-DONE $p $(date -u +%T)" >> $S/out/fifth-$p.log
