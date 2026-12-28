    /// Seat h197's timing of the offer, kept out of the tree: `cargo test --release -p daemon --lib h197_time -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn h197_time_the_offer() {
        let dir = tempfile::tempdir().unwrap();
        let project = ProjectBinding::new(dir.path());
        let kernel = kernel::KernelStore::open(dir.path().join("kernel")).unwrap();
        for index in 0..1000 {
            let statement = if index % 2 == 0 {
                format!("テストは必ず桜サーバー{index}番で実行して、結果を記録係{index}へ報告してください。")
            } else {
                format!("Host number {index} signs the nightly build with the key of ring {index}.")
            };
            let (source, output) =
                stated_job(&format!("job-{index}"), std::slice::from_ref(&statement));
            publish_now(
                &kernel,
                &project,
                &source,
                &output,
                &serde_json::to_string(&output).unwrap(),
                SettlementOutcome::Settled,
                &mut Vec::new(),
            )
            .unwrap();
        }
        let long = |sentence: &dyn Fn(usize) -> String| {
            let mut text = String::new();
            let mut index = 0;
            while text.len() < 16 * 1024 - 200 {
                text.push_str(&sentence(index));
                index += 1;
            }
            text
        };
        let ja = |index: usize| format!("訂正：テストは必ず梅サーバー{index}番で実行して、結果を記録係{index}へ報告してください。");
        let en = |index: usize| format!("Correction: host number {index} signs the nightly build with the key of ring {index}. ");
        let batches = [
            ("ja one sentence", ja(7)),
            ("en one sentence", en(7)),
            ("ja 16 KiB", long(&ja)),
            ("en 16 KiB", long(&en)),
        ];
        let caps = (
            kernel_routes::read::MAX_READ_ROWS,
            kernel_routes::read::MAX_READ_ROW_BYTES,
        );
        for (name, text) in batches {
            let batch = [CaptureMessage {
                id: "source_1".into(),
                role: CaptureRole::User,
                text: text.clone(),
                own_id: true,
            }];
            let mut times = Vec::new();
            let mut offered = 0;
            for _ in 0..31 {
                let start = std::time::Instant::now();
                let page = select_existing_memories(&kernel, &project, &batch, &[None], caps).unwrap();
                times.push(start.elapsed());
                offered = page.len();
            }
            times.sort();
            println!(
                "H197 {name}: {} bytes, offered {offered}, median {:?}, min {:?}, max {:?}",
                text.len(),
                times[15],
                times[0],
                times[30]
            );
        }
    }

