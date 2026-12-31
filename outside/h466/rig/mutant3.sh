#!/usr/bin/env bash
# mutant3.sh: a third wrong build: the staged commit asks its route alone and not its own transaction (seat h466).
cd /data/tsw/checkout || exit 1
S=/data/tsw/tmp/h466.Y7dddt
export TMPDIR=$S/t
F=crates/daemon/src/kernel_routes/commit.rs
git diff --quiet -- $F || { echo "commit.rs is not clean"; exit 1; }
sed -i 's/super::archive::refuse_unless_archived(envelope, plan.project.digest(), error)?;/let _ = error;/' $F
git diff --stat -- $F | tail -1
cargo nextest run --profile ci -p daemon --all-features --locked --test workspace_lifecycle a_staged_write_admitted > "$S/out/mutant-route-alone.log" 2>&1
echo "mutant route-alone: rc=$? $(grep -E 'Summary|panicked at' "$S/out/mutant-route-alone.log" | head -2 | tr '\n' ' ')"
grep -A3 "assertion" "$S/out/mutant-route-alone.log" | head -6
git checkout -- $F
git diff --quiet -- $F && echo "commit.rs is as committed"
