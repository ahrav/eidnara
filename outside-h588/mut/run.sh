#!/bin/bash
# Plants each wrong build in turn, runs the three tests of the prototype, and restores the tree behind each.
export PATH=/opt/node/line-24/bin:$PATH
cd /data/tsw/checkout || exit 1
for m in m1-no-end-counts m2-counts-by-source-alone m3-sheds-the-whole-line m4-first-end-alone m5-read-ahead-is-read; do
  echo "== $m"
  bun run /data/tsw/tmp/h588.M4aabc/mut/mutate.ts "$m" || { git checkout -- crates/portable-gateway/src/lib.rs crates/portable-gateway/src/serve.rs; continue; }
  cargo test --locked -p daemon --test portable_gateway -- end::a_line_ahead_of_an_end end::an_end_that_ends_nothing end::two_ends_in_a_row 2>&1 | grep -E "^test end::|test result|^error" 
  git checkout -- crates/portable-gateway/src/lib.rs crates/portable-gateway/src/serve.rs
done
echo "== restored"; git status --short
