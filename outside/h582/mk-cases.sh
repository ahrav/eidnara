#!/bin/bash
# Outside seat h582: writes the case files of the cause table into the directory given. Every secret-looking string is
# made up for this seat and belongs to no system. Usage: mk-cases.sh <dir>
set -eu
dir=$1; mkdir -p "$dir"
c() { printf '%s\t%s\t%s\n' "$1" "$2" "$3"; }
# wr <source> <form object as JSON>: one write line, its write_id made from the case's id.
wr() { jq -c -n --arg s "$1" --argjson form "$2" '{write:({request_id:"@ID@",handle:"@H@",source:$s,write_id:"w-@ID@",deadline_ms:5000}+$form)}'; }
# rf <key> <revision> <order> <field>...: the form `refer`.
rf() { k=$1; r=$2; o=$3; shift 3; jq -c -n --arg k "$k" --argjson r "$r" --argjson o "$o" '{refer:{key:$k,revision:$r,order:$o,fields:$ARGS.positional}}' --args "$@"; }
rt() { jq -c -n --arg k "$1" --argjson r "$2" --argjson o "$3" '{retire:{key:$k,revision:$r,order:$o}}'; }
bind() { # bind <versions> <principal> <sources> <operations>
  printf '{"bind":{"request_id":"@ID@","versions":%s,"workspace":"ws-a","principal":"%s","host_session":"s-@ID@","sources":%s,"operations":%s}}' "$1" "$2" "$3" "$4"; }
find_() { printf '{"find":{"request_id":"@ID@","handle":"@H@","query":"%s","sources":["host_references"],"limit":8,"deadline_ms":5000}}' "$1"; }
full='["memory","host_references"]'; ops='["find","read","write","end"]'
AWSID=AKIAQ7ZXMPLE5KD3WV2N
URLPW='sftp://reader:Zq7mK2pX9vR4h582@files.example.test/reports/q4.pdf'
many=$(jq -c -n '[range(0;17)|"f\(.)"]'); long=$(printf 'mk-a14-%0506d' 7)
{
c b1 "bound: version 2, memory and host_references, find read write end" "$(bind '[2]' p-1 "$full" "$ops")"
c a01 "written: a first refer (control)" "$(wr host_references "$(rf doc/plan-7 4 12 'harbor plan mka01' 'team north')")"
c a02 "written: the same refer sent again" "$(wr host_references "$(rf doc/plan-7 4 12 'harbor plan mka01' 'team north')")"
c a03 "changed: a refer at a lower order" "$(wr host_references "$(rf doc/plan-7 5 11 'harbor plan mka03')")"
c a04 "changed: a refer at the same order with other fields" "$(wr host_references "$(rf doc/plan-7 4 12 'harbor plan mka04')")"
c a05 "a retire with no order, as the text of 31 December had it" '{"write":{"request_id":"@ID@","handle":"@H@","source":"host_references","write_id":"w-@ID@","deadline_ms":5000,"retire":{"key":"doc/plan-7","revision":4}}}'
c a06 "changed: a retire below the order of the hand-in" "$(wr host_references "$(rt doc/plan-7 4 11)")"
c a07 "written: a retire at the order of the hand-in" "$(wr host_references "$(rt doc/plan-7 4 12)")"
c a08 "missing: a refer of the retired key at its last order" "$(wr host_references "$(rf doc/plan-7 4 12 'harbor plan mka08')")"
c a09 "missing: a retire of a key never handed in" "$(wr host_references "$(rt doc/none-mka09 1 1)")"
c a10 "a refer that holds a member content beside its four" '{"write":{"request_id":"@ID@","handle":"@H@","source":"host_references","write_id":"w-@ID@","deadline_ms":5000,"refer":{"key":"doc/body-mka10","revision":1,"order":1,"fields":["ledger mka10f"],"content":"BODYMARKa10 the whole text of the record as the host holds it"}}}'
c a11 "a put of host_references" "$(wr host_references '{"put":{"content":{"category":"note","summary":"BODYMARKa11 the whole text of the record","rationale":""}}}')"
c a12 "a write that holds content beside the form refer" '{"write":{"request_id":"@ID@","handle":"@H@","source":"host_references","write_id":"w-@ID@","deadline_ms":5000,"refer":{"key":"doc/body-mka12","revision":1,"order":1,"fields":["ledger mka12f"]},"content":{"category":"note","summary":"BODYMARKa12 the whole text","rationale":""}}}'
c a13 "a refer of 17 fields" "$(wr host_references "$(jq -c -n --argjson f "$many" '{refer:{key:"doc/many-mka13",revision:1,order:1,fields:$f}}')")"
c a14 "a refer whose one field holds 513 bytes" "$(wr host_references "$(rf doc/long-mka14 1 1 "$long")")"
c a15 "a refer at the order 2^53" "$(wr host_references '{"refer":{"key":"doc/order-mka15","revision":1,"order":9007199254740992,"fields":["ledger mka15f"]}}')"
c a16 "a refer whose revision is a string" '{"write":{"request_id":"@ID@","handle":"@H@","source":"host_references","write_id":"w-@ID@","deadline_ms":5000,"refer":{"key":"doc/rev-mka16","revision":"4","order":1,"fields":["ledger mka16f"]}}}'
c a17 "a write that holds refer and retire" "$(wr host_references '{"refer":{"key":"doc/two-mka17","revision":1,"order":1,"fields":["ledger mka17f"]},"retire":{"key":"doc/two-mka17","revision":1,"order":1}}')"
c a18 "a refer sent to the source memory" "$(wr memory "$(rf doc/mem-mka18 1 1 'ledger mka18f')")"
c a19 "a write that names a workspace" "$(wr host_references '{"workspace":"ws-a","refer":{"key":"doc/ws-mka19","revision":1,"order":1,"fields":["ledger mka19f"]}}')"
c a20 "a refer with a deadline of 6000 ms" '{"write":{"request_id":"@ID@","handle":"@H@","source":"host_references","write_id":"w-@ID@","deadline_ms":6000,"refer":{"key":"doc/dl-mka20","revision":1,"order":1,"fields":["ledger mka20f"]}}}'
c a21 "a refer whose key has the form of a cloud key id" "$(wr host_references "$(rf "iam/access-key/$AWSID" 1 1 'ledger mka21f')")"
c a22 "a refer whose field is a link with a password" "$(wr host_references "$(rf doc/link-mka22 1 1 "$URLPW" 'ledger mka22f')")"
c a23 "a refer whose two fields read as a secret side by side" "$(wr host_references "$(rf doc/side-mka23 1 1 'password:' 'Zq7mK2pX9vR4side23')")"
c a24 "a refer whose key holds a mark of the store" "$(wr host_references "$(rf 'doc/<REDACTED:password>/mka24' 1 1 'ledger mka24f')")"
c a25 "a Read of the source" '{"read":{"request_id":"@ID@","handle":"@H@","source":"host_references","key":"doc/plan-7","revision":4,"deadline_ms":5000}}'
c a26 "a refer with an empty key" "$(wr host_references "$(rf '' 1 1 'ledger mka26f')")"
c a27 "a refer whose key holds 513 bytes" "$(wr host_references "$(rf "$(printf 'mka27-%0507d' 7)" 1 1 'ledger mka27f')")"
c a28 "a refer sent to the source host_records" "$(wr host_records "$(rf doc/rec-mka28 1 1 'ledger mka28f')")"
c a29 "a refer under a handle of no binding" '{"write":{"request_id":"@ID@","handle":"another-handle","source":"host_references","write_id":"w-@ID@","deadline_ms":5000,"refer":{"key":"doc/h-mka29","revision":1,"order":1,"fields":["ledger mka29f"]}}}'
c a30 "a refer whose field is a number" "$(wr host_references '{"refer":{"key":"doc/num-mka30","revision":1,"order":1,"fields":[48213]}}')"
c a31 "a refer with no write_id" '{"write":{"request_id":"@ID@","handle":"@H@","source":"host_references","deadline_ms":5000,"refer":{"key":"doc/wid-mka31","revision":1,"order":1,"fields":["ledger mka31f"]}}}'
c a32 "a refer at order 0 (control: the least order)" "$(wr host_references "$(rf doc/zero-mka32 1 0 'ledger mka32f')")"
c a33 "found: a Find of a standing reference (control)" "$(find_ mka32f)"
c a34 "a Find for a word of a refused hand-in" "$(find_ mka22f)"
c a35 "ended: an end of the source" '{"end":{"request_id":"@ID@","handle":"@H@","source":"host_references"}}'
c a36 "a refer behind the end of the source" "$(wr host_references "$(rf doc/end-mka36 1 1 'ledger mka36f')")"
c a37 "a retire behind the end of the source" "$(wr host_references "$(rt doc/zero-mka32 1 0)")"
c a38 "a Find behind the end of the source" "$(find_ mka32f)"
} > "$dir/a.tsv"
{
c b2 "bound: version 1 alone" "$(bind '[1]' p-1 "$full" '["find","read"]')"
c c01 "a refer on a binding of version 1" "$(wr host_references "$(rf doc/v1-mkc01 1 1 'ledger mkc01f')")"
} > "$dir/b.tsv"
{
c b3 "bound: version 2, sources memory alone" "$(bind '[2]' p-1 '["memory"]' "$ops")"
c c02 "a refer on a binding whose Bind did not list the source" "$(wr host_references "$(rf doc/nolist-mkc02 1 1 'ledger mkc02f')")"
} > "$dir/c.tsv"
{
c b4 "bound: version 2, operations find alone" "$(bind '[2]' p-1 "$full" '["find"]')"
c c03 "a refer on a binding whose Bind did not list write" "$(wr host_references "$(rf doc/nowrite-mkc03 1 1 'ledger mkc03f')")"
} > "$dir/d.tsv"
{
c b5 "bound while memory is off" "$(bind '[2]' p-1 "$full" "$ops")"
c c04 "a refer on a binding made while memory is off" "$(wr host_references "$(rf doc/off-mkc04 1 1 'ledger mkc04f')")"
c c05 "a retire on a binding made while memory is off" "$(wr host_references "$(rt doc/zero-mka32 1 0)")"
c c06 "a Find on a binding made while memory is off" "$(find_ mka32f)"
} > "$dir/e.tsv"
{
c b6 "bound under an archive of the workspace" "$(bind '[2]' p-1 "$full" "$ops")"
c c07 "a refer under an archive of the workspace" "$(wr host_references "$(rf doc/arch-mkc07 1 1 'ledger mkc07f')")"
c c08 "a retire under an archive of the workspace" "$(wr host_references "$(rt doc/zero-mka32 1 0)")"
c c09 "a Find under an archive of the workspace" "$(find_ mka32f)"
} > "$dir/f.tsv"
{
c b7 "bound for a principal whose name has the form of a cloud key id" "$(bind '[2]' "$AWSID" "$full" "$ops")"
c c10 "a refer under a principal whose name reads as a secret" "$(wr host_references "$(rf doc/prin-mkc10 1 1 'ledger mkc10f')")"
c c11 "a Find under that principal" "$(find_ mkc10f)"
} > "$dir/g.tsv"
{
c c12 "a refer ahead of any Bind" "$(wr host_references "$(rf doc/nobind-mkc12 1 1 'ledger mkc12f')")"
} > "$dir/h.tsv"
