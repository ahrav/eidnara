# Outside seat h465. For one case file: each step that states an expectation, with every string and every member name
# that the expectation holds. One line a token: file, operation, token.
(input_filename | split("/") | last) as $file
| .steps[]
| to_entries[]
| select((.value | type) == "object" and (.value | has("expect")))
| .key as $operation
| [.value.expect | .. | if type == "string" then . elif type == "object" then keys[] else empty end]
| unique[]
| [$file, $operation, .]
| @tsv
