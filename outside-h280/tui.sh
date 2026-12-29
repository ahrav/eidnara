#!/bin/sh
# Seat h280: what OpenCode's sidebar and footer said at each shot of a cell. Usage: RUNS=<dir> outside-h280/tui.sh <cell>...
for c in "$@"; do
    echo "=== $c"
    for s in arrived mid before esc1 ctrlc1 after-3s at-23s at-26s at-29s net-down-end settled reopened later later3; do
        f=$RUNS/$c/screen-$s.txt
        [ -s "$f" ] || continue
        side=$(cut -c106-150 "$f" | grep "HistorySummarizer\|^ *HistorySegments  *[0-9]*$\|Eidnara is off\|daemon\|apture\|waits\|⚠" | grep -v "configuration root\|daemon restart" | sed 's/  */ /g' | tr '\n' '|')
        toast=$(cut -c1-105 "$f" | grep -i "augment\|context_researcher\|eidnara\|memory\|daemon" | grep -v "ballast\|opencode-e2e" | sed 's/  */ /g' | cut -c1-200 | tr '\n' '|')
        foot=$(tail -1 "$f" | sed 's/  */ /g' | cut -c1-60)
        echo "  [$s] side: $side toast: $toast foot: $foot"
    done
done
