// Seat h207: are the pinned Node, OpenCode and Pi here, as the repository's test pieces need them?
import { ensurePiInstall, piClosureEntrypoint, pinnedNodeOnPath, pinnedOpencodeOnPath } from "/data/tsw/checkout/packages/e2e-tests/src/bedrock-peer/harness-runtime";
console.log("node", JSON.stringify(pinnedNodeOnPath()));
console.log("opencode", JSON.stringify(pinnedOpencodeOnPath()));
const root = ensurePiInstall();
console.log("pi", piClosureEntrypoint(root));
