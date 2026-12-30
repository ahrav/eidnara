#!/usr/bin/env bash
# make-cases.sh: writes the two case files that are too long to keep, cases/d.txt (metadata at its bounds, long lists)
# and cases/m.txt (forty marked pointers for the scan of the data root), as this seat's runs had them.
S=/data/tsw/tmp/h360.eVDwVg; cd $S/cases || exit 1
gen() { # gen ID LABEL JQ-PROGRAM-for-the-candidates [QUERY]
  printf '# %s %s\n' "$1" "$2"; jq -cn --arg id "$1" --arg q "${4:-harbor}" "{find:{request_id:\$id,handle:\"@H@\",query:\$q,sources:[\"host_records\"],limit:32,deadline_ms:5000,candidates:($3)}}"; }
raw() { printf '# %s\n{"find":{"request_id":"%s","handle":"@H@","query":"harbor","sources":["host_records"],"limit":5,"deadline_ms":2000,"candidates":[%s]}}\n' "$1" "${1%% *}" "$2"; }
{
gen d01 '16 fields of 256 bytes (4,096 bytes together)' '[{source:"host_records",key:"doc-1",revision:1,fields:[range(16)|("harbor "+("m"*249))]}]'
gen d02 '16 fields, 4,097 bytes together' '[{source:"host_records",key:"doc-1",revision:1,fields:([range(15)|("harbor "+("m"*249))]+["harbor "+("m"*250)])}]'
gen d03 '17 fields of 10 bytes' '[{source:"host_records",key:"doc-1",revision:1,fields:[range(17)|"harbor 123"]}]'
gen d04 'one field of 4,096 bytes' '[{source:"host_records",key:"doc-1",revision:1,fields:["harbor "+("m"*4089)]}]'
gen d05 'one field of 1,365 three-byte letters (4,095 bytes)' '[{source:"host_records",key:"doc-1",revision:1,fields:["港"*1365]}]' '港'
gen d06 'one field of 1,366 three-byte letters (4,098 bytes)' '[{source:"host_records",key:"doc-1",revision:1,fields:["港"*1366]}]' '港'
raw 'd07 fields member missing (a pointer with no permitted metadata)' '{"source":"host_records","key":"doc-1","revision":1}'
raw 'd08 metadata as an object of names and values' '{"source":"host_records","key":"doc-1","revision":1,"fields":{"title":"harbor schedule","owner":"port office"}}'
raw 'd09 a field that is a number (a size)' '{"source":"host_records","key":"doc-1","revision":1,"fields":["harbor schedule",48213]}'
raw 'd10 a field that is a list of tags' '{"source":"host_records","key":"doc-1","revision":1,"fields":["harbor schedule",["port","tide"]]}'
raw 'd11 fields as one string' '{"source":"host_records","key":"doc-1","revision":1,"fields":"harbor schedule"}'
raw 'd12 a metadata member beside fields' '{"source":"host_records","key":"doc-1","revision":1,"fields":["harbor schedule"],"metadata":{"owner":"port office"}}'
raw 'd13 a title member in place of fields' '{"source":"host_records","key":"doc-1","revision":1,"title":"harbor schedule"}'
gen d14 '1,024 pointers of about 120 bytes of metadata' '[range(1024)|{source:"host_records",key:("wiki/"+(.|tostring)),revision:(.+1),fields:["page \(.) of the port handbook", "owner: port office", (if .%100==0 then "harbor schedule" else "tide table" end)]}]'
gen d15 '1,025 pointers' '[range(1025)|{source:"host_records",key:("wiki/"+(.|tostring)),revision:(.+1),fields:["harbor"]}]'
gen d16 '1,024 pointers at the bounds (512-byte keys, 4,096 bytes of fields)' '[range(1024)|{source:"host_records",key:(("k"*507)+("0000"+(.|tostring))[-5:]),revision:(.+1),fields:[("harbor "+("m"*4089))]}]'
gen d17 '1,024 pointers, entry 700 with a string revision' '[range(1024)|{source:"host_records",key:("wiki/"+(.|tostring)),revision:(if .==700 then "etag-700" else .+1 end),fields:["page \(.) of the port handbook","owner: port office"]}]'
gen d18 '1,024 pointers, entries 3 and 900 with one key' '[range(1024)|{source:"host_records",key:(if .==900 then "wiki/3" else "wiki/"+(.|tostring) end),revision:(.+1),fields:["page \(.) of the port handbook","owner: port office"]}]'
gen d19 '1,024 pointers, entry 700 with a key of 513 bytes' '[range(1024)|{source:"host_records",key:(if .==700 then ("k"*513) else "wiki/"+(.|tostring) end),revision:(.+1),fields:["page \(.) of the port handbook","owner: port office"]}]'
gen d20 '1,024 pointers, entry 700 without fields' '[range(1024)|({source:"host_records",key:("wiki/"+(.|tostring)),revision:(.+1)} + (if .==700 then {} else {fields:["page \(.) of the port handbook"]} end))]'
gen d21 '300 pointers (line under 64 KiB), entry 200 with a string revision' '[range(300)|{source:"host_records",key:("w/"+(.|tostring)),revision:(if .==200 then "etag" else .+1 end),fields:["harbor"]}]'
} > d.txt
{ printf '# m01 forty marked pointers\n'; jq -cn '{find:{request_id:"m01",handle:"@H@",query:"ZQXQUERY harbor",sources:["memory","host_records"],limit:32,deadline_ms:5000,candidates:[range(40)|{source:"host_records",key:("ZQXKEY-\(.)"),revision:(1000+.),fields:["ZQXFIELD\(.) harbor notice","owner ZQXOWNER\(.)"]}]}}'; } > m.txt
# cases/h.txt: the two long lists again under short deadlines
big=$(sed -n '/^# d16/{n;p}' d.txt); mid=$(sed -n '/^# d14/{n;p}' d.txt)
{ for ms in 1 5 10 12 15 20 50; do printf '# h16-%s the 1,024 pointers at the bounds, deadline %s ms\n' $ms $ms; printf '%s\n' "$big" | sed "s/\"request_id\":\"d16\"/\"request_id\":\"h16-$ms\"/; s/\"deadline_ms\":5000/\"deadline_ms\":$ms/"; done
  for ms in 1 2 3 5; do printf '# h14-%s the 1,024 pointers of 120 bytes, deadline %s ms\n' $ms $ms; printf '%s\n' "$mid" | sed "s/\"request_id\":\"d14\"/\"request_id\":\"h14-$ms\"/; s/\"deadline_ms\":5000/\"deadline_ms\":$ms/"; done; } > h.txt
# cases/k.txt: an empty list beside memory alone, then a line past the 16 MiB bound by escaping, then a plain line
{ printf '# k01 empty candidates, the Find names memory alone\n{"find":{"request_id":"k01","handle":"@H@","query":"harbor","sources":["memory"],"limit":5,"deadline_ms":2000,"candidates":[]}}\n'
  printf '# k02 1,024 pointers whose metadata is control characters (a line of over 16 MiB)\n'; jq -cn '{find:{request_id:"k02",handle:"@H@",query:"harbor",sources:["host_records"],limit:5,deadline_ms:5000,candidates:[range(1024)|{source:"host_records",key:("wiki/"+(.|tostring)),revision:1,fields:["\u0001"*4096]}]}}'
  printf '# k03 the next line behind it\n{"find":{"request_id":"k03","handle":"@H@","query":"harbor","sources":["host_records"],"limit":5,"deadline_ms":2000,"candidates":[{"source":"host_records","key":"wiki/12","revision":7,"fields":["harbor schedule"]}]}}\n'
} > k.txt
# cases/n.txt: one string revision on a line of exactly 65,536 bytes and on one of 65,537 (without the line feed)
mk() { base='{"find":{"request_id":"'$1'","handle":"0000000000000000000000000000000000000000000000000000000000000000","query":"harbor","sources":["host_records"],"limit":5,"deadline_ms":2000,"candidates":[{"source":"host_records","key":"a","revision":"etag","fields":["harbor"]},{"source":"host_records","key":"b","revision":1,"fields":["PAD"]}]}}'
  need=$(( $2 - ${#base} + 3 )); pad=$(head -c $need /dev/zero | tr '\0' 'm'); printf '%s' "${base/PAD/$pad}"; }
{ printf '# n01 a string revision on a line of 65,536 bytes\n'; mk n01 65536; printf '\n# n02 a string revision on a line of 65,537 bytes\n'; mk n02 65537; printf '\n'; } > n.txt
sed -i 's/"handle":"0\{64\}"/"handle":"@H@"/' n.txt
