// patch-evprobe.ts: adds the mode `--collect DAYS` to the seat's probe: the copy's Kernel runs its own expiry sweep
// and its collector at a time DAYS days ahead, as the daemon's maintenance pass does, before the rows are listed.
import { readFileSync, writeFileSync } from "node:fs";
const path = "/home/tsw/research/outside/evprobe/src/main.rs";
let text = readFileSync(path, "utf8");
text = text.replace(
    `    let home = PathBuf::from(std::env::args().nth(1).expect("the copy of a data home"));`,
    `    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let mut ahead_days: Option<i64> = None;
    if args.first().is_some_and(|first| first == "--collect") {
        ahead_days = Some(args[1].parse().expect("days ahead"));
        args.drain(..2);
    }
    let home = PathBuf::from(args.first().expect("the copy of a data home"));`,
);
text = text.replace(
    `    for row in rows {
        let handle = ArtifactHandle {`,
    `    if let Some(days) = ahead_days {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("a clock")
            .as_millis() as i64;
        let then = now + days * 24 * 60 * 60 * 1000;
        let expiry = store.expire_harness_captures(then);
        let collected = store.run_staging_maintenance(then);
        println!(
            "{}",
            json!({"ahead_days": days, "expiry": format!("{expiry:?}"), "maintenance": format!("{collected:?}")})
        );
    }
    // The rows are read again behind a sweep, which ends rows.
    let rows = if ahead_days.is_some() { evidence_rows(&database) } else { rows };
    for row in rows {
        let handle = ArtifactHandle {`,
);
writeFileSync(path, text);
