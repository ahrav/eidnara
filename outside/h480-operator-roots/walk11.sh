#!/bin/bash
# walk11.sh: for the statement, in bytes: the second organization's daemon stopped, a sha256 of every file under its
# root; then every command of the walk as the first organization with its own variable; then the sums again.
. ~/research/outside/h480/rig.sh
D=$S/proj/harbor
stmt() { printf '{"workspace":"ws-1","existing_project":false,"write":{"put":{"name":"%s","memory":{"category":"FACT","summary":"%s","rationale":"","source_kind":"assistant","lineage":"eidnara_memory"}}}}' "$1" "$2"; }
sums() { (cd "$1" && find . -type f -print0 | sort -z | xargs -0 sha256sum); }
as globex eidnara daemon stop | head -2
sums "$S/globex/data" > "$S/globex-before.sums"
echo "@@ files under the second organization's root, its daemon stopped: $(wc -l < "$S/globex-before.sums")"
quiet() { as acme "$@" > /dev/null 2>&1; echo "exit $? : $(printf '%s ' "$@" | sed "s|$I/node_modules/@eidnara/host-linux-x64-gnu/payload/bin/||g" | cut -c1-110)"; }
out=$(as acme "$HOSTBIN" gateway --seed "$(stmt "${1:-fifth}" "the winch of zorvexa is oiled on mondays")"); K=$(echo "$out" | jq -r .object_id)
echo "seeded as acme: $out"
quiet "$HOSTBIN" status
quiet "$HOSTBIN" probe
quiet "$HOSTBIN" search status
quiet "$HOSTBIN" search rebuild
quiet "$HOSTBIN" workspace show --workspace ws-1
quiet "$HOSTBIN" workspace show --workspace ws-1 --directory "$D"
quiet "$HOSTBIN" workspace archive --workspace ws-1 --operator op-1
quiet "$HOSTBIN" workspace export --workspace ws-1 --operator op-1 --to "$S/acme/export-own-2.jsonl"
quiet "$HOSTBIN" workspace restore --workspace ws-1 --operator op-1
quiet "$HOSTBIN" workspace erase-record --workspace ws-1 --key "$K" --operator op-1
quiet "$HOSTBIN" workspace erase-record --workspace ws-1 --key "$K" --operator op-1
quiet "$HOSTBIN" workspace delete-memory --workspace ws-1 --operator op-1
quiet "$HOSTBIN" workspace delete-memory --workspace ws-1 --directory "$D" --operator op-1
quiet timeout 20 "$HOSTBIN" gateway --tools '{"request_id":"launch","versions":[1],"workspace":"ws-1","principal":"me","host_session":"tools-1","sources":["memory"],"operations":["find","read"]}'
quiet eidnara daemon status
quiet eidnara daemon doctor
quiet eidnara projects
quiet eidnara review status
quiet eidnara daemon restart
quiet eidnara daemon stop
quiet eidnara daemon start
quiet "$HOSTBIN" stop
quiet "$HOSTBIN" start
quiet "$HOSTBIN" restart
sums "$S/globex/data" > "$S/globex-after.sums"
echo "@@ files under the second organization's root behind the first one's commands: $(wc -l < "$S/globex-after.sums")"
echo "@@ files whose sum differs, were added or are gone: $(diff "$S/globex-before.sums" "$S/globex-after.sums" | grep -c '^[<>]')"
echo "@@ sha256 of the two lists: $(sha256sum < "$S/globex-before.sums" | cut -c1-16) $(sha256sum < "$S/globex-after.sums" | cut -c1-16)"
as globex eidnara daemon start | head -2
