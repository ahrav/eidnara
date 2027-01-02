// The measurement `the_trail_costs` as it stood in crates/portable-gateway/src/serve.rs (tests module) at commit 14d97a2e48
// of eid-outside/eid-1/outside-h588-fields, where `cargo test --release --locked -p portable-gateway --lib -- the_trail_costs --include-ignored --nocapture` runs it.
    /// A measurement of the outside seat h588, which no gate runs: the time and the bytes that the trail adds to one
    /// `answered` line of a Find that held 32 records of two sources, against the same line without it.
    /// `cargo test --release -p portable-gateway --lib the_trail_costs -- --ignored --nocapture`
    #[test]
    #[ignore = "a measurement, run by hand"]
    fn the_trail_costs() {
        let results: Vec<_> = (0..32)
            .map(|at| portable_contract::FindResult {
                source: if at % 2 == 0 { "memory" } else { "team" }.to_owned(),
                key: format!("mem_{at:032x}"),
                revision: 1,
                label: None,
                provenance: None,
            })
            .collect();
        let plain = Answered::of(
            &json!({}),
            Some("f-12345-678".to_owned()),
            "complete".to_owned(),
        )
        .unwrap();
        let (took, waited) = (Duration::from_micros(73_409), Duration::from_micros(5));
        let rounds = 2_000_000_u32;
        let mut sink = Vec::with_capacity(256);
        let mut bytes = [0_usize; 2];
        let mut nanos = [0_u128; 2];
        for round in 0..6 {
            let with = round % 2 == 1;
            let start = Instant::now();
            for _ in 0..rounds {
                sink.clear();
                if with {
                    let answered = Answered {
                        trail: Some(Trail {
                            held: held_by_source(std::hint::black_box(&results)),
                            ended: None,
                        }),
                        ..Answered::of(
                            &json!({}),
                            Some("f-12345-678".to_owned()),
                            "complete".to_owned(),
                        )
                        .unwrap()
                    };
                    let line = Note::answered(&answered, took, waited)
                        .with_trail(&answered, 1_798_846_166_390);
                    note(&mut sink, &line);
                } else {
                    let answered = Answered::of(
                        &json!({}),
                        Some("f-12345-678".to_owned()),
                        "complete".to_owned(),
                    )
                    .unwrap();
                    note(&mut sink, &Note::answered(&answered, took, waited));
                }
                std::hint::black_box(&sink);
            }
            nanos[usize::from(with)] += start.elapsed().as_nanos();
            bytes[usize::from(with)] = sink.len();
        }
        let per = |side: usize| nanos[side] / (3 * u128::from(rounds));
        let mut out = io::stdout();
        let _ = writeln!(
            out,
            "trail-cost plain_ns={} trail_ns={} added_ns={} plain_bytes={} trail_bytes={} added_bytes={}",
            per(0),
            per(1),
            per(1).saturating_sub(per(0)),
            bytes[0],
            bytes[1],
            bytes[1] - bytes[0]
        );
        drop(plain);
    }

