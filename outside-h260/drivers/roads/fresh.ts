// fresh: the daemon starts on an empty root and stops.
import { deliver, mkRoot, start, stop } from "./lib";

const root = mkRoot("fresh");
start(root);
await stop(root);
deliver(root, "fresh", "daemon started on an empty root by the launcher's start, then stopped by the launcher's stop; nothing else");
process.exit(0);
