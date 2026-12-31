#!/usr/bin/env bash
# tip-one-test.sh: the one test that failed in the workspace's run at the branch's head, run at the tip's source in
# a worktree of its own with a build tree of its own, under the same temporary directory (seat h466).
S=/data/tsw/tmp/h466.Y7dddt
cd $S/tipwt || exit 1
export TMPDIR=$S/t CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_TARGET_DIR=$S/tip-target
echo "tip: $(git rev-parse --short=10 HEAD)"
cargo nextest run --profile ci -p daemon --all-features --locked --test aws_credential_transaction > $S/out/check-tip-awsct.log 2>&1
echo "rc=$? $(grep -E 'Summary|FAIL \[' $S/out/check-tip-awsct.log | sort | uniq | tr '\n' ' ')"
echo done > $S/tip-one-test.done
