#!/bin/bash
# The measurements of seat h399 behind the prototype's `ahead`, one behind another.
S=/data/tsw/tmp/h399.KoT2bN
"$S/run-one.sh" paraphrase1 the_listing_on_the_repository_s_paraphrase_set
"$S/run-one.sh" proto2 a_resumed_task_beside_a_clean_run_of_itself
"$S/run-one.sh" generated2 generated_histories_of_a_resumed_task_beside_a_clean_run
echo chain-done > "$S/chain.done"
