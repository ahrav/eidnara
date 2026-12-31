#!/bin/bash
# The measurements of seat h399 behind the prototype's `alike`, one behind another, and the cost on the release profile.
S=/data/tsw/tmp/h399.KoT2bN
"$S/run-one.sh" paraphrase2 the_listing_on_the_repository_s_paraphrase_set
"$S/run-one.sh" proto3 a_resumed_task_beside_a_clean_run_of_itself
"$S/run-one.sh" generated3 generated_histories_of_a_resumed_task_beside_a_clean_run
H399_FILL=1000 H399_TURNS=20 "$S/run-release.sh" release-cost1000 the_listing_s_cost_in_a_project_of_many_records
H399_FILL=1000 H399_TURNS=20 "$S/run-release.sh" release-cost1000-again the_listing_s_cost_in_a_project_of_many_records
H399_FILL=10000 H399_TURNS=20 "$S/run-release.sh" release-cost10000 the_listing_s_cost_in_a_project_of_many_records
echo chain-done > "$S/chain2.done"
