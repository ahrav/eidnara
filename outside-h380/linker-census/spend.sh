#!/bin/sh
# Outside seat h380: for each pull request that the default branch merged from the campaign's prefix, the functions
# of production source that it changed, by whether the shipped binary holds a function of that name.
# Run from the checkout's root; $1 is the directory of a census run (census.sh), $2 the output directory.
set -eu
census=$1
out=$2
mkdir -p "$out"
printf '*.rs diff=rust\n' > "$out/attributes"
# For each crate: the last name of every own function, and of those the binary lacks; a name counts as unlinked only
# where no linked function of the crate bears it.
for list in "$census"/*-functions.txt; do
    crate=$(basename "$list" -functions.txt)
    grep -v ' as ' "$list" | sed -E 's/::<.*$//; s/.*(::|>::)([A-Za-z_0-9]+)$/\2/' | sort -u > "$out/$crate.all"
    grep -v ' as ' "$census/$crate-unlinked.txt" | sed -E 's/::<.*$//; s/.*(::|>::)([A-Za-z_0-9]+)$/\2/' | sort -u > "$out/$crate.un"
    grep -v ' as ' "$list" | grep -v -x -F -f "$census/$crate-unlinked.txt" |
        sed -E 's/::<.*$//; s/.*(::|>::)([A-Za-z_0-9]+)$/\2/' | sort -u > "$out/$crate.linked"
    comm -23 "$out/$crate.un" "$out/$crate.linked" > "$out/$crate.only-unlinked"
done
: > "$out/hunks.tsv"
git log --first-parent --merges --format='%H %s' origin/main --since='2026-12-20' |
    grep 'from ahrav/eid/eid-1/' | while read -r merge subject; do
    pr=$(printf '%s\n' "$subject" | sed -E 's/^Merge pull request #([0-9]+) .*/\1/')
    git -c core.attributesFile="$out/attributes" diff -U0 "$merge^1" "$merge" -- 'crates/*/src/*' |
        awk -v PR="$pr" '
            /^\+\+\+ / { file = substr($0, 7); next }
            /^@@ / {
                if (file ~ /_tests\.rs$/ || file ~ /\/tests\// || file ~ /\/tests\.rs$/ || file !~ /\.rs$/) next
                fn = "-"
                if (match($0, /fn [A-Za-z_0-9]+/)) fn = substr($0, RSTART + 3, RLENGTH - 3)
                crate = file; sub(/^crates\//, "", crate); sub(/\/.*/, "", crate); gsub(/-/, "_", crate)
                print PR "\t" crate "\t" file "\t" fn
            }' >> "$out/hunks.tsv"
done
# Classify each hunk: L where the binary holds a function of that name in that crate, U where the crate has the name
# and the binary has none of that name, T where the crate's build has no function of that name (a test, or a function
# that is gone or new since), N where the hunk stands in no function.
awk -F'\t' -v DIR="$out" '
    function load(crate, kind,    path, line) {
        path = DIR "/" crate "." kind
        while ((getline line < path) > 0) set[crate, kind, line] = 1
        close(path); loaded[crate, kind] = 1
    }
    {
        crate = $2; fn = $4
        if (!((crate, "linked") in loaded)) { load(crate, "linked"); load(crate, "only-unlinked") }
        if (fn == "-") class = "N"
        else if ((crate, "linked", fn) in set) class = "L"
        else if ((crate, "only-unlinked", fn) in set) class = "U"
        else class = "T"
        print $1 "\t" class "\t" crate "\t" fn "\t" $3
    }' "$out/hunks.tsv" > "$out/classified.tsv"
awk -F'\t' '{ n[$1, $2]++; prs[$1] = 1 }
    END { for (pr in prs) print pr "\t" n[pr, "L"] + 0 "\t" n[pr, "U"] + 0 "\t" n[pr, "T"] + 0 "\t" n[pr, "N"] + 0 }' \
    "$out/classified.tsv" | sort -n > "$out/by-pr.tsv"
