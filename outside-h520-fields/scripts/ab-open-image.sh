#!/bin/bash
# The tests that failed on the branch, run again with the prototype's one condition turned so that the image stays
# open (everything else of the prototype as it is), then the source put back.
SCR=$(cat ~/research/outside/scratch-path.txt)
cd /data/tsw/checkout || exit 1
echo "## head $(git rev-parse --short HEAD), image left open, $(date -u +%H:%M:%S)"
sed -i 's|) \&\& std::env::var_os("EIDNARA_KEEP_IMAGE_OPEN").is_none()|) \&\& std::env::var_os("EIDNARA_KEEP_IMAGE_OPEN").is_some()|' crates/daemon/src/bin/eidnara-host.rs
git diff --stat | tail -1
cargo nextest run --locked -p daemon --all-features --no-fail-fast -E 'binary(=portable_gateway_descriptor_shortage) | binary(=portable_gateway_thread_shortage) | binary(=portable_gateway_full_volume_log) | binary(=portable_gateway_power_cut) | binary(=portable_gateway_start_read_fault) | binary(=portable_release_root) | test(a_started_gateway_holds_no_huge_page) | test(a_hosts_huge_page_option_stands_in_any_case_of_its_name)' 2>&1 | grep -E "^\s+(FAIL|TIMEOUT)|Summary|error:" | sort | uniq -c | cut -c1-220
git checkout -- crates/daemon/src/bin/eidnara-host.rs
echo "## source put back: $(git status --short | wc -l) changed files, $(date -u +%H:%M:%S)"
