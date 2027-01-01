#!/bin/bash
# Outside seat h582: the case file of session o: what a refused refer leaves of its order, and hand-ins at the bounds
# that the contract gives (512 bytes of fields, 16 fields, a key of 512 bytes, revisions and orders from 0 to 2^53-1)
# with characters that the stored form escapes. Every secret-looking string is made up. Usage: mk-bounds.sh <out.tsv>
set -eu
out=$1
c() { printf '%s\t%s\t%s\n' "$1" "$2" "$3"; }
wr() { jq -c -n --argjson form "$1" '{write:({request_id:"@ID@",handle:"@H@",source:"host_references",write_id:"w-@ID@",deadline_ms:5000}+$form)}'; }
find_() { printf '{"find":{"request_id":"@ID@","handle":"@H@","query":"%s","sources":["host_references"],"limit":8,"deadline_ms":5000}}' "$1"; }
link='sftp://reader:Zq7mK2pX9vR4h582@files.example.test/reports/q4.pdf'
{
c bo "bound: version 2, workspace ws-o" '{"bind":{"request_id":"@ID@","versions":[2],"workspace":"ws-o","principal":"p-1","host_session":"s-@ID@","sources":["memory","host_references"],"operations":["find","read","write","end"]}}'
c o01 "a first refer of a key at order 5 with a link that carries a password" "$(wr "$(jq -c -n --arg l "$link" '{refer:{key:"doc/o-same",revision:1,order:5,fields:["ledger mko01f",$l]}}')")"
c o02 "the key at the same order 5 without the link" "$(wr '{"refer":{"key":"doc/o-same","revision":1,"order":5,"fields":["ledger mko02f"]}}')"
c o03 "a refer of a second key at order 1 (control)" "$(wr '{"refer":{"key":"doc/o-over","revision":1,"order":1,"fields":["ledger mko03f"]}}')"
c o04 "that key at order 2 with the link" "$(wr "$(jq -c -n --arg l "$link" '{refer:{key:"doc/o-over",revision:2,order:2,fields:["ledger mko04f",$l]}}')")"
c o05 "a Find for the field that stood ahead of the refused hand-in" "$(find_ mko03f)"
c o06 "that key at the same order 2 without the link" "$(wr '{"refer":{"key":"doc/o-over","revision":2,"order":2,"fields":["ledger mko06f"]}}')"
c o07 "fields of 512 bytes together, 499 of them quotation marks" "$(wr "$(jq -c -n '{refer:{key:"doc/o-quotes",revision:1,order:1,fields:[("\"" * 499),"ledger mko07f"]}}')")"
c o08 "fields of 512 bytes together, 499 of them the control character U+0001" "$(wr "$(jq -c -n '{refer:{key:"doc/o-ctl",revision:1,order:1,fields:[("\u0001" * 499),"ledger mko08f"]}}')")"
c o09 "16 fields of 32 bytes each" "$(wr "$(jq -c -n '{refer:{key:"doc/o-16",revision:1,order:1,fields:([range(0;15)|("f" * 32)] + [("ledger mko09f" + ("x" * 19))])}}')")"
c o10 "a key of 512 bytes" "$(wr "$(jq -c -n '{refer:{key:("k" * 512),revision:1,order:1,fields:["ledger mko10f"]}}')")"
c o11 "a key that holds a tab and a line feed" "$(wr "$(jq -c -n '{refer:{key:"doc/o\tline\nbreak",revision:1,order:1,fields:["ledger mko11f"]}}')")"
c o12 "a key that holds U+0000" "$(wr "$(jq -c -n '{refer:{key:"doc/o\u0000nul",revision:1,order:1,fields:["ledger mko12f"]}}')")"
c o13 "a field that holds U+0000" "$(wr "$(jq -c -n '{refer:{key:"doc/o-fnul",revision:1,order:1,fields:["a\u0000b","ledger mko13f"]}}')")"
c o14 "16 empty fields" "$(wr "$(jq -c -n '{refer:{key:"doc/o-empty",revision:1,order:1,fields:[range(0;16)|""]}}')")"
c o15 "revision 0 and order 0" "$(wr '{"refer":{"key":"doc/o-zero","revision":0,"order":0,"fields":["ledger mko15f"]}}')"
c o16 "revision 2^53-1 and order 2^53-1" "$(wr '{"refer":{"key":"doc/o-max","revision":9007199254740991,"order":9007199254740991,"fields":["ledger mko16f"]}}')"
c o17 "a key and a field with letters outside the basic plane" "$(wr "$(jq -c -n '{refer:{key:"doc/o-\ud83d\udea2-hafen",revision:1,order:1,fields:["ledger mko17f \ud83d\udea2"]}}')")"
for n in 07 08 09 10 11 12 13 15 16 17; do c "x$n" "a Find for the marker of o$n" "$(find_ "mko${n}f")"; done
} > "$out"
