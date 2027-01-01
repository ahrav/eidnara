#!/bin/sh
# Prints the rows of every record, one line each: table.sh [records directory]
set -eu
here=$(dirname "$0")
dir=${1:-$here/records}
for rep in "$dir"/*/rep-*; do
    echo "== ${rep#"$dir"/} $(jq -r '.release | "\(.version) sha256 \(.binarySha256)"' "$rep/record-plain.json")"
    jq -r -f "$here/plain.jq" "$rep/record-plain.json"
    jq -r -f "$here/eidnara.jq" "$rep/record-eidnara.json"
done
