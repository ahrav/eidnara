# Outside seat h465. For one case file: each number that a request or a statement states for a field that the contract
# bounds, one line a value: file, field, value. A length is in bytes of UTF-8.
def bytes: utf8bytelength;
(input_filename | split("/") | last) as $file
| .steps[]
| to_entries[]
| .key as $operation
| .value as $call
| (
    if $operation == "bind" then
      ["bind versions entries", ($call.versions | length)],
      ["bind sources entries", ($call.sources | length)],
      ["bind operations entries", ($call.operations | length)],
      ["bind principal bytes", ($call.principal | bytes)],
      ["bind host_session bytes", ($call.host_session | bytes)],
      ($call.sources[] | ["bind source word bytes", bytes])
    elif $operation == "find" then
      ["find limit", $call.limit],
      ["find deadline_ms", $call.deadline_ms],
      ["find query bytes", ($call.query | bytes)],
      ["find sources entries", ($call.sources | length)],
      (if $call.candidates == null then empty else
        ["find candidates", ($call.candidates | length)],
        ($call.candidates[] | ["find candidate fields", ((.fields // []) | length)]),
        ($call.candidates[] | ["find candidate fields bytes", ((.fields // []) | map(bytes) | add // 0)]),
        ($call.candidates[] | select((.key | type) == "string") | ["find candidate key bytes", (.key | bytes)]),
        ($call.candidates[] | select((.revision | type) == "number") | ["find candidate revision", .revision])
      end)
    elif $operation == "read" then
      ["read deadline_ms", $call.deadline_ms],
      (if ($call.key | type) == "string" then ["read stated key bytes", ($call.key | bytes)] else empty end),
      (if ($call.revision | type) == "number" then ["read stated revision", $call.revision] else empty end)
    elif $operation == "reach" then
      ["reach sources entries", ($call.sources | length)]
    elif $operation == "write" then
      ["write deadline_ms", $call.deadline_ms],
      ["write write_id bytes", (($call.write_id // "") | bytes)],
      (($call.form // {}) | to_entries[] | .value | select(type == "object") | .content // empty
        | ["write content bytes", ((.category | bytes) + (.summary | bytes) + (.rationale | bytes))])
    elif $operation == "capture" then
      ["capture deadline_ms", $call.deadline_ms],
      (($call.form.offer.parts // []) | ["capture offer parts", length]),
      (($call.form.offer.parts // [])[] | select((.text | type) == "string") | ["capture part text bytes", (.text | bytes)])
    elif $operation == "put" then
      ["put summary bytes", ($call.summary | bytes)],
      ["put rationale bytes", ($call.rationale | bytes)],
      ["put lineage bytes", (($call.lineage // "") | bytes)]
    elif $operation == "correct" then
      ["correct summary bytes", ($call.summary | bytes)],
      ["correct rationale bytes", ($call.rationale | bytes)]
    else empty end
  )
| [$file, .[0], (.[1] | tostring)]
| @tsv
