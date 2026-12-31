#!/usr/bin/env bash
# mutants.sh: two wrong builds of the prototype, each made by one edit of commit.rs and taken back, and what the
# prototype's test says of each (seat h466). The records stay with the research files.
cd /data/tsw/checkout || exit 1
S=/data/tsw/tmp/h466.Y7dddt
export TMPDIR=$S/t
F=crates/daemon/src/kernel_routes/commit.rs
run() {
  cargo nextest run --profile ci -p daemon --all-features --locked --test workspace_lifecycle a_statement_staged > "$S/out/mutant-$1.log" 2>&1
  echo "mutant $1: rc=$? $(grep -E 'Summary|panicked at' "$S/out/mutant-$1.log" | head -2 | tr '\n' ' ')"
  grep -A3 "assertion" "$S/out/mutant-$1.log" | head -6
  git checkout -- $F
}
git diff --quiet -- $F || { echo "commit.rs is not clean"; exit 1; }
# 1: a staged commit is taken in an open project too.
sed -i 's/if scope.archived != staged.is_some() \&\& !parsed.operations.iter().any(ordered) {/if scope.archived \&\& staged.is_none() \&\& !parsed.operations.iter().any(ordered) {/' $F
sed -i 's/super::archive::refuse_unless_archived(envelope, plan.project.digest(), error)?;/let _ = error;/' $F
git diff --stat -- $F | tail -1
run open-takes-staged
# 2: a staged commit makes the workspace's scope and not a person's.
sed -i 's/if plan.operations.iter().any(is_own) {/if false \&\& plan.operations.iter().any(is_own) {/' $F
git diff --stat -- $F | tail -1
run no-scope-of-her-own
git diff --quiet -- $F && echo "commit.rs is as committed"
echo done > $S/mutants.done
