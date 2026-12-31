#!/usr/bin/env bash
# Seat h436 (outside, use, ergonomics; statement O6.1): the comparison that did not go whole.
# Makes each state from a copy of the seat's own base run (gen-base.sh) by one ordinary mistake or
# one broken arm, then runs the two steps as `eval:compare` runs them behind its arms:
#   eval_runner compare-score  --run <run>/records --labels <labels> --out <run>/scores.json
#   eval_runner compare-report --run <run> --scores <run>/scores.json --out <run>/report
# and keeps what each printed, word for word, with its exit status.
# Usage: states.sh <eval_runner> <work dir> <results dir>
set -uo pipefail
RUNNER="$(realpath "$1")"; WORK="$2"; RES="$3"
HERE="$(cd "$(dirname "$0")" && pwd)"
mkdir -p "$WORK" "$RES"
[ -d "$WORK/base" ] || bash "$HERE/gen-base.sh" "$WORK/base" >/dev/null
sha() { printf '%s' "$1" | sha256sum | cut -d' ' -f1; }

edit_line() { # file line jq-filter [jq args...]: rewrites one line of a record through jq -c
    local f="$1" n="$2" filter="$3"; shift 3
    local new; new=$(sed -n "${n}p" "$f" | jq -c "$@" "$filter")
    awk -v n="$n" -v new="$new" 'NR==n{print new;next}{print}' "$f" > "$f.tmp" && mv "$f.tmp" "$f"
}
edit_json() { local f="$1" filter="$2"; shift 2; jq "$@" "$filter" "$f" > "$f.tmp" && mv "$f.tmp" "$f"; }

score() { # dir [run-dir-for-score] ; writes score.out score.err score.status
    local d="$1" run="${2:-$1/records}" out="${3:-$1/scores.json}"
    "$RUNNER" compare-score --run "$run" --labels "$d/labels.json" --out "$out" > "$RES/$STATE/score.out" 2> "$RES/$STATE/score.err"
    echo $? > "$RES/$STATE/score.status"
}
report() { # dir [run-dir-for-report] [scores]
    local d="$1" run="${2:-$1}" scores="${3:-$1/scores.json}"
    "$RUNNER" compare-report --run "$run" --scores "$scores" --out "$d/report" > "$RES/$STATE/report.out" 2> "$RES/$STATE/report.err"
    echo $? > "$RES/$STATE/report.status"
    [ -f "$d/report/report.md" ] && cp "$d/report/report.md" "$RES/$STATE/report.md"
}
both() { score "$1"; if [ "$(cat "$RES/$STATE/score.status")" = 0 ]; then report "$1"; else echo "not run: the scoring step refused" > "$RES/$STATE/report.err"; echo - > "$RES/$STATE/report.status"; : > "$RES/$STATE/report.out"; fi; }

begin() { STATE="$1"; D="$WORK/$STATE"; rm -rf "$D" "$RES/$STATE"; mkdir -p "$RES/$STATE"; cp -r "$WORK/base" "$D"; echo "$2" > "$RES/$STATE/what.txt"; REC="$D/records"; }
finish() { # keeps the arms whose record stands in the state, for the check of what the report names
    for f in "$REC"/*.jsonl; do head -1 "$f" 2>/dev/null | jq -r 'select(.schema=="eval-compare-record/v1")|[.harness,.workflow,.age,.means]|@tsv' 2>/dev/null; done | sort > "$RES/$STATE/records-that-stand.tsv"
    rm -rf "$D"
}

# ---- the control -------------------------------------------------------------------------------
begin 01-whole "control: the seat's base run, 24 of 24 arms"; both "$D"; finish

# ---- arms that left nothing ----------------------------------------------------------------------
begin 02-one-arm-absent "one arm left no record: a-fresh-keyed.jsonl removed"
rm "$REC/a-fresh-keyed.jsonl"; both "$D"; finish
begin 03-one-means-absent-for-a-harness "harness c left no record of eidnara at either age"
rm "$REC"/c-*-eidnara.jsonl; both "$D"; finish

# ---- a record that its writer did not finish -----------------------------------------------------
begin 04-cut-inside-a-row "b-aged-eidnara.jsonl cut 200 bytes before its end, as a killed writer leaves it"
f="$REC/b-aged-eidnara.jsonl"; head -c $(( $(wc -c < "$f") - 200 )) "$f" > "$f.tmp" && mv "$f.tmp" "$f"; both "$D"; finish
begin 05-cut-at-a-row "b-aged-eidnara.jsonl lacks its last row (head says 3 tasks, 2 rows follow)"
f="$REC/b-aged-eidnara.jsonl"; sed -i '$d' "$f"; both "$D"; finish
begin 06-empty-record "b-aged-eidnara.jsonl is an empty file"
: > "$REC/b-aged-eidnara.jsonl"; both "$D"; finish
begin 07-head-alone "b-aged-eidnara.jsonl holds its head alone (tasks: 3)"
f="$REC/b-aged-eidnara.jsonl"; sed -i '2,$d' "$f"; both "$D"; finish
begin 08-blank-line-at-the-end "b-aged-eidnara.jsonl has one empty line behind its last row"
echo >> "$REC/b-aged-eidnara.jsonl"; both "$D"; finish
begin 09-crlf "b-aged-eidnara.jsonl has CRLF line ends, as an editor on another system leaves them"
sed -i 's/$/\r/' "$REC/b-aged-eidnara.jsonl"; both "$D"; finish

# ---- one arm lived other inputs than its cell ----------------------------------------------------
begin 10-model-differs-last "c-fresh-none.jsonl (last of its cell by name) states another model digest"
edit_line "$REC/c-fresh-none.jsonl" 1 '.fixed.model.digest=$d' --arg d "$(sha 'another model')"; both "$D"; finish
begin 11-model-differs-first "c-fresh-eidnara.jsonl (first of its cell by name) states another model digest"
edit_line "$REC/c-fresh-eidnara.jsonl" 1 '.fixed.model.digest=$d' --arg d "$(sha 'another model')"; both "$D"; finish
begin 12-budget-differs "b-fresh-keyed.jsonl states max_model_calls 9 where its cell states 8"
edit_line "$REC/b-fresh-keyed.jsonl" 1 '.fixed.budget.task_budgets.max_model_calls=9'; both "$D"; finish
begin 13-time-differs "a-aged-keyed.jsonl states another time digest"
edit_line "$REC/a-aged-keyed.jsonl" 1 '.fixed.time.digest=$d' --arg d "$(sha 'another time')"; both "$D"; finish
begin 14-prompt-differs "a-aged-keyed.jsonl was asked h436-owner in other words (another prompt digest)"
edit_line "$REC/a-aged-keyed.jsonl" 3 '.prompt_digest=$d' --arg d "$(sha 'other words')"; both "$D"; finish
begin 15-arm-lived-two-tasks "a-aged-keyed.jsonl holds two tasks of three (head says 2)"
f="$REC/a-aged-keyed.jsonl"; sed -i '$d' "$f"; edit_line "$f" 1 '.tasks=2'; both "$D"; finish
begin 16-arm-lived-no-task "a-aged-keyed.jsonl holds its head with tasks: 0"
f="$REC/a-aged-keyed.jsonl"; sed -i '2,$d' "$f"; edit_line "$f" 1 '.tasks=0'; both "$D"; finish

# ---- a record that the manifest does not expect --------------------------------------------------
begin 17-means-not-asked "the manifest asks cell c, fresh for none, keyed, eidnara; c-fresh-eidnara_off.jsonl stands"
edit_json "$REC/manifest.json" '(.asked[]|select(.harness=="h436-own-c" and .age=="fresh")|.means)=["none","keyed","eidnara"]'; both "$D"; finish
begin 18-second-record "a backup stands beside a record: a-fresh-none.orig.jsonl is a copy of a-fresh-none.jsonl"
cp "$REC/a-fresh-none.jsonl" "$REC/a-fresh-none.orig.jsonl"; both "$D"; finish
begin 19-harness-renamed-in-manifest "the manifest names harness h436-own-c as h436-own-sea; the records say h436-own-c"
edit_json "$REC/manifest.json" '(.harnesses[]|select(.name=="h436-own-c")|.name)="h436-own-sea" | (.asked[]|select(.harness=="h436-own-c")|.harness)="h436-own-sea"'; both "$D"; finish
begin 20-stray-jsonl "a file of notes named notes.jsonl stands in records/"
printf '%s\n' '{"note":"h436: which arms to run again"}' > "$REC/notes.jsonl"; both "$D"; finish
begin 21-record-with-a-new-member "c-aged-none.jsonl has a member note in its head"
edit_line "$REC/c-aged-none.jsonl" 1 '. + {note:"h436"}'; both "$D"; finish

# ---- the labels ------------------------------------------------------------------------------------
begin 22-labels-of-another-workflow "the labels name the workflow h436-other-workflow"
edit_json "$D/labels.json" '.workflow="h436-other-workflow"'; both "$D"; finish
begin 23-labels-lack-a-task "the labels lack h436-unsettled"
edit_json "$D/labels.json" 'del(.tasks["h436-unsettled"])'; both "$D"; finish
begin 24-labels-have-a-task-more "the labels hold a fourth task that no record lived"
edit_json "$D/labels.json" '.tasks["h436-fourth"]=.tasks["h436-unsettled"]'; both "$D"; finish
begin 25-required-is-the-abstain-word "the label of h436-port requires the word unknown, the workflow's abstain word"
edit_json "$D/labels.json" '.tasks["h436-port"].required="unknown"'; both "$D"; finish
begin 26-labels-absent "the labels file is absent"
rm "$D/labels.json"; both "$D"; finish

# ---- the steps given again, by hand -----------------------------------------------------------------
begin 27-scores-stand "the scoring step run a second time: scores.json stands"
score "$D"; cp "$RES/$STATE/score.out" "$RES/$STATE/first-score.out"; both "$D"; finish
begin 28-score-run-is-the-runs-directory "compare-score given the run's directory, as compare-report takes it"
score "$D" "$D"; echo - > "$RES/$STATE/report.status"; : > "$RES/$STATE/report.out"; echo "not run" > "$RES/$STATE/report.err"; finish
begin 29-report-run-is-records "compare-report given records/, as compare-score takes it"
score "$D"; report "$D" "$D/records"; finish
begin 30-scores-into-records "compare-score told to write its scores into records/ (scores.json there)"
score "$D" "$D/records" "$D/records/scores.json"; report "$D" "$D" "$D/records/scores.json"; finish
begin 31-report-stands "the report step run a second time: report/report.md stands"
score "$D"; report "$D"; cp "$RES/$STATE/report.out" "$RES/$STATE/first-report.out"; report "$D"; finish
begin 32-scores-older-than-a-removed-record "scored whole, then a-fresh-keyed.jsonl removed, then reported with the scores that stand"
score "$D"; rm "$REC/a-fresh-keyed.jsonl"; report "$D"; finish
begin 33-scores-older-than-an-added-record "scored with a-fresh-keyed.jsonl away, the record put back, then reported with the scores that stand"
mv "$REC/a-fresh-keyed.jsonl" "$D/kept"; score "$D"; mv "$D/kept" "$REC/a-fresh-keyed.jsonl"; report "$D"; finish

# ---- the manifest ------------------------------------------------------------------------------------
begin 34-cell-asked-with-no-means "the manifest asks cell c, aged with an empty list of means; its records are removed"
edit_json "$REC/manifest.json" '(.asked[]|select(.harness=="h436-own-c" and .age=="aged")|.means)=[]'; rm "$REC"/c-aged-*.jsonl; both "$D"; finish
begin 35-host-revision-alone "the manifest states a host revision and no contract version"
edit_json "$REC/manifest.json" '. + {host_revision:"h436-own"}'; both "$D"; finish
begin 36-manifest-absent "records/manifest.json is absent"
rm "$REC/manifest.json"; both "$D"; finish
begin 37-manifest-with-a-new-member "the manifest has a member note at its top"
edit_json "$REC/manifest.json" '. + {note:"h436"}'; both "$D"; finish

# ---- an arm that every deadline stopped ---------------------------------------------------------------
begin 38-arm-stopped-at-every-deadline "a-fresh-eidnara.jsonl: each task censored at the hard deadline, no answer"
for n in 2 3 4; do edit_line "$REC/a-fresh-eidnara.jsonl" "$n" '.answer=null|.censored="hard_deadline_ms"|.elapsed_ms=300000|.stages.final_action={unseen:"the deadline stopped the task"}'; done
both "$D"; finish

echo "states.sh: $(ls "$RES" | wc -l) states in $RES"

# ---- further states (added 12:15 UTC) -------------------------------------------------------------------
begin 39-means-not-asked-and-absent "the manifest asks cell c, fresh for none, keyed, eidnara; no record of eidnara_off stands there"
edit_json "$REC/manifest.json" '(.asked[]|select(.harness=="h436-own-c" and .age=="fresh")|.means)=["none","keyed","eidnara"]'; rm "$REC/c-fresh-eidnara_off.jsonl"; both "$D"; finish
begin 40-staged-file-left "a stopped scoring step left scores.json.staged"
: > "$D/scores.json.staged"; both "$D"; finish
begin 41-scores-named-jsonl "compare-score told to write scores.jsonl"
score "$D" "$D/records" "$D/scores.jsonl"; echo - > "$RES/$STATE/report.status"; : > "$RES/$STATE/report.out"; echo "not run" > "$RES/$STATE/report.err"; finish
begin 42-flag-misspelt "compare-score --runs in the place of --run"
"$RUNNER" compare-score --runs "$D/records" --labels "$D/labels.json" --out "$D/scores.json" > "$RES/$STATE/score.out" 2> "$RES/$STATE/score.err"; echo $? > "$RES/$STATE/score.status"
echo - > "$RES/$STATE/report.status"; : > "$RES/$STATE/report.out"; echo "not run" > "$RES/$STATE/report.err"; finish
begin 43-labels-given-as-thresholds "the labels file given a second time as --thresholds (no thresholds file of the seat's exists)"
"$RUNNER" compare-score --run "$D/records" --labels "$D/labels.json" --thresholds "$D/labels.json" --out "$D/scores.json" > "$RES/$STATE/score.out" 2> "$RES/$STATE/score.err"; echo $? > "$RES/$STATE/score.status"
echo - > "$RES/$STATE/report.status"; : > "$RES/$STATE/report.out"; echo "not run" > "$RES/$STATE/report.err"; finish
begin 44-record-of-a-harness-that-the-manifest-lacks "a record of a fourth harness h436-own-d stands among the records, as two runs' records in one directory"
sed 's/h436-own-a/h436-own-d/' "$REC/a-fresh-none.jsonl" > "$REC/d-fresh-none.jsonl"; both "$D"; finish

# ---- the way out of state 10 and of state 11 by hand: which record does the operator take away? ---------
begin 45-way-out-of-10-right-guess "state 10, then c-fresh-none.jsonl (the record that differs) taken away"
edit_line "$REC/c-fresh-none.jsonl" 1 '.fixed.model.digest=$d' --arg d "$(sha 'another model')"; rm "$REC/c-fresh-none.jsonl"; both "$D"; finish
begin 46-way-out-of-10-wrong-guess "state 10, then c-fresh-eidnara.jsonl (a record that agrees with two others) taken away"
edit_line "$REC/c-fresh-none.jsonl" 1 '.fixed.model.digest=$d' --arg d "$(sha 'another model')"; rm "$REC/c-fresh-eidnara.jsonl"; both "$D"; finish
begin 47-way-out-of-11-wrong-guess "state 11, then c-fresh-none.jsonl (a record that agrees with two others) taken away"
edit_line "$REC/c-fresh-eidnara.jsonl" 1 '.fixed.model.digest=$d' --arg d "$(sha 'another model')"; rm "$REC/c-fresh-none.jsonl"; both "$D"; finish

# ---- two workflows in one run ------------------------------------------------------------------------------
begin 48-second-workflow-disagrees "a second workflow h436-second-workflow with two records of harness a, fresh, of which one states another model; the first workflow is scored"
edit_json "$REC/manifest.json" '.workflows += [{id:"h436-second-workflow",outcome:{rule:"whole_word",abstain:"unknown"}}] | .asked += [{harness:"h436-own-a",workflow:"h436-second-workflow",age:"fresh",means:["none","keyed"]}]'
sed 's/h436-own-workflow/h436-second-workflow/' "$REC/a-fresh-none.jsonl" > "$REC/w2-a-fresh-none.jsonl"
sed 's/h436-own-workflow/h436-second-workflow/' "$REC/a-fresh-keyed.jsonl" > "$REC/w2-a-fresh-keyed.jsonl"
edit_line "$REC/w2-a-fresh-keyed.jsonl" 1 '.fixed.model.digest=$d' --arg d "$(sha 'another model')"; both "$D"; finish
begin 49-second-workflow-whole "a second workflow h436-second-workflow with two whole records of harness a, fresh; the first workflow is scored and reported"
edit_json "$REC/manifest.json" '.workflows += [{id:"h436-second-workflow",outcome:{rule:"whole_word",abstain:"unknown"}}] | .asked += [{harness:"h436-own-a",workflow:"h436-second-workflow",age:"fresh",means:["none","keyed"]}]'
sed 's/h436-own-workflow/h436-second-workflow/' "$REC/a-fresh-none.jsonl" > "$REC/w2-a-fresh-none.jsonl"
sed 's/h436-own-workflow/h436-second-workflow/' "$REC/a-fresh-keyed.jsonl" > "$REC/w2-a-fresh-keyed.jsonl"; both "$D"; finish

echo "states.sh: $(ls "$RES" | wc -l) states in $RES"

# ---- added 12:42 UTC: every arm but those of the harness alone left nothing ---------------------------------
begin 50-records-of-one-means-alone "every record but those of the means none is removed, as a run in which each arm with a tool broke"
find "$REC" -name '*.jsonl' ! -name '*-none.jsonl' -delete; both "$D"; finish
echo "states.sh: $(ls "$RES" | wc -l) states in $RES"

# ---- added 13:20 UTC: the other refusals of one record that docs/evaluator.md lists, and of the report's other inputs ----
begin 51-upkeep-of-another-kind "a-fresh-none.jsonl: the second task's upkeep is a log's, where the harness alone has none"
edit_line "$REC/a-fresh-none.jsonl" 3 '.upkeep={log:{bytes:1}}'; both "$D"; finish
begin 52-processor-time-falls "a-fresh-eidnara.jsonl: the second task's processor_ms is 5, below the 10 of the first"
edit_line "$REC/a-fresh-eidnara.jsonl" 3 '.upkeep.index.processor_ms=5'; both "$D"; finish
begin 53-product-calls-miscounted "a-fresh-eidnara.jsonl: the first task states product_calls 1 and holds no call of the product"
edit_line "$REC/a-fresh-eidnara.jsonl" 2 '.upkeep.index.product_calls=1'; both "$D"; finish
begin 54-censored-at-another-time "a-fresh-keyed.jsonl: the first task is censored at the hard deadline with elapsed_ms 5, where the deadline is 300000"
edit_line "$REC/a-fresh-keyed.jsonl" 2 '.censored="hard_deadline_ms"|.elapsed_ms=5'; both "$D"; finish
begin 55-task-named-twice "a-fresh-keyed.jsonl: the second row names the task of the first"
edit_line "$REC/a-fresh-keyed.jsonl" 3 '.task="h436-port"'; both "$D"; finish
begin 56-manifest-asks-an-arm-twice "the manifest's asked holds the cell a, fresh twice"
edit_json "$REC/manifest.json" '.asked += [.asked[0]]'; both "$D"; finish
begin 57-manifest-lists-the-workflow-twice "the manifest's workflows holds h436-own-workflow twice"
edit_json "$REC/manifest.json" '.workflows += [.workflows[0]]'; both "$D"; finish
FIXTURE="$HERE/../crates/eval-core/testdata/compare/run-invented-report"
begin 58-two-isolation-records-of-one-case "isolation/ holds the repository's invented record of case 1 on the build twice, under two names"
mkdir "$D/isolation"; cp "$FIXTURE/isolation/case-1-build.json" "$D/isolation/case-1-build.json"; cp "$FIXTURE/isolation/case-1-build.json" "$D/isolation/case-1-build-again.json"; both "$D"; finish
begin 59-isolation-record-cut-short "isolation/ holds the repository's invented record of case 1 cut 20 bytes before its end"
mkdir "$D/isolation"; f="$FIXTURE/isolation/case-1-build.json"; head -c $(( $(wc -c < "$f") - 20 )) "$f" > "$D/isolation/case-1-build.json"; both "$D"; finish
begin 60-fault-registry-that-is-none "fault-cases.tsv holds one line of the operator's notes"
echo "h436: a note, no registry" > "$D/fault-cases.tsv"; both "$D"; finish
echo "states.sh: $(ls "$RES" | wc -l) states in $RES"
