#!/bin/sh
# One mapped Bind to a built gateway with no daemon behind it, under a given HOME and an empty data home.
# Bind's refusals come in the contract's order, so `directory_unresolved` shows that the home rule refused the
# directory, and `daemon_unreachable` that the identity passed.
# Usage, from the repository's root behind `cargo build --locked -p daemon --bin eidnara-host`:
#   crates/portable-gateway/tests/generated-roots/bind-once.sh <HOME's value> <directory>
home="$1"
directory="$2"
data=$(mktemp -d)
printf '{"bind":{"request_id":"b-1","versions":[1],"workspace":"ws","principal":"p","host_session":"s","sources":["memory"],"operations":["find","read"],"directory":"%s","existing_project":true}}\n' "$directory" |
    HOME="$home" XDG_DATA_HOME="$data" "${EIDNARA_HOST:-target/debug/eidnara-host}" gateway 2>/dev/null
rmdir "$data" 2>/dev/null
