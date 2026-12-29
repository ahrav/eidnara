// Seat h243: prints whether the pieces the rig needs stand on this host.
import { ensurePiInstall, piClosureEntrypoint, pinnedNodeOnPath, pinnedOpencodeOnPath } from "../../packages/e2e-tests/src/bedrock-peer/harness-runtime";
import { detectPiPrereqs } from "../../packages/e2e-tests/src/pi-runner/spawn";
import { missingPayloadFiles } from "../../packages/e2e-tests/src/rust-runner/payload-host";
import { rustPrereqs } from "../../packages/e2e-tests/src/rust-scenario-support";

const payload = process.argv[2] ?? "packages/host-linux-x64-gnu";
console.log("missing payload files:", missingPayloadFiles(payload));
console.log("rust prereqs:", rustPrereqs);
console.log("pi prereqs:", detectPiPrereqs());
console.log("opencode:", pinnedOpencodeOnPath());
console.log("node:", pinnedNodeOnPath());
const t0 = Date.now();
const root = ensurePiInstall();
console.log("pi install:", root, piClosureEntrypoint(root), Date.now() - t0, "ms");
