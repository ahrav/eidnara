#!/usr/bin/env bash
# The result table of the noninterference measurement, from the runs that batch.sh left (outside seat h362).
# usage: table.sh [OUT_DIR]
set -euo pipefail
export LC_ALL=C
S=$(cat ~/research/outside/scratch-path.txt); cd "${1:-$S/out}"
normlog() { sed -E 's/^[0-9T:Z-]+ //; s/=[0-9]+\.[0-9]+/=#/g; s/finished in [0-9.]+s/finished in #/' "$1"; }
short() { cut -f1 "$1" | sed -E 's/objects\/[0-9a-f]+\/[0-9a-f]+/objects\/XX\/DIGEST/; s/objects\/[0-9a-f]+#/objects\/XX#/; s/\/[0-9]+/\/N/g; s/^.*(store\.db|kernel\.sqlite)://; s/^kernel\/artifacts\///' | sort -u | tr '\n' ' '; }
printf 'harness\tbase\tother\tkeys\tlines\tprompt lines\tlog lines\tserved behind the fold\twhich keys\n'
for h in pi opencode daemon-test; do
  for f in $h-*.tsv; do ~/research/outside/h362/norm.sh "$f" > "${f%.tsv}.set"; done
  ~/research/outside/h362/mask.sh $h-A[1-5].set > $h-A.mask
  ~/research/outside/h362/mask.sh $h-UA[1-3].set > $h-UA.mask
  ~/research/outside/h362/mask.sh $h-GA[1-5].set > $h-GA.mask
  row() { # base other mask
    ~/research/outside/h362/flows.sh $h-$1.set $h-$2.set $h-$3.mask > $h-$1-$2.flows || true
    local keys lines prompts logs served n d l
    keys=$(cut -f1 $h-$1-$2.flows | sort -u | wc -l); lines=$(wc -l < $h-$1-$2.flows)
    prompts=$(diff $h-$1.prompts.txt $h-$2.prompts.txt | grep -c '^[<>]' || true)
    logs=$(diff <(normlog $h-$1.log) <(normlog $h-$2.log) | grep -c '^[<>]' || true)
    n=$(grep -c '"action"' $h-$1.served.jsonl); d=0
    for l in $((n-1)) $n; do cmp -s <(sed -n "${l}p" $h-$1.served.jsonl) <(sed -n "${l}p" $h-$2.served.jsonl) || d=$((d+1)); done
    printf '%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s of 2\t%s\n' $h $1 $2 $keys $lines $prompts $logs $d "$(short $h-$1-$2.flows)"
  }
  for other in A2 A3 A4 A5 B1 Dd E1 Ct Cb Cs Dl E2 E3; do row A1 $other A; done
  for other in UA2 UA3 UB1 UE1; do row UA1 $other UA; done
  for other in GA2 GA3 GA4 GA5 G0 Gargs GB Gres Gans Gtyp; do row GA1 $other GA; done
  echo "# $h: leaves $(wc -l < $h-A1.set), keys $(cut -f1 $h-A1.set | sort -u | wc -l), masked keys $(wc -l < $h-A.mask); unlisted: leaves $(wc -l < $h-UA1.set), keys $(cut -f1 $h-UA1.set | sort -u | wc -l), masked $(wc -l < $h-UA.mask); further step: leaves $(wc -l < $h-GA1.set), keys $(cut -f1 $h-GA1.set | sort -u | wc -l), masked $(wc -l < $h-GA.mask)"
done
