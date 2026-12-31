#!/bin/bash
# walk3.sh: the commands that write, under the slip first and then as the organization itself, with the count of
# each organization's made-up word under each root around every step.
. ~/research/outside/h480/rig.sh
D=$S/proj/harbor
K1=mem_0f636002085af83afb14462a82143fda
counts() { echo "@@ counts $1"; count zorvexa; count quimbly; count plorfin; }
stmt() { printf '{"workspace":"ws-1","existing_project":false,"write":{"put":{"name":"%s","memory":{"category":"FACT","summary":"%s","rationale":"","source_kind":"assistant","lineage":"eidnara_memory"}}}}' "$1" "$2"; }
find_as() { # find_as <who> <word>: what a tool-mode Find of the word answers under that launch
  local who="$1" word="$2"
  printf '%s\n%s\n%s\n' \
    '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"h480","version":"0"}}}' \
    '{"jsonrpc":"2.0","method":"notifications/initialized"}' \
    "{\"jsonrpc\":\"2.0\",\"id\":2,\"method\":\"tools/call\",\"params\":{\"name\":\"memory_find\",\"arguments\":{\"query\":\"$word\"}}}" |
    as "$who" timeout 20 "$HOSTBIN" gateway --tools '{"request_id":"launch","versions":[1],"workspace":"ws-1","principal":"me","host_session":"tools-1","sources":["memory"],"operations":["find","read"]}' 2>/dev/null | tail -1 | cut -c1-900
}
counts "before"
echo "@@ step 1: the first organization's statement, sent with the second organization's root in the variable"
run acme-as-globex "$HOSTBIN" gateway --seed "$(stmt second 'the lighthouse keeper of zorvexa signs at dusk')"
run acme "$HOSTBIN" gateway --seed "$(stmt second 'the lighthouse keeper of zorvexa signs at dusk')"
run acme-as-globex "$HOSTBIN" gateway --seed "$(stmt first 'the harbor opens at six for zorvexa')"
counts "behind step 1"
echo "@@ what the second organization's own Find of the first one's word answers"
echo "### [globex] tool-mode Find of zorvexa"; find_as globex zorvexa
echo "### [globex] tool-mode Find of quimbly"; find_as globex quimbly
echo "@@ step 2: archive, show, export, restore under the slip, then as the organization itself"
run acme-as-globex "$HOSTBIN" workspace archive --workspace ws-1 --operator op-1
run globex "$HOSTBIN" workspace show --workspace ws-1
echo "### [globex] tool-mode Find of quimbly while archived"; find_as globex quimbly
run acme-as-globex "$HOSTBIN" workspace export --workspace ws-1 --operator op-1 --to "$S/acme/export-ws-1.jsonl"
echo "@@ the made-up words in the file that the first organization's operator now holds: zorvexa $(grep -c zorvexa "$S/acme/export-ws-1.jsonl" 2>/dev/null), quimbly $(grep -c quimbly "$S/acme/export-ws-1.jsonl" 2>/dev/null); bytes $(wc -c < "$S/acme/export-ws-1.jsonl" 2>/dev/null)"
run acme-as-globex "$HOSTBIN" workspace restore --workspace ws-1 --operator op-1
run acme "$HOSTBIN" workspace archive --workspace ws-1 --operator op-1
run acme "$HOSTBIN" workspace export --workspace ws-1 --operator op-1 --to "$S/acme/export-own-ws-1.jsonl"
run acme "$HOSTBIN" workspace restore --workspace ws-1 --operator op-1
counts "behind step 2"
echo "@@ step 3: erase-record of the key that both organizations hold, under the slip, then as the organization itself"
run acme-as-globex "$HOSTBIN" workspace erase-record --workspace ws-1 --key "$K1" --operator op-1
counts "behind the slipped erase"
run acme "$HOSTBIN" workspace erase-record --workspace ws-1 --key "$K1" --operator op-1
counts "behind the own erase"
echo "@@ step 4: delete-memory of the project that both map, with the variable left out (the login's root), under the slip, then as the organization itself"
run login "$HOSTBIN" workspace show --workspace ws-1 --directory "$D"
run login "$HOSTBIN" workspace delete-memory --workspace ws-1 --directory "$D" --operator op-1
counts "behind the delete with the variable left out"
run acme-as-globex "$HOSTBIN" workspace show --workspace ws-1 --directory "$D"
run acme-as-globex "$HOSTBIN" workspace delete-memory --workspace ws-1 --directory "$D" --operator op-1
counts "behind the slipped delete"
run acme "$HOSTBIN" workspace delete-memory --workspace ws-1 --directory "$D" --operator op-1
counts "behind the own delete"
