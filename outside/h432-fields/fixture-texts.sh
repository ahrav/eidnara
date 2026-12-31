#!/bin/sh
# Outside seat h432: prints the 60 project memories and the 24 questions of the repository's search fixture as JSON,
# for table D (H432_TEXTS). Run it in the repository's root; it needs bun.
# usage: sh outside/h432-fields/fixture-texts.sh > texts.json
set -e
f=packages/e2e-tests/tests/fixture-production-search.test.ts
a=$(grep -n '^const MEMORIES: readonly string\[\] = \[$' "$f" | cut -d: -f1)
b=$(grep -n '^const SEARCH_LIMIT = 10;$' "$f" | cut -d: -f1)
d=$(mktemp -d "${TMPDIR:-/tmp}/h432-texts.XXXXXX")
sed -n "${a},$((b - 1))p" "$f" > "$d/texts.ts"
echo 'console.log(JSON.stringify({ memories: MEMORIES, questions: QUESTIONS }));' >> "$d/texts.ts"
bun run "$d/texts.ts"
rm -r "$d"
