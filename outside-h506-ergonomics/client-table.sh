#!/bin/bash
# One Markdown row a mode of the stand-in: exit status, seconds, answer lines on standard output, and the client's own
# line on standard error at the tip and at the prototype. Usage: client-table.sh <tip out dir> <prototype out dir>.
tip=$1; proto=$2
printf '| Mode | Exit | Seconds | Answer lines printed | The client'"'"'s own line at the tip | At the prototype |\n| --- | --- | --- | --- | --- | --- |\n'
for mode in ok find-stale bind-unsupported bind-unreachable find-unavailable find-denied find-no-match find-partial read-missing read-unavailable read-denied exit-3 bind-unoffered bind-other-id bind-not-json bind-no-line find-other-id find-not-json find-two-results find-other-source find-late find-exit read-no-scope read-other-id read-other-revision read-late; do
  own() { grep '^reference_client' "$1/$mode.stderr" | sed 's/^reference_client: //' | tr '\n' ' ' | sed 's/ $//'; }
  a=$(own "$tip"); b=$(own "$proto")
  printf '| `%s` | %s | %s | %s | %s | %s |\n' "$mode" "$(cat "$tip/$mode.status")" "$(cat "$tip/$mode.seconds")" "$(grep -c . "$tip/$mode.stdout")" "${a:-none}" "${b:-none}"
done
