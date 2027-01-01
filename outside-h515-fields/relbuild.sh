#!/usr/bin/env bash
# seat h515: the release builds of the prototype and of the tip, one behind the other in the checkout's one build tree,
# with the prototype's unit tests between them; the checkout ends on the seat's branch again.
export PATH=/opt/node/line-24/bin:$PATH
S=/data/tsw/tmp/h515.PBlvGe
cd /data/tsw/checkout || exit 1
step() { echo "== $* [$(date -u +%H:%M:%S)]" >> "$S/relbuild.log"; }
step "release build of the prototype at $(git rev-parse --short=10 HEAD)"
cargo build --locked --release -p daemon --bin eidnara-host >> "$S/relbuild.log" 2>&1 || { step "FAILED proto"; exit 1; }
mkdir -p "$S/relp/build/payload/bin" && cp target/release/eidnara-host "$S/relp/build/payload/bin/eidnara-host"
step "unit tests of the prototype (debug profile)"
cargo test --locked -p daemon --lib kernel_routes::names > "$S/test-names.log" 2>&1; echo "exit=$?" >> "$S/test-names.log"
cargo test --locked -p portable-gateway --lib rename > "$S/test-rename.log" 2>&1; echo "exit=$?" >> "$S/test-rename.log"
step "release build of the tip 4f7f3d729b"
git checkout -q --detach 4f7f3d729b >> "$S/relbuild.log" 2>&1 || { step "FAILED checkout"; exit 1; }
cargo build --locked --release -p daemon --bin eidnara-host >> "$S/relbuild.log" 2>&1; rc=$?
mkdir -p "$S/rel/build/payload/bin" && [ $rc = 0 ] && cp target/release/eidnara-host "$S/rel/build/payload/bin/eidnara-host"
git switch -q eid-outside/eid-1/outside-h515-fields >> "$S/relbuild.log" 2>&1
step "done rc=$rc; checkout at $(git rev-parse --short=10 HEAD) on $(git branch --show-current)"
echo done > "$S/relbuild.done"
