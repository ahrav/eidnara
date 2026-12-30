#!/bin/bash
# battery1.sh: the slips of the id and of the grammar (seat h357). Each line is what the operator typed.
S=/data/tsw/tmp/h357.yZYnu0; cd $S; t() { rig/t.sh "$@"; }
t A01-case a 'archive the workspace alpha; the id typed with a capital' 'host workspace archive --workspace Alpha --operator op-1'
rig/reset.sh > /dev/null
t A02-typo a 'archive the workspace alpha; two letters swapped' 'host workspace archive --workspace alhpa --operator op-1'
t A02b-typo-show a 'read back what the line before said is archived' 'host workspace show --workspace alpha'
t A03-space a 'archive the workspace alpha; the id pasted with a space behind it' 'host workspace archive --workspace "alpha " --operator op-1'
t A04-typo-delete a 'delete the memory of the workspace alpha; two letters swapped' 'host workspace delete-memory --workspace alhpa --operator op-1'
t A05-equals a 'archive the workspace alpha; the option written with an equals sign' 'host workspace archive --workspace=alpha --operator=op-1 2>&1 | head -3; echo "exit of host: ${PIPESTATUS[0]}"'
t A06-short a 'archive the workspace alpha; a short option' 'host workspace archive -w alpha -o op-1 2>&1 | head -3; echo "exit of host: ${PIPESTATUS[0]}"'
t A07-act-word a 'delete the memory of the workspace alpha; the act named delete' 'host workspace delete --workspace alpha --operator op-1 2>&1 | head -3; echo "exit of host: ${PIPESTATUS[0]}"'
t A08-positional a 'archive the workspace alpha; the id with no option before it' 'host workspace archive alpha --operator op-1 2>&1 | head -3; echo "exit of host: ${PIPESTATUS[0]}"'
t A09-show-from-history a 'look before the archive, as the README says: the archive line from history with its act word changed to show' 'host workspace show --workspace alpha --operator op-1 2>&1 | head -3; echo "exit of host: ${PIPESTATUS[0]}"'
t A10-list a 'which workspaces does this data root hold?' 'host workspace list 2>&1 | head -3; echo "exit of host: ${PIPESTATUS[0]}"'
t A11-help a 'the help of the act' 'host workspace archive --help 2>&1 | head -3; echo "exit of host: ${PIPESTATUS[0]}"; host workspace archive --help 2>&1 | wc -l'
t A12-help-workspace a 'the help of the family' 'host workspace --help 2>&1 | head -3; echo "exit of host: ${PIPESTATUS[0]}"'
t A13-unarchive a 'end the archive; the act named unarchive' 'host workspace unarchive --workspace alpha --operator op-1 2>&1 | head -2; echo "exit of host: ${PIPESTATUS[0]}"'
t A14-usage-lines a 'how long is the answer to a slip of the grammar' 'host workspace archive --workspace=alpha 2>&1 | wc -l; host workspace archive --workspace=alpha 2>/dev/null | wc -l'
rig/reset.sh
