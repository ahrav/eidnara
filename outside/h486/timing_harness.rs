// Outside seat h486: the timing harness of the validator. It stands in the seat's research files and in no
// commit: it is appended to `crates/daemon/src/outside_h486_constraint_set_tests.rs` for a run and taken out again.
// Run: cargo test -p daemon --lib --locked h486_timing -- --ignored --nocapture --test-threads=1
#[test]
#[ignore]
fn h486_timing() {
    use std::time::Instant;
    let messages = sources_of(ASK, &work(), CONSTRAINT).swap_remove(0).1;
    let built = built_from(&messages, 1);
    let last = messages.last().unwrap().ordinal;
    let options = ValidateOptions {
        sequence_offset: 1,
        force_keep_last_history_segment: true,
        ..ValidateOptions::default()
    };
    let narrative: String = (0..40)
        .map(|step| {
            format!("I checked step {step} of the baseline run against each package's scripts and recorded the order.\n")
        })
        .collect();
    for lines in [0usize, 1, 8] {
        let status: Vec<String> = (0..lines)
            .map(|rule| {
                format!("Constraint (policy.rule-{rule}): No product bug fixes during the baseline measurement, rule {rule}.")
            })
            .collect();
        let p1 = format!("{}\n{narrative}", status.join("\n"));
        let claims: Vec<String> = (status.iter().enumerate())
            .map(|(rule, line)| {
                let cite = cite(&built.chunk, 5, CONSTRAINT);
                claim(&format!("policy.rule-{rule}"), &cite, CONSTRAINT, line)
            })
            .collect();
        let text = output(&[segment_xml(1, last, [&p1, &p1, &p1, ""])], &claims, last + 1);
        let runs = 2000;
        let mut samples = Vec::new();
        for _ in 0..7 {
            let start = Instant::now();
            for _ in 0..runs {
                let validated = validate_history_summarizer_output(&text, &built.chunk, &[], options);
                std::hint::black_box(validated.unwrap());
            }
            samples.push(start.elapsed().as_nanos() as f64 / f64::from(runs) / 1000.0);
        }
        samples.sort_by(|a, b| a.partial_cmp(b).unwrap());
        println!(
            "H486-TIMING constraint_lines={lines} answer_bytes={} microseconds_per_validation min={:.1} median={:.1} max={:.1}",
            text.len(),
            samples[0],
            samples[3],
            samples[6]
        );
    }
}
