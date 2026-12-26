$ TMPDIR=<t> CASES=failing-case REPORT_OUT=<file> cargo test --test suite_fail
failures:
---- the_readmes_block_with_one_case_that_fails stdout ----
thread 'the_readmes_block_with_one_case_that_fails' (125168) panicked at tests/suite_fail.rs:15:5:
[
    CaseReport {
        name: "a case of my own that the pinned build fails: a stop word beside another term is left out of the query",
        result: Fail {
            step: Some(
                3,
            ),
            reason: "the answer holds 0 results, not 1",
        },
    },
]
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
failures:
    the_readmes_block_with_one_case_that_fails
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.48s
error: test failed, to rerun pass `--test suite_fail`
$ du -sh <t>/*
52M	<t>/contract-125167
$ XDG_DATA_HOME=<t>/contract-… eidnara-host status
{"schema":"eidnara.daemon/v1","command":"status","ok":false,"state":"stopped","reason":"not_running","remediation":"run_daemon_start","effec

$ REPORT_OUT=<file> cargo test --test suite    (the release's cases: a passing run)
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 6.59s
$ ls -A <t>

$ TMPDIR=<a path of 92 bytes> cargo test --test suite
every case fails with: the provider failed: `start` ended with exit status: 1, "unavailable", "data_dir_too_long"
$ du -sh <that path>/*
0	<that path>/contract-128388
51M	<that path>/portable-conformance-128388-118227557-0
