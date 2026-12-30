#!/bin/bash
# return.sh <root> <tag> <label> <dir> <first prefix>: the first holder returns behind its end. Its own Pi sessions are
# opened again from copies of their own session files (the harness's transcript, which no delete of the product
# reaches), one question is typed in each, and the extractor answers. Then a Find asks what is memory again.
#   pi-return-main1.*, pi-return-late1.*   the two sessions resumed; *.extract-requests.json is what the model was sent
#   gw-return.out                          Find and Read under version 2 as pat, behind both sessions
set -uo pipefail
. "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/env.sh"
root="$1"; tag="$2"; label="$3"; dir="$4"; p="$5"
out="$SCR/ans/$tag"; mkdir -p "$out"; work="$out/pi"; mkdir -p "$work/sessions"
export H287_SLOW_MS=0
cp "$SCR/life/b0-$label/pi/sessions/main1.jsonl" "$SCR/life/b0-$label/pi/sessions/late1.jsonl" "$work/sessions/"
printf '%s\n' '[{"say":"What do we know here?"},{"wait_ms":8000}]' > "$out/return.steps.json"
for s in main1 late1; do
  echo "return $s: $(H287_CALL_PREFIX=return- pi_day "$root" "$dir" "$work" "$s" "$out/return.steps.json")" >> "$out/pi.log"
  for f in out.json last-request.json extract-requests.json; do cp "$work/$s.$f" "$out/pi-return-$s.$f" 2>/dev/null; done
done
{ jq -cn --arg a "${p}a ${p}b ${p}c ${p}d" '{find_read:{query:$a}}'; jq -cn --arg a "${p}e ${p}f ${p}g ${p}h" '{find_read:{query:$a}}'; } > "$out/queries.jsonl"
gw "$root" "$(jq -cn --arg w "$label" --arg d "$dir" '{versions:[1,2],workspace:$w,principal:"pat",host_session:"hs-1",sources:["memory"],operations:["find","read"],directory:$d,existing_project:true}')" "$out/queries.jsonl" > "$out/gw-return.out" 2>&1
"$TOOLS/return-facts.sh" "$SCR/ans" "$tag" > "$out/return.txt"
cat "$out/return.txt"
