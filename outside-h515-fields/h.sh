#!/usr/bin/env bash
# seat h515: the rows H: an existing project reached under a workspace id of the host's own, by the prototype's `workspace link` without --to
# (the fourth form of the prototype: a link may name a workspace id; an empty source names nothing). The data root k, the copy base put back.
export ROOT=k BUILD=proto
. /data/tsw/tmp/h515.PBlvGe/env.sh
A="$S/p/alpha"; AH="$S/p/alpha-h"
bud() { jq -c -n --arg w "$1" --arg p "${2:-alice}" --argjson v "${3:-[1,2]}" '{versions:$v,workspace:$w,principal:$p,host_session:"s-1",sources:["memory"],operations:["find","read","write"]}'; }
echo "the prototype's build, fourth form (uncommitted over 7687530432 at this minute): sha256 $(sha256sum < $prog | cut -c1-64)" | tee -a $W
note "H0 the copy base put back (alpha with its ten memories at \$S/p/alpha, beta with three); a mapped Bind at alpha; a Bind of the host's own id ws-host, which no statement maps, before any act"
rm -rf "$S/p/alpha-14" "$S/p/zeta" "$S/p/alpha" "$AH"; mkdir -p "$A/.git"; back base
answers h0-mapped "$(bm ws-alpha "$A")" "$S/keys-alpha.txt"; cmpa t0-alpha h0-mapped
answers h0-host "$(bud ws-host)" "$S/keys-alpha.txt"
note "H1 the act: the host's id is named for the project's memory, with no folder"
run host workspace link --workspace ws-host --from "$A" --operator op1
answers h1-host "$(bud ws-host)" "$S/keys-alpha.txt"; cmpa t0-alpha h1-host
answers h1-host-v1 "$(bud ws-host alice '[1]')" "$S/keys-alpha.txt"
answers h1-mapped "$(bm ws-alpha "$A")" "$S/keys-alpha.txt"; cmpa t0-alpha h1-mapped
note "H2 controls: another id of the host's that was not named (ws-other); the neighbour beta; a link whose --from never held a project"
answers h2-other "$(bud ws-other)" "$S/keys-alpha.txt"
answers h2-beta "$(bm ws-beta "$S/p/beta")" "$S/keys-beta.txt"; cmpa t0-beta h2-beta
run host workspace link --workspace ws-typo --from "$S/p/never-was" --operator op1
note "H3 the folder renamed (mv \$S/p/alpha \$S/p/alpha-h), no act: the host's id, then a mapped Bind at the new folder"
mv "$A" "$AH"
answers h3-host "$(bud ws-host)" "$S/keys-alpha.txt"; cmpa t0-alpha h3-host
answers h3-mapped "$(bm ws-alpha "$AH")" "$S/keys-alpha.txt"
note "H4 the operator's rename for the folder; a mapped Bind at the new folder; the host's id once more"
run host workspace rename --workspace ws-alpha --from "$A" --to "$AH" --operator op1
answers h4-mapped "$(bm ws-alpha "$AH")" "$S/keys-alpha.txt"; cmpa t0-alpha h4-mapped
answers h4-host "$(bud ws-host)" "$S/keys-alpha.txt"; cmpa t0-alpha h4-host
note "H5 one write through the host's binding (version 2, a put), read through a mapped Bind at the folder and through the host's id"
coproc GW { "$prog" gateway 2>>"$S/gw-h5.err"; }
send() { printf '%s\n' "$1" >&"${GW[1]}"; IFS= read -r -t 30 ans <&"${GW[0]}"; echo "> $(sed -E 's/"handle":"[0-9a-f]{8,}"/"handle":"H"/' <<<"$1")" >> $W; echo "< $(sed -E 's/"handle":"[0-9a-f]{8,}"/"handle":"H"/' <<<"$ans")" >> $W; }
send "$(jq -c -n --argjson b "$(bud ws-host)" '{bind: ({request_id:"b-1"} + $b)}')"; h=$(jq -r .handle <<<"$ans")
send "$(jq -c -n --arg h "$h" '{write:{request_id:"w-1",handle:$h,source:"memory",write_id:"h5-1",deadline_ms:5000,put:{content:{category:"RULE",summary:"alpha rule 15: written under the host own id",rationale:""}}}}')"
echo "  the write's answer: $(cut -c1-200 <<<"$ans")" | tee -a $W; K=$(jq -r '.key // empty' <<<"$ans"); exec {GW[1]}>&-; wait "$GW_PID" 2>/dev/null
echo "$K 1" > "$S/keys-h5.txt"
answers h5-mapped "$(bm ws-alpha "$AH")" "$S/keys-h5.txt"; answers h5-host "$(bud ws-host)" "$S/keys-h5.txt"; cmpa h5-mapped h5-host
run host workspace show --workspace ws-host
run host workspace show --workspace ws-alpha --directory "$AH"
note "H6 the project's own switch: .eidnara/eidnara.jsonc in the folder turns memory off; a mapped Bind at the folder, then the host's id"
mkdir -p "$AH/.eidnara"; printf '{"memory":{"enabled":false}}\n' > "$AH/.eidnara/eidnara.jsonc"
answers h6-mapped "$(bm ws-alpha "$AH")" "$S/keys-alpha.txt"
answers h6-host "$(bud ws-host)" "$S/keys-alpha.txt"
rm -rf "$AH/.eidnara"
down
