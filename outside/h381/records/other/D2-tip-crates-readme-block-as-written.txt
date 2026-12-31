    Blocking waiting for file lock on package cache
    Updating git repository `https://github.com/ahrav/eidnara`
    Updating crates.io index
    Blocking waiting for file lock on package cache
     Locking 17 packages to latest Rust 1.98.1 compatible versions
    Blocking waiting for file lock on package cache
   Compiling second-repository-tip v0.1.0 (/data/tsw/tmp/h381.y6CmMp/second-tip)
   Compiling portable-contract v0.1.0 (https://github.com/ahrav/eidnara?rev=33bded449bf2d627550ec4231d17dcbe2670c18e#33bded44)
   Compiling portable-conformance v0.1.0 (https://github.com/ahrav/eidnara?rev=33bded449bf2d627550ec4231d17dcbe2670c18e#33bded44)
    Finished `test` profile [unoptimized + debuginfo] target(s) in 31.10s
     Running tests/d2.rs (/data/tsw/tmp/h381.y6CmMp/second-target/debug/deps/d2-79fbae6d0c80b0f5)

running 1 test
test the_readme_block_as_written ... FAILED

failures:

---- the_readme_block_as_written stdout ----

thread 'the_readme_block_as_written' (397703) panicked at tests/d2.rs:20:5:
assertion `left == right` failed: [
    NotServed {
        case: "a source served from derived state answers stale once one of the binding's own records it copied is corrected",
        capability: Needed {
            source: "derived",
            operation: Find,
        },
    },
    NotServed {
        case: "a source served from derived state answers stale once one of the binding's own records it copied is retired, and never returns that record",
        capability: Needed {
            source: "derived",
            operation: Find,
        },
    },
    NotServed {
        case: "a source served from derived state that the scan bound cuts answers partial coverage, and stale once the binding's own records move on",
        capability: Needed {
            source: "derived",
            operation: Find,
        },
    },
    NotServed {
        case: "a source served from derived state answers stale while it is behind the binding's own records, and a find over it and the memory source cuts once",
        capability: Needed {
            source: "derived",
            operation: Find,
        },
    },
    NotServed {
        case: "a hidden memory is no result and takes no place, and its key reads as an unwritten key at each pair it held and at one ahead",
        capability: Needed {
            source: "cautioned",
            operation: Find,
        },
    },
    NotServed {
        case: "a find of the host's own records behind a restart of the store finds what its own request carries, and nothing of an earlier one",
        capability: Needed {
            source: "host_records",
            operation: Find,
        },
    },
    NotServed {
        case: "a hidden memory takes no place among the host's own records, however many of the words it holds",
        capability: Needed {
            source: "host_records",
            operation: Find,
        },
    },
    NotServed {
        case: "a find of memory and of the host's own records makes one ranked list with one limit, and a stronger memory of another workspace takes no place in it",
        capability: Needed {
            source: "host_records",
            operation: Find,
        },
    },
    NotServed {
        case: "a find of the host's own records ranks the candidates it carries and nothing else, so a record the host withholds shapes no answer, in the binding that saw it and in one bound behind a close",
        capability: Needed {
            source: "host_records",
            operation: Find,
        },
    },
    NotServed {
        case: "a memory under a stated caution is found and read with its word until a correction makes it a fresh record",
        capability: Needed {
            source: "cautioned",
            operation: Find,
        },
    },
    NotServed {
        case: "shared case 2, a delayed search: a source served from derived state that is behind answers the record as it stood ahead of the correction, beside stale, also behind a restart; a Read of the pair held from then answers changed, and the pair it names reads the corrected text",
        capability: Needed {
            source: "derived",
            operation: Find,
        },
    },
    NotServed {
        case: "shared case 3, a fresh run behind a hide of the record: once the store hides the record, the binding that read it and a fresh run behind a restart find nothing of it, each pair that an earlier run held reads as an unwritten key does, and the memory beside it is found as before",
        capability: Needed {
            source: "cautioned",
            operation: Find,
        },
    },
]
  left: 12
 right: 6
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


failures:
    the_readme_block_as_written

test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 11.88s

error: test failed, to rerun pass `--test d2`

real	0m43.009s
user	0m28.283s
sys	0m3.289s
exit 101
