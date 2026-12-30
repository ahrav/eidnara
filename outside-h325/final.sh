#!/bin/bash
# The final table: every road for every provider and both sets, at one revision of the host.
S=${H325_ROOT:?the scratch root, as in run.sh}
cd "$S" || exit 1
export H325_HOST_REVISION="eid-outside/eid-1/outside-h325-usability@$(git -C /data/tsw/checkout rev-parse HEAD)"
export XDG_CONFIG_HOME=$S/config
filter="bun run $S/host/src/filter.ts"
digest=$(head -c -1 contract/build/payload-manifest.json | sha256sum | cut -d ' ' -f 1)
pinned_args=$(printf '%s\n%s\n%s\n%s' --payload-dir "$S/contract/build" --payload-manifest-digest "$digest")
source_args=$(printf '%s\n%s' --payload-dir "$S/devpayload")
place() { # place <label> <set> <build's launcher> <start args>
  HOME=$S/home PATH=/opt/node/line-24/bin:/usr/bin:/bin:/usr/local/bin H325_BUILD=$3 H325_HOST=$S/host \
  H325_ANSWER_LOG=$S/runs/answers-$1.jsonl H325_DISCARD_LOG=$S/runs/discards-$1.jsonl \
  H325_LAUNCHER=$S/host/launch.sh H325_START_ARGS=$4 ./run.sh "$1" launcher "$2"
}
for set in v1 v2; do
  scripted=scripted; [ $set = v2 ] && scripted=scripted-write
  ./run.sh iface-scripted-$set $scripted $set
  ./run.sh prog-scripted-$set $scripted $set $filter
  H325_FORM=host ./run.sh form-scripted-$set $scripted $set $filter
  ./run.sh iface-pinned-$set build $set
  ./run.sh prog-pinned-$set build $set $filter
  H325_FORM=host ./run.sh form-pinned-$set build $set $filter
  place place-pinned-$set $set "$S/contract/build/payload/bin/eidnara-host" "$pinned_args"
  export EIDNARA_HOST_TEST_PHASE_CAP_MS=30000 EIDNARA_HOST_TEST_ALLOW_SELF_EXEC=1
  H325_LAUNCHER=$S/target/debug/eidnara-host H325_START_ARGS=$source_args ./run.sh iface-source-$set launcher $set
  H325_LAUNCHER=$S/target/debug/eidnara-host H325_START_ARGS=$source_args ./run.sh prog-source-$set launcher $set $filter
  H325_FORM=host H325_LAUNCHER=$S/target/debug/eidnara-host H325_START_ARGS=$source_args ./run.sh form-source-$set launcher $set $filter
  place place-source-$set $set "$S/target/debug/eidnara-host" "$source_args"
  unset EIDNARA_HOST_TEST_PHASE_CAP_MS EIDNARA_HOST_TEST_ALLOW_SELF_EXEC
done
H325_VARIED=all ./run.sh varied-scripted-v1 scripted v1 $filter
H325_VARIED=all ./run.sh varied-pinned-v1 build v1 $filter
H325_LAUNCHER=$S/contract/build/payload/bin/eidnara-host H325_START_ARGS=$pinned_args ./run.sh direct-pinned-v1 launcher v1
echo done > "$S/runs/final.done"
