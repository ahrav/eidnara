#!/bin/bash
# Seat h307: the rows of the runs side by side, from table.ts. Usage: outside-h307/matrix.sh <runs-dir> <run> ...
dir=$1; shift
rows=$(mktemp "$dir/rows.XXXXXX")
bun outside-h307/table.ts "$dir" "$@" > "$rows"
c() { jq -r "$@" "$rows"; }
echo "## calls of the product by phase (purpose: total and outcomes)"
c '[.run, (.outageSeconds|tostring)+"s", "home " + (.ownCalls.home|tostring), "outage " + (.ownCalls.outage|tostring) + " (" + ((.ownBytes.outage/1024)|floor|tostring) + " kB)", "back " + (.ownCalls.back|tostring)] | join(" | ")'
echo "## outage, by purpose"
c '.run + " | " + ([.calls.outage | to_entries[] | .key[0:10] + " " + ([.value | to_entries[] | select(.key!="total") | .key[0:22] + "=" + (.value|tostring)] | join(","))] | join(" ; "))'
echo "## back, by purpose"
c '.run + " | " + ([.calls.back | to_entries[] | .key[0:10] + " " + ([.value | to_entries[] | select(.key!="total") | .key[0:22] + "=" + (.value|tostring)] | join(","))] | join(" ; ")) + " | order: " + (.backOrder|join(" "))'
echo "## longest call (ms) in the outage by purpose; resent bodies"
c '.run + " | " + ([.longestCallMs.outage | to_entries[] | .key[0:10] + "=" + (.value|tostring)] | join(" ")) + " | resent " + (.resentBodies|tostring)'
echo "## turns: outage max ms, median, count over 1 s, errors; back max"
c '[.run, (.turns.outage.maxMs|tostring), (.turns.outage.medianMs|tostring), (.turns.outage.over1s|tostring), (.turns.outage.errors|tostring), (.turns.outage.slowest // ""), "back " + (.turns.back.maxMs|tostring)] | join(" | ")'
echo "## tools in the outage: memory create good/asked, search good/asked, reduce good/asked; whole tool results near day end"
c '[.run, (.memoryCreate.outage.good|tostring)+"/"+(.memoryCreate.outage.asked|tostring), (.search.outage.good|tostring)+"/"+(.search.outage.asked|tostring), (.reduce.outage.good|tostring)+"/"+(.reduce.outage.asked|tostring), (.toolResultsWholeNearDayEnd // "")] | join(" | ")'
echo "## readings: capture (completed/failed/pending), segments, stored rules plain+corrected, publish failures, pi child starts"
for label in home outageEnd recovered; do
c --arg l "$label" '[.run, $l, ((.[$l].capture // {})|tostring), "seg " + ((.[$l].segments // "-")|tostring), "rules " + ((.[$l].rulesStoredPlain // "-")|tostring) + "+" + ((.[$l].rulesStoredCorrected // "-")|tostring), "pubfail " + ((.[$l].publishFailures // "-")|tostring), "childStarts " + ((.[$l].piChildStarts // "-")|tostring), "marker files " + ((.[$l].portalMarkerFiles // [])|length|tostring)] | join(" | ")'
done
echo "## fresh sessions' blocks (strict): lines, plain rules, corrected, twice, facts"
c '.run + " | " + ([.freshBlocks[] | "lines " + (.lines|tostring) + " plain " + (.plain|tostring) + " corr " + (.corrected|tostring) + " twice [" + .twice + "] facts [" + .facts + "] bytes " + (.bytes|tostring) + (if .portal then " PORTAL" else "" end)] | join(" || "))'
echo "## fresh sessions by the meter's own scan (wave 1's OpenCode runs have no dump): rules, twice, facts"
c '.run + " | " + ([.fresh[] | .at + ": [" + (.memRules // "") + "] twice [" + (.twice // "") + "] facts [" + (.memFacts // "") + "] bytes " + (.memBytes|tostring)] | join(" || "))'
echo "## what the status counts (A1): outage end, then recovered"
c '.run + " | " + ((.outageEnd.usage // {})|tostring) + " || " + ((.recovered.usage // {})|tostring)' | cut -c1-900
echo "## told"
c '.run + " | " + ([.told | to_entries[] | (.value|tostring) + "x " + .key[0:150]] | join(" ;; "))' | cut -c1-1300
echo "## footers"
c '.run + " | " + ([.footers | to_entries[] | (.value|tostring) + "x " + .key[0:70]] | join(" ;; "))' | cut -c1-600
echo "## portal marker in requests; exit"
c '[.run, (.portalMarkerInRequests|tostring), .exit] | join(" | ")'
rm -f "$rows"
