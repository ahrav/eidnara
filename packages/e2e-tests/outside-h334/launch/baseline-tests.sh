#!/bin/bash
# The nine tests that fail under the prototype, run on the tip's own memory_render.rs, and the file put back.
cd /data/tsw/checkout || exit 1
git checkout HEAD~1 -- crates/daemon/src/memory_render.rs
timeout 900 cargo test -p daemon --lib --locked -- \
  canonical_memory::tests::a_line_opens_with_its_handle_and_then_says_whom_it_is_for \
  canonical_memory::tests::a_block_with_a_marked_line_opens_and_closes_as_any_other \
  memory_capture::switch::tests::a_look_holds_the_store_as_a_store_job \
  memory_render::tests::the_memory_block_matches_the_replace_chain_renderer \
  kernel_routes::chain::tests::under_the_row_total_alone_a_ring_of_links_written_by_hand_ends_the_walk \
  tests::block_order_tests::a_row_marked_episode_is_admitted_after_the_other_lasting_rows \
  tests::blocking_unit_tests::host_tests::write_cancel_tests
echo "exit=$?"
git checkout HEAD -- crates/daemon/src/memory_render.rs
git status --short
echo restored
