    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.03s
     Running tests/d2red.rs (/data/tsw/tmp/h381.y6CmMp/second-target/debug/deps/d2red-7c8767497e86b15f)

running 1 test
test the_readme_block_over_a_launcher_with_one_fault ... FAILED

failures:

---- the_readme_block_over_a_launcher_with_one_fault stdout ----

thread 'the_readme_block_over_a_launcher_with_one_fault' (359037) panicked at tests/d2red.rs:29:5:
[
    CaseReport {
        name: "a find or a read that names a project, a user, a harness or any other member the request does not define is refused before its handle is weighed, and so is a find that carries candidates",
        result: Pass,
    },
    CaseReport {
        name: "a find and a read sent behind the answer that found the store down answer unavailable too, and a new bind behind a close cannot reach the store",
        result: Pass,
    },
    CaseReport {
        name: "bind answers a version both sides serve, and the binding serves the capabilities it lists",
        result: Pass,
    },
    CaseReport {
        name: "a second bind on a gateway is refused and leaves the first binding serving",
        result: Pass,
    },
    CaseReport {
        name: "a host that offers only versions the provider does not serve gets no binding",
        result: Pass,
    },
    CaseReport {
        name: "a memory corrected twice reads changed at its first pair, naming the current pair and not the one between",
        result: Pass,
    },
    CaseReport {
        name: "a source, an operation or a handle outside the binding answers denied, and the rest of the binding still serves",
        result: Pass,
    },
    CaseReport {
        name: "an expired rejected approach that would rank first is left out ahead of the cut, beside one that has not expired",
        result: Pass,
    },
    CaseReport {
        name: "the limit cuts the results, and a second run over the same memories gives the same answer",
        result: Pass,
    },
    CaseReport {
        name: "a query of letters and spaces finds every memory whose summary or rationale holds its words, in any letter case, or none of them, and finds nothing by a word of which a memory holds the parts alone, in its two texts or as two words of one, by a word cut short or by a lineage",
        result: Pass,
    },
    CaseReport {
        name: "a query that no memory matches answers no results with complete coverage",
        result: Pass,
    },
    CaseReport {
        name: "the empty query and a query of marks that no text holds answer no results with complete coverage",
        result: Pass,
    },
    CaseReport {
        name: "a find cut at a limit holds the first results of the same find at a longer limit, where a memory that holds every term stands among memories that hold one",
        result: Pass,
    },
    CaseReport {
        name: "without the scan bound the same memories answer complete coverage with every one among the results",
        result: Pass,
    },
    CaseReport {
        name: "the scan bound counts only the records the binding may see",
        result: Pass,
    },
    CaseReport {
        name: "a scan bound below the matching memories answers partial coverage with the scan_bound gap, and the bounded scan reads the binding's rows latest write first, a correction counting as a write",
        result: Pass,
    },
    CaseReport {
        name: "a source served from derived state answers stale once one of the binding's own records it copied is corrected",
        result: NotServed {
            capability: Needed {
                source: "derived",
                operation: Find,
            },
        },
    },
    CaseReport {
        name: "a source served from derived state answers stale once one of the binding's own records it copied is retired, and never returns that record",
        result: NotServed {
            capability: Needed {
                source: "derived",
                operation: Find,
            },
        },
    },
    CaseReport {
        name: "a source served from derived state that the scan bound cuts answers partial coverage, and stale once the binding's own records move on",
        result: NotServed {
            capability: Needed {
                source: "derived",
                operation: Find,
            },
        },
    },
    CaseReport {
        name: "a source served from derived state answers stale while it is behind the binding's own records, and a find over it and the memory source cuts once",
        result: NotServed {
            capability: Needed {
                source: "derived",
                operation: Find,
            },
        },
    },
    CaseReport {
        name: "a memory that holds a query term ranks ahead of the older and the newer ones that lack it",
        result: Pass,
    },
    CaseReport {
        name: "a hidden memory is no result and takes no place, and its key reads as an unwritten key at each pair it held and at one ahead",
        result: NotServed {
            capability: Needed {
                source: "cautioned",
                operation: Find,
            },
        },
    },
    CaseReport {
        name: "workspaces mapped to the project at one directory share its memory, a second project and a workspace at an unresolved directory with no mapping keep their own, and a mapped directory that does not resolve is refused",
        result: Pass,
    },
    CaseReport {
        name: "a memory under a stated caution is found and read with its word until a correction makes it a fresh record",
        result: NotServed {
            capability: Needed {
                source: "cautioned",
                operation: Find,
            },
        },
    },
    CaseReport {
        name: "a memory with no stated caution is found and read with the label inferred",
        result: Pass,
    },
    CaseReport {
        name: "a limit or a deadline outside its range is refused, never clamped, and the binding still serves",
        result: Pass,
    },
    CaseReport {
        name: "two workspaces at one directory with no mapping each find and read their own memory alone",
        result: Pass,
    },
    CaseReport {
        name: "two workspaces with no directory each find and read their own memory alone",
        result: Pass,
    },
    CaseReport {
        name: "a workspace mapped to the project at a directory and one at that directory with no mapping each find and read their own memory alone",
        result: Pass,
    },
    CaseReport {
        name: "a corrected memory reads changed at its earlier pair, naming the current one, and content at the pair it names",
        result: Pass,
    },
    CaseReport {
        name: "an unwritten key and a retired memory read missing, and find no longer returns the retired memory",
        result: Pass,
    },
    CaseReport {
        name: "a memory whose lineage passes the contract's bound is no result of find and reads missing, and one at the bound is served, both records a real build holds",
        result: Pass,
    },
    CaseReport {
        name: "a key and revision stored before the binding closed still read after it is bound again",
        result: Pass,
    },
    CaseReport {
        name: "a gateway closed and bound again to another workspace serves that workspace's memory alone",
        result: Pass,
    },
    CaseReport {
        name: "find returns a seeded memory with complete coverage, and read of its pair returns its text and provenance",
        result: Fail {
            step: Some(
                4,
            ),
            reason: "the content is not the memory's text",
        },
    },
    CaseReport {
        name: "a store that is down answers unavailable to find and read, and a new bind cannot reach it",
        result: Pass,
    },
    CaseReport {
        name: "a memory the memory tool writes and a memory a user marks are found and read with their writer as the source kind",
        result: Pass,
    },
]
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


failures:
    the_readme_block_over_a_launcher_with_one_fault

test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 7.38s

error: test failed, to rerun pass `--test d2red`

real	0m7.425s
user	0m1.976s
sys	0m1.542s
exit 101
