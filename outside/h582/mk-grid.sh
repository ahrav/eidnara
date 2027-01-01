#!/bin/bash
# Outside seat h582: the case file of session q: labels of a name, a separator and a value, each handed in as the first
# field of a refer under a plain key, to map which the build refuses. Every label is made up. Usage: mk-grid.sh <out.tsv>
set -eu
out=$1
names=(key api_key issue_key sort_key access_key private_key token token_type auth authorization password passphrase pwd secret secret_name credential session signature cert bearer owner status)
values=(PORT-1234 title 48213 true none alice a1b2c3d4e5f6 prod/db/reports)
seps=('=' ': ' ' = ' ' ')
c() { printf '%s\t%s\t%s\n' "$1" "$2" "$3"; }
{
c bq "bound: version 2, workspace ws-q" '{"bind":{"request_id":"@ID@","versions":[2],"workspace":"ws-q","principal":"p-1","host_session":"s-@ID@","sources":["memory","host_references"],"operations":["find","read","write","end"]}}'
n=0
for name in "${names[@]}"; do for sep in "${seps[@]}"; do for value in "${values[@]}"; do
  n=$((n+1)); id=$(printf 'q%03d' "$n")
  line=$(jq -c -n --arg k "doc/$id" --arg f "$name$sep$value" '{write:{request_id:"@ID@",handle:"@H@",source:"host_references",write_id:"w-@ID@",deadline_ms:5000,refer:{key:$k,revision:1,order:1,fields:[$f]}}}')
  c "$id" "$name|$sep|$value" "$line"
done; done; done
} > "$out"
