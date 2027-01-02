#!/bin/bash
# seat h714: the refused lines of the cost runs. A Find of 1,024 candidates with one fault, as a line of 64,557 bytes
# (no fields) and as one of 4,162,6xx bytes (one field of 4,000 bytes a candidate), each written 500 or 30 times.
set -eu
field=$(printf 'a%.0s' $(seq 4000))
find() { # the name of the line's request id, the candidates as a jq program, the members behind the query
  jq -cn --arg f "$field" --arg id "$1" "{find: ({request_id: \$id, handle: \"h\", query: \"harbor\", sources: [\"host_records\"], limit: 5} + $3 + {candidates: ($2)})}"
}
small='{source: "host_records", key: "\(.)", revision: 0, fields: []}'
big='{source: "host_records", key: "\(.)", revision: 0, fields: [$f]}'
find c-decode "[range(0; 1023) | $small] + [{source: \"host_records\", key: 7, revision: 0, fields: []}]" '{deadline_ms: 1000}' > decode-last.line
find c-range "[range(0; 1023) | $small] + [{source: \"host_records\", key: \"\", revision: 0, fields: []}]" '{deadline_ms: 1000}' > range-last.line
find c-big-last "[range(0; 1023) | $big] + [{source: \"host_records\", key: 7, revision: 0, fields: [\$f]}]" '{deadline_ms: 1000}' > big-decode-last.line
find c-big-first "[{source: \"host_records\", key: 7, revision: 0, fields: [\$f]}] + [range(1; 1024) | $big]" '{deadline_ms: 1000}' > big-decode-first.line
find c-big-missing "[range(0; 1024) | $big]" '{}' > big-missing.line
find c-big-range "[range(0; 1023) | $big] + [{source: \"host_records\", key: \"\", revision: 0, fields: [\$f]}]" '{deadline_ms: 1000}' > big-range-last.line
for name in decode range; do for n in $(seq 500); do cat "$name-last.line"; done > "$name-500.lines"; done
for name in big-decode-last big-decode-first big-missing big-range-last; do for n in $(seq 30); do cat "$name.line"; done > "$name-30.lines"; done
