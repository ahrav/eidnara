// update2.ts: the root of update-pre started once by the tip's payload, left running 30 s, stopped, copied as update.
import { deliver, launch, log, mkRoot, start, stop, TIP_PAYLOAD } from "./lib";

const root = mkRoot(process.argv[2] ?? "upd", { source_capture: { enabled: true }, memory: { auto_capture: false } }, TIP_PAYLOAD);
log("tip launcher", launch(root, ["--version"]).stdout.slice(0, 300));
start(root);
await Bun.sleep(30_000);
log("status while running", launch(root, ["status"]).stdout.slice(0, 600));
await stop(root);
deliver(root, "update", "the root of update-pre started once by the tip's payload (6b2eedd55) with its --payload-dir and digest, left running 30 s, stopped with the tip's launcher");
process.exit(0);
