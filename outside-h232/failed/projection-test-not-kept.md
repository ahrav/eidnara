# A test that was tried and not kept (seat h232, 05:25 UTC on 29 December)

For the finding `OUTSIDE-explore-removed-search-files-stay-gone` I wrote two tests into
`crates/daemon/tests/workspace_lifecycle/projection.rs`: a helper that builds a projection in the test's in-process
daemon, ends the daemon keeping its data home, removes named places below it and starts a daemon again on it
(`KernelDaemon::start_with(StartOptions { data: Some(home), .. })`), then waits for a current family; one test with
`search-families` and `search-lifecycle` removed (expected red at the tip), and a control with nothing removed and with
all four places removed (expected green).

Both were red after 60 s, the control too: `search lifecycle did not advance: source hold names a consumer that is not
registered`, and a record left as a Registration intent with 3 of 3 episodes consumed. So in this test harness a plain
restart on a kept home does not reach a current family with the default start options, and the test did not isolate
the fault. I took both tests out again; the finding rests on the six labs of the real build (f1, f8, f9, f10, f11,
f12). A test for it would start from `crates/daemon/tests/search_lifecycle_owner.rs`, whose restart tests start the
daemon with `claim_sources: true` and pin the owner.

## What came of it (06:01 UTC)

A second attempt in `crates/daemon/tests/search_lifecycle_owner.rs`, after that file's own restart test
(`installed_records_register_the_projection_and_a_restart_resumes_it`: the daemon started with `claim_sources: true`,
the record read through `support::flock::open_lifecycle`), isolates the fault: the control
`a_home_without_any_file_of_its_projection_registers_it_again` is green and
`a_home_without_its_search_files_registers_the_projection_again` is red after 60 s, with the same log line as the real
build. It is the second commit of the branch (`2ef6b7d40`). The first attempt above stays out.
