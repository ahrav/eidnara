#!/usr/bin/env bash
# A leaf file without its row numbers: "table.column<TAB>value" lines, sorted, so that two runs compare as multisets.
# Left out: the durations that the run adds from the source capture's report (times, and no store's), and the length
# and the SHA-256 of a store's own files, which follow the moment of the last checkpoint; the cells are compared.
# usage: norm.sh RUN.tsv > RUN.set
set -euo pipefail
export LC_ALL=C
grep -v -E '^#source_capture/[a-z_]*_ms[a-z_]*	|\.(db|sqlite)(-wal|-shm)?#(bytes|sha256)	' "$1" | sed -E 's/^([^\t]*:[A-Za-z0-9_]+)\[[0-9]+\]/\1[]/' | sort
