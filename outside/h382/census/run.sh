#!/usr/bin/env bash
# The census of the readers of a window's content, at the commit that is checked out: marks the content fields and
# the doors of the transient mark, has the compiler name each use, and takes the marks back. Prints the counts and
# each function that reads content and that `table.tsv` does not know, with the words by which it asks the mark.
#
#   outside/h382/census/run.sh            (from the repository's root; about 10 s with the dependencies built)
#
# At a commit that does not hold this directory, copy it elsewhere and name the copy in H382_CENSUS_HOME.
#
# Needs bun, jq and cargo. Leaves the tree as it found it.
set -euo pipefail
root=$(git rev-parse --show-toplevel)
here="${H382_CENSUS_HOME:-$root/outside/h382/census}"
marked=(crates/memory-store/src/lib.rs crates/daemon/src/wire.rs crates/daemon/src/transient.rs crates/daemon/src/tool_outcome.rs)
cd "$root"
if ! git diff --quiet -- "${marked[@]}"; then
    echo "the files that the census marks hold changes of their own; commit them first" >&2
    exit 1
fi
out=$(mktemp -d "${TMPDIR:-/tmp}/h382-census.XXXXXX")
trap 'git checkout -q -- "${marked[@]}"' EXIT
bun "$here/instrument.ts" "$root"
cargo check -p memory-store -p daemon --lib --locked --message-format=json > "$out/census.json" 2> "$out/census.err"
jq -r 'select(.reason=="compiler-message") | select(.message.code.code=="deprecated")
  | select(.message.message | test("h382-census"))
  | [.target.name, (.message.message | capture("h382-census (?<l>.*)$").l),
     (.message.spans[] | select(.is_primary) | "\(.file_name):\(.line_start):\(.column_start)"),
     ((.message.spans[] | select(.is_primary) | .text[0].text) // "" | gsub("^\\s+";"") | .[0:150])] | @tsv' \
  "$out/census.json" > "$out/census.tsv"
jq -r 'select(.reason=="compiler-message") | select(.message.code.code=="deprecated")
  | select(.message.message | test("h382-gate"))
  | [(.message.message | capture("h382-gate (?<l>.*)$").l),
     (.message.spans[] | select(.is_primary) | "\(.file_name):\(.line_start)")] | @tsv' \
  "$out/census.json" | sort -u > "$out/gates.tsv"
bun "$here/census.ts" "$root" "$out/census.tsv" > "$out/sites.tsv"
awk -F'\t' 'NR > 1 && $10 == "" { k = $2 "\t" $6; n[k]++; a[k] = $9 }
  END { for (k in n) print k "\t" n[k] "\t" (a[k] == "" ? "-" : a[k]) }' "$out/sites.tsv" \
  | sed 's#^crates/daemon/src/##' | sort > "$out/fns.tsv"
echo "commit $(git rev-parse --short=10 HEAD)"
echo "places that name a content field: $(($(wc -l < "$out/sites.tsv") - 1)), of which bind nothing: $(awk -F'\t' '$10 != "" && NR > 1' "$out/sites.tsv" | wc -l)"
echo "functions that read content: $(wc -l < "$out/fns.tsv"), of which name the mark: $(awk -F'\t' '$4 != "-"' "$out/fns.tsv" | wc -l)"
echo "places that ask the mark: $(wc -l < "$out/gates.tsv")"
echo "functions that the table does not know (file, function, reads, how it asks):"
awk -F'\t' 'NR == FNR { known[$1 "\t" $2] = 1; next } !(($1 "\t" $2) in known)' "$here/table.tsv" "$out/fns.tsv" | sed 's/^/  /'
echo "functions of the table that read no content now:"
awk -F'\t' 'NR == FNR { now[$1 "\t" $2] = 1; next } !(($1 "\t" $2) in now) { print "  " $1 "\t" $2 }' "$out/fns.tsv" "$here/table.tsv"
echo "the tables stand in $out"
