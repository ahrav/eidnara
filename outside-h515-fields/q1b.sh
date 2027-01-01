#!/usr/bin/env bash
# seat h515: two rows beside the lead's first question, on the same build (fa8c42963b) and data root (k2669), with gateways alone:
# Q1-I a name seeded again at the new folder behind the import; Q1-J an existing project handed to a workspace id of the host's own, and that host's folder renamed.
export ROOT=k2669 BUILD=t2669
. /data/tsw/tmp/h515.PBlvGe/env.sh
A="$S/p2669/alpha"; AR="$S/p2669/alpha-renamed"
up
note "Q1-I the build of fa8c42963b: the second memory seeded again under its name and with its text at the new folder, behind the import (the prototype's row P6 on this road)"
sput "$(map ws-alpha "$AR")" a2 "alpha rule 2: berth 2 takes ships of forty metres"
GWLOG=/dev/null "$S/gw.sh" "$(bm ws-alpha "$AR")" "find:berth 2 takes" > "$S/last-q1i.gw"; cat "$S/last-q1i.gw" >> $W
echo "  a Find of 'berth 2 takes' at the new folder: $(sed -n 's/^< //p' "$S/last-q1i.gw" | sed -n 2p | jq -c '{outcome:(.sources|map(.outcome)), results:(.results|length), keys:[.results[].key]}')" | tee -a $W
run host workspace show --workspace ws-alpha --directory "$AR"
B="$S/p2669/beta"; mkdir -p "$B/.git"
note "Q1-J an existing project (\$S/p2669/beta, five memories under a mapped statement) handed to a workspace id of the host's own (ws-stable, no directory), by archive, export and import; then that host's folder renamed"
M=$(map ws-beta "$B"); : > "$S/keys-q1j.txt"
for i in 1 2 3 4 5; do sput "$M" "b$i" "beta rule $i: crane $i lifts thirty tonnes" | jq -r '[.object_id,.revision]|join(" ")' >> "$S/keys-q1j.txt"; done
answers q1j-mapped-before "$(bm ws-beta "$B")" "$S/keys-q1j.txt"
run host workspace archive --workspace ws-beta --directory "$B" --operator op1
run host workspace export --workspace ws-beta --directory "$B" --operator op1 --to "$S/beta-2669.export"
run host workspace import --workspace ws-stable --operator op1 --from "$S/beta-2669.export"
run host workspace show --workspace ws-stable
bud() { jq -c -n --arg w "$1" --arg d "$2" '{versions:[1,2],workspace:$w,principal:"alice",host_session:"s-1",sources:["memory"],operations:["find","read"],directory:$d}'; }
answers q1j-own-oldkeys "$(bud ws-stable "$B")" "$S/keys-q1j.txt"
sed -n 2p "$S/ans-q1j-own-oldkeys.txt" | jq -r '.results[] | "\(.key) \(.revision)"' > "$S/keys-q1j-found.txt"
echo "  the Find's results under the host's own id (key, revision, label, provenance): $(sed -n 2p "$S/ans-q1j-own-oldkeys.txt" | jq -c '[.results[] | [.key, .revision, .label, .provenance.scope]]')" | tee -a $W
answers q1j-own-newkeys "$(bud ws-stable "$B")" "$S/keys-q1j-found.txt"
mv "$B" "$B-renamed"
note "Q1-J the folder renamed (mv \$S/p2669/beta \$S/p2669/beta-renamed): the host's own id with the new folder in Bind's directory, and a mapped Bind at the new folder"
answers q1j-own-renamed "$(bud ws-stable "$B-renamed")" "$S/keys-q1j-found.txt"; cmpa q1j-own-newkeys q1j-own-renamed
answers q1j-mapped-renamed "$(bm ws-beta "$B-renamed")" "$S/keys-q1j.txt"
down
