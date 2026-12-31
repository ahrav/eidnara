# Outside seat h465. For one case file: the values that its requests state for the fields that the contract bounds or
# lists, one line a step and field: file, operation, field, value.
(input_filename | split("/") | last) as $file
| .steps[]
| to_entries[]
| .key as $operation
| .value as $call
| select($operation == "bind" or $operation == "find" or $operation == "read" or $operation == "reach"
         or $operation == "end" or $operation == "write" or $operation == "capture")
| (
    if $operation == "bind" then
      ["versions", ($call.versions | tostring)],
      ["operations", ($call.operations | sort | join(","))],
      ["sources", ($call.sources | length | tostring)],
      ["directory", (if $call.directory == null then "none" elif $call.existing_project then "existing_project" else "stated" end)]
    elif $operation == "find" then
      ["limit", ($call.limit | tostring)],
      ["deadline_ms", ($call.deadline_ms | tostring)],
      ["terms", ($call.query | split(" ") | map(select(. != "")) | length | tostring)],
      ["sources", ($call.sources | length | tostring)],
      ["candidates", (if $call.candidates == null then "none" else ($call.candidates | length | tostring) end)]
    elif $operation == "read" then
      ["deadline_ms", ($call.deadline_ms | tostring)],
      ["key", (if ($call.key | type) == "object" then ($call.key | keys | join(",")) else "stated" end)],
      ["revision", (if $call.revision == null then "the key's" else "stated" end)]
    elif $operation == "reach" then
      ["sources", ($call.sources | length | tostring)]
    elif $operation == "end" then
      ["source", (if $call.source == null then "none" else "stated" end)]
    elif $operation == "write" then
      ["form", ($call.form | keys | join(","))],
      ["deadline_ms", ($call.deadline_ms | tostring)]
    else
      ["form", ($call.form | keys | join(","))],
      ["deadline_ms", ($call.deadline_ms | tostring)]
    end
  )
| [$file, $operation, .[0], .[1]]
| @tsv
