#!/bin/bash
# The measurements of seat h399 once more at the branch's commit c005454fd0, one behind another.
S=/data/tsw/tmp/h399.KoT2bN
"$S/run-one.sh" final-paraphrase the_listing_on_the_repository_s_paraphrase_set
"$S/run-one.sh" final-kinds a_resumed_task_beside_a_clean_run_of_itself
"$S/run-one.sh" final-generated generated_histories_of_a_resumed_task_beside_a_clean_run
H399_FILL=1000 H399_TURNS=20 "$S/run-one.sh" final-cost1000 the_listing_s_cost_in_a_project_of_many_records
H399_FILL=1000 H399_TURNS=20 "$S/run-one.sh" final-cost1000-again the_listing_s_cost_in_a_project_of_many_records
cd /data/tsw/checkout/packages/e2e-tests && PATH=/opt/node/line-24/bin:$PATH TMPDIR="$S/w" TYPED_WALK_CELLS=listing bun scripts/typed-walk.ts > "$S/typed-walk-listing-final.log" 2>&1
echo "exit=$?" >> "$S/typed-walk-listing-final.log"
cp "$S/typed-walk-listing-final.log" "$HOME/research/outside/h399/"
echo chain-done > "$S/chain3.done"
