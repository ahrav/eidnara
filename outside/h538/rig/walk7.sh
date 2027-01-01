#!/usr/bin/env bash
# Walk 7: the README's sentences on the seeding mode's `author` and `own` at a `correct` and a `retire`.
set -uo pipefail
S=/data/tsw/tmp/h538.mOo43H
R="$S/rec"
host="$S/inst/node_modules/@eidnara/host-linux-x64-gnu/payload/bin/eidnara-host"
send() { # tag statement
  "$S/e" "$host" gateway --seed "$2" > "$R/j-seed-$1.out" 2> "$R/j-seed-$1.err"
  echo "$1: exit $? | $(cat "$R/j-seed-$1.out") | $(head -c 400 "$R/j-seed-$1.err" | tr '\n' ' ')"
}
base() { jq -cn --arg d "$S/proj" '{workspace:"ws-1",directory:$d,existing_project:true}'; }
mem() { jq -cn --arg s "$1" --arg r "$2" --arg k "$3" --arg l "$4" '{category:"PREFERENCE",summary:$s,rationale:$r,source_kind:$k,lineage:$l}'; }
id() { jq -r '.object_id' "$R/$1"; }
# a workspace record of capture's lineage, with no author
send w3-put "$(jq -cn --argjson b "$(base)" --argjson m "$(mem 'The project pins its toolchain.' 'vexamel w3' assistant memory_capture)" '$b + {write:{put:{name:"h538-w3",memory:$m}}}')"
w3=$(id j-seed-w3-put.out)
send w3-correct-by-tomas "$(jq -cn --argjson b "$(base)" --arg k "$w3" --argjson m "$(mem 'The project pins its toolchain, as Tomas likes.' 'vexamel w3' assistant memory_capture)" '$b + {author:"tomas",write:{correct:{predecessor:{object_id:$k,revision:1},memory:$m}}}')"
send w3-retire-by-tomas "$(jq -cn --argjson b "$(base)" --arg k "$w3" '$b + {author:"tomas",write:{retire:{memory:{object_id:$k,revision:1}}}}')"
send w3-correct-by-none "$(jq -cn --argjson b "$(base)" --arg k "$w3" --argjson m "$(mem 'The project pins its toolchain to 1.98.' 'vexamel w3' assistant memory_capture)" '$b + {write:{correct:{predecessor:{object_id:$k,revision:1},memory:$m}}}')"
# a workspace record of the memory tool's lineage, which an author may change
w1=$(id d-seed-w1.out)
send w1-correct-by-tomas "$(jq -cn --argjson b "$(base)" --arg k "$w1" --argjson m "$(mem 'The project uses two-space indentation, as Tomas likes.' 'vexamel w1' assistant eidnara_memory)" '$b + {author:"tomas",write:{correct:{predecessor:{object_id:$k,revision:1},memory:$m}}}')"
# an own record: a correct with both members, with the author alone, and a retire with the author alone
o4=$(id d-seed-o4.out)
send o4-correct-author-alone "$(jq -cn --argjson b "$(base)" --arg k "$o4" --argjson m "$(mem 'User stated: Do not address me by my first name, ever.' 'vexamel o4' user memory_capture)" '$b + {author:"mirel",write:{correct:{predecessor:{object_id:$k,revision:1},memory:$m}}}')"
send o4-correct-both "$(jq -cn --argjson b "$(base)" --arg k "$o4" --argjson m "$(mem 'User stated: Do not address me by my first name, ever.' 'vexamel o4' user memory_capture)" '$b + {author:"mirel",own:true,write:{correct:{predecessor:{object_id:$k,revision:1},memory:$m}}}')"
send o4-retire-by-tomas "$(jq -cn --argjson b "$(base)" --arg k "$(id j-seed-o4-correct-both.out)" '$b + {author:"tomas",write:{retire:{memory:{object_id:$k,revision:2}}}}')"
send o4-retire-author-alone "$(jq -cn --argjson b "$(base)" --arg k "$(id j-seed-o4-correct-both.out)" '$b + {author:"mirel",write:{retire:{memory:{object_id:$k,revision:2}}}}')"
