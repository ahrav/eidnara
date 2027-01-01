#!/usr/bin/env bash
# case 4: a group of readers under one principal, and one member leaving
set -u
HERE=$(cd "$(dirname "$0")" && pwd); . "$HERE/../env.sh"; W="$S/case4"; rm -rf "$W"; mkdir -p "$W"; . "$HERE/../hostlib.sh"
WS=ws-c4-run${RUN:-1}
echo "--- the group's binding, as the contract's sentence gives it: the group's name as principal, host_references alone"
gw_start G; gw_bind G "$WS" group:north s-g '["host_references"]' '["find","write","end"]'
refer G wiki/oncall 3 1 '["brantholme oncall rota","team north"]'
refer G wiki/budget 5 1 '["brantholme budget","team north"]'
echo "--- carol and dave are members: the host sends each one's Find on the group's binding (one handle for both)"
find G brantholme '["host_references"]'; row 4 "carol, member of the group: Find on the group's binding" "$NREF" "expected 2"
find G brantholme '["host_references"]'; row 4 "dave, member of the group: Find on the group's binding" "$NREF" "expected 2"
echo "--- carol has a binding of her own too, with a record granted to her alone"
gw_start C; gw_bind C "$WS" carol s-c '["memory","host_references"]' '["find","read","write","end"]'
refer C notes/carol-1 1 1 '["brantholme private note"]'
find C brantholme '["host_references"]'; row 4 "carol on her own binding: Find (the group's two are another principal's)" "$NREF" "1: her own alone; the group's are found on G alone"
echo "--- carol leaves the group. What can the host send? (a) nothing: it stops sending her Finds on G; the line below is what a host that still forwards by the handle gets"
find G brantholme '["host_references"]'; row 4 "carol behind her leaving, a Find that still reaches the group's binding under its handle" "$NREF" "0 wanted by O2.4; nothing in the store or the binding tells her from dave"
echo "--- (b) a retire on carol's own binding of the group's keys"
retire C wiki/oncall 3; row 4 "retire of the group's key on carol's own binding: answer" "-" "$(printf '%s' "$ANS" | jq -c 'del(.request_id)')"
find G brantholme '["host_references"]'; row 4 "the group's binding behind that retire: Find" "$NREF" "2: nothing was taken out"
echo "--- (c) end of host_references on the group's binding"
end_ G host_references
find G brantholme '["host_references"]'; row 4 "dave, still a member, behind the end on the group's binding" "$NREF" "2 wanted: he is still a member; report $(printf '%s' "$ANS" | jq -c '.sources')"
gw_stop G; gw_stop C
echo "--- a group binding that lists memory beside host_references, against the sentence's 'alone': is it refused?"
gw_start G2; gw_bind G2 "$WS" group:north s-g2 '["memory","host_references"]' '["find","read","write","end"]'
row 4 "Bind of the group's principal with memory beside host_references: answer" "-" "$(printf '%s' "$ANS" | jq -c '{version,scope,refusal}')"
find G2 brantholme '["memory","host_references"]'; row 4 "dave on the new group binding" "$NREF" "expected 2"
gw_stop G2
