#!/bin/bash
# Three wrong memos, each run against the prototype's test: one that keeps no list, one that looks at no tip,
# one that looks at no project. Each is applied to the committed tree and taken back.
cd /data/tsw/checkout || exit 1
F=crates/daemon/src/kernel_routes/read.rs
T='test(a_read_at_an_unmoved_tip_replays_the_list_and_a_commit_ends_the_replay)'
run() {
  name=$1
  cargo nextest run --profile ci -p daemon --all-features --locked -E "$T" > /home/tsw/research/outside/mutant-$name.log 2>&1
  echo "mutant $name: nextest exit $? $(grep -c 'FAIL' /home/tsw/research/outside/mutant-$name.log) FAIL lines; $(grep -m1 -o 'assertion .*failed.*\|left: .*' /home/tsw/research/outside/mutant-$name.log | head -1)"
  grep -m3 -A 6 'panicked at' /home/tsw/research/outside/mutant-$name.log | head -12
  git checkout -q $F
}
# 1: keeps no list
sed -i 's|            lists.push_back(Arc::new(ServingOrder {|            let _unkept = Arc::new(ServingOrder {|; s|                rows: rows.clone(),\n            }));||' $F
perl -0pi -e 's/(let _unkept = Arc::new\(ServingOrder \{\n\s+key,\n\s+known_as_of,\n\s+tip,\n\s+rows: rows\.clone\(\),\n\s+\})\)\);/$1);/' $F
run keeps-no-list
# 2: looks at no tip
perl -0pi -e 's/\.find\(\|kept\| kept\.key == \*key\)/.find(|kept| ServingOrderKey { as_of: key.as_of, ..kept.key.clone() } == *key)/' $F
run no-tip
# 3: looks at no project
perl -0pi -e 's/\.find\(\|kept\| kept\.key == \*key\)/.find(|kept| ServingOrderKey { project: key.project.clone(), as_of: key.as_of, ..kept.key.clone() } == *key)/' $F
run no-project
git status --short
