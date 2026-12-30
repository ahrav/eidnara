#!/bin/bash
# One whole run of the daemon's library tests on the tip's own memory_render.rs, and the file put back.
cd /data/tsw/checkout || exit 1
git checkout HEAD~1 -- crates/daemon/src/memory_render.rs
timeout 900 cargo test -p daemon --lib --locked
echo "exit=$?"
git checkout HEAD -- crates/daemon/src/memory_render.rs
echo restored
