#!/usr/bin/env bash
# seat h515: the row H7: a memory kept for one person, under the host's own id that was named for the project (data root k, behind h.sh)
export ROOT=k BUILD=proto
. /data/tsw/tmp/h515.PBlvGe/env.sh
AH="$S/p/alpha-h"
bud() { jq -c -n --arg w "$1" --arg p "${2:-alice}" '{versions:[1,2],workspace:$w,principal:$p,host_session:"s-1",sources:["memory"],operations:["find","read"]}'; }
up
note "H7 a memory kept for alice alone, seeded at the folder (a mapped statement with author alice and own true); read as alice and as bob, through a mapped Bind at the folder and through the host's id ws-host"
st=$(jq -c -n --arg d "$AH" --argjson m "$(mem "alpha rule 16: alice keeps her own tide table")" '{workspace:"ws-alpha",directory:$d,existing_project:true,author:"alice",own:true,write:{put:{name:"own16",memory:$m}}}')
echo "\$ host gateway --seed '$st'" | sed "s|$S|\$S|g" >> $W; host gateway --seed "$st" 2>&1 | tee -a $W | tee "$S/h7.seed"
jq -r '[.object_id,.revision]|join(" ")' "$S/h7.seed" > "$S/keys-h7.txt"
for who in alice bob; do
  answers h7-mapped-$who "$(bm ws-alpha "$AH" $who)" "$S/keys-h7.txt"
  answers h7-host-$who "$(bud ws-host $who)" "$S/keys-h7.txt"
  cmpa h7-mapped-$who h7-host-$who
  echo "  as $who, the Read of alice's own memory: mapped $(sed -n 3p "$S/ans-h7-mapped-$who.txt" | jq -c '{outcome, scope:.provenance.scope}'), host's id $(sed -n 3p "$S/ans-h7-host-$who.txt" | jq -c '{outcome, scope:.provenance.scope}')" | tee -a $W
done
down
