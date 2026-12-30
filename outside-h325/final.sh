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
scripted_id="the scripted provider of the suite's own commit"
pinned_id="$(jq -r .build.sha256 rel/release/contract-release.json), the build.sha256 of release/contract-release.json: the pinned build of release 1"
source_id="$(sha256sum target/debug/eidnara-host | cut -d ' ' -f 1), the SHA-256 of the program file, as its --version prints it: a debug build of the release's source"
place() { # place <label> <set> <build's launcher> <start args>
  HOME=$S/home PATH=/opt/node/line-24/bin:/usr/bin:/bin:/usr/local/bin H325_BUILD=$3 H325_HOST=$S/host \
  H325_ANSWER_LOG=$S/runs/answers-$1.jsonl H325_DISCARD_LOG=$S/runs/discards-$1.jsonl H325_ROAD="the host's program in the gateway's place, behind launch.sh" \
  H325_LAUNCHER=$S/host/launch.sh H325_START_ARGS=$4 ./run.sh "$1" launcher "$2"
}
iface="the suite alone, no host between"; prog="the host's program behind ThroughProgram"; form="the host's program behind the seat's form"
for set in v1 v2; do
  scripted=scripted; [ $set = v2 ] && scripted=scripted-write
  export H325_BUILD_ID=$scripted_id
  H325_ROAD=$iface ./run.sh iface-scripted-$set $scripted $set
  H325_ROAD=$prog ./run.sh prog-scripted-$set $scripted $set $filter
  H325_ROAD=$form H325_FORM=host ./run.sh form-scripted-$set $scripted $set $filter
  export H325_BUILD_ID=$pinned_id
  H325_ROAD=$iface ./run.sh iface-pinned-$set build $set
  H325_ROAD=$prog ./run.sh prog-pinned-$set build $set $filter
  H325_ROAD=$form H325_FORM=host ./run.sh form-pinned-$set build $set $filter
  place place-pinned-$set $set "$S/contract/build/payload/bin/eidnara-host" "$pinned_args"
  export H325_BUILD_ID=$source_id
  export EIDNARA_HOST_TEST_PHASE_CAP_MS=30000 EIDNARA_HOST_TEST_ALLOW_SELF_EXEC=1
  H325_ROAD=$iface H325_LAUNCHER=$S/target/debug/eidnara-host H325_START_ARGS=$source_args ./run.sh iface-source-$set launcher $set
  H325_ROAD=$prog H325_LAUNCHER=$S/target/debug/eidnara-host H325_START_ARGS=$source_args ./run.sh prog-source-$set launcher $set $filter
  H325_ROAD=$form H325_FORM=host H325_LAUNCHER=$S/target/debug/eidnara-host H325_START_ARGS=$source_args ./run.sh form-source-$set launcher $set $filter
  place place-source-$set $set "$S/target/debug/eidnara-host" "$source_args"
  unset EIDNARA_HOST_TEST_PHASE_CAP_MS EIDNARA_HOST_TEST_ALLOW_SELF_EXEC
done
H325_BUILD_ID=$scripted_id H325_ROAD="$prog, under all ten variations" H325_VARIED=all ./run.sh varied-scripted-v1 scripted v1 $filter
H325_BUILD_ID=$pinned_id H325_ROAD="$prog, under all ten variations" H325_VARIED=all ./run.sh varied-pinned-v1 build v1 $filter
H325_BUILD_ID=$pinned_id H325_ROAD="$iface; the provider is BuildProvider::new over the pinned build's own launcher" H325_LAUNCHER=$S/contract/build/payload/bin/eidnara-host H325_START_ARGS=$pinned_args ./run.sh direct-pinned-v1 launcher v1
echo done > "$S/runs/final.done"
