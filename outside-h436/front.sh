#!/usr/bin/env bash
# Seat h436: the refusals of `eval:compare` ahead of its arms, each reached by one ordinary mistake in the
# arguments or in a file that the command opens. Usage: front.sh <a root that driver-run.ts filled> <work> <results tsv>
set -uo pipefail
BASE="$(realpath "$1")"; WORK="$2"; TSV="$3"
HERE="$(cd "$(dirname "$0")" && pwd)"
export PATH=/opt/node/line-24/bin:$PATH
export EIDNARA_E2E_EVAL_RUNNER_BIN="$HERE/../target/release/examples/eval_runner"
rm -rf "$WORK"; mkdir -p "$WORK"; : > "$TSV"
n=0
state() { # name what -- then the function mutate (uses $D) and ARGS array
    n=$((n+1)); NAME=$(printf 'F%02d-%s' "$n" "$1"); WHAT="$2"; D="$WORK/$NAME"; mkdir -p "$D"
    cp "$BASE"/*.json "$D/"; mkdir -p "$D/bin"; cp "$BASE"/bin/* "$D/bin/"
    # the harness files name the programs of the base by their whole path, which stand
    H="$D/h436-own-a.json,$D/h436-own-b.json,$D/h436-own-c.json"
    ARGS=(--harnesses "$H" --workflow "$D/workflow.json" --inputs "$D/inputs.json" --labels "$D/labels.json" --means none,keyed --fixture-bin "$D/bin/no-daemon" --out "$D/out")
}
run() {
    local out; out=$( cd "$HERE/../packages/e2e-tests" && bun ../../outside-h436/front.ts "${ARGS[@]}" 2>&1 ); local status=$?
    printf '%s\t%s\t%s\t%s\n' "$NAME" "$WHAT" "$status" "$(printf '%s' "$out" | tr '\n\t' '  ' | sed "s|$WORK|<W>|g")" >> "$TSV"
    rm -rf "$D"
}
ej() { local f="$1" filter="$2"; shift 2; jq "$@" "$filter" "$f" > "$f.tmp" && mv "$f.tmp" "$f"; }

state control "nothing wrong: the checks ahead of the arms pass"; run
state no-arguments "the command with no argument"; ARGS=(); run
state flag-misspelt "--harness in the place of --harnesses"; ARGS=("${ARGS[@]/--harnesses/--harness}"); run
state means-misspelt "--means none,keyd"; ARGS=("${ARGS[@]/none,keyed/none,keyd}"); run
state means-twice "--means none,none"; ARGS=("${ARGS[@]/none,keyed/none,none}"); run
state kind-word "--kind record"; ARGS+=(--kind record); run
state out-in-use "--out holds a file of an earlier run"; mkdir -p "$D/out/records"; echo x > "$D/out/records/manifest.json"; run
state out-holds-a-stray-file "--out holds one file of the operator's, notes.txt"; mkdir -p "$D/out"; echo x > "$D/out/notes.txt"; run
state harness-file-absent "the third harness file is absent"; rm "$D/h436-own-c.json"; run
state harness-member-misspelt "the third harness file spells driver as drivr"; ej "$D/h436-own-c.json" '.drivr=.driver|del(.driver)'; run
state harness-driver-word "the third harness file states the driver cli"; ej "$D/h436-own-c.json" '.driver="cli"'; run
state harness-name-twice "the third harness file states the name of the second"; ej "$D/h436-own-c.json" '.name="h436-own-b"'; run
state harness-means-none-of-those-asked "the third harness file holds the memory eidnara alone, and the run asks for none,keyed"; ej "$D/h436-own-c.json" '.memory=["eidnara"]'; run
state harness-not-json "the third harness file lacks its last brace"; sed -i '$d' "$D/h436-own-c.json"; run
state workflow-member-more "the workflow file holds a member note"; ej "$D/workflow.json" '.note="h436"'; run
state workflow-task-unknown "a session of the aged project names the task h436-prot, which the tasks lack"; ej "$D/workflow.json" '(.projects.aged.sessions[-1][1].task)="h436-prot"'; run
state workflow-aged-lacks-a-task "the aged project's last session leaves out the task h436-region that the fresh one asks"; ej "$D/workflow.json" 'del(.projects.aged.sessions[-1][3])'; run
state workflow-task-asked-twice "the fresh project asks h436-port twice"; ej "$D/workflow.json" '.projects.fresh.sessions[-1] += [{task:"h436-port"}]'; run
state workflow-abstain-empty "the workflow's abstain word is empty"; ej "$D/workflow.json" '.outcome.abstain=""'; run
state inputs-lack-a-harness "the inputs state no tools of the third harness"; ej "$D/inputs.json" 'del(.permissions.tools["h436-own-c"])'; run
state inputs-harness-name-misspelt "the inputs state the tools of h436-own-sea in the place of h436-own-c"; ej "$D/inputs.json" '.permissions.tools["h436-own-sea"]=.permissions.tools["h436-own-c"]|del(.permissions.tools["h436-own-c"])'; run
state inputs-member-misspelt "the inputs spell task_deadline_ms as task_deadline"; ej "$D/inputs.json" '.time.task_deadline=.time.task_deadline_ms|del(.time.task_deadline_ms)'; run
state inputs-number-as-text "the inputs state the task deadline as the text 120000"; ej "$D/inputs.json" '.time.task_deadline_ms="120000"'; run
state inputs-member-more "the inputs hold a member evidence, which the README's sentence on five fixed inputs suggests"; ej "$D/inputs.json" '.evidence={digest:"x"}'; run
state labels-absent "the labels file is absent"; rm "$D/labels.json"; run
state labels-of-another-workflow "the labels name another workflow (the command does not open them)"; ej "$D/labels.json" '.workflow="h436-own-workflw"'; run
state labels-not-json "the labels file is an empty file (the command does not open it)"; : > "$D/labels.json"; run
state host-revision-alone "--host-revision given without --contract-version"; ARGS+=(--host-revision h436); run
state fixture-default-absent "no --fixture-bin, and the default release fixture is not built"; ARGS=("${ARGS[@]/--fixture-bin/--out}"); ARGS=(--harnesses "$H" --workflow "$D/workflow.json" --inputs "$D/inputs.json" --labels "$D/labels.json" --means none,keyed --out "$D/out"); run
state plan-with-faulty-labels "--plan with labels of another workflow"; ej "$D/labels.json" '.workflow="h436-own-workflw"'; ARGS+=(--plan); run
state plan-with-inputs-lacking-a-harness "--plan with inputs that state no tools of the third harness"; ej "$D/inputs.json" 'del(.permissions.tools["h436-own-c"])'; ARGS+=(--plan); run
state plan-with-aged-lacking-a-task "--plan with an aged project that leaves out a task"; ej "$D/workflow.json" 'del(.projects.aged.sessions[-1][3])'; ARGS+=(--plan); run
echo "front.sh: $n states in $TSV"
