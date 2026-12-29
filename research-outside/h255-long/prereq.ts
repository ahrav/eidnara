// Whether the pinned Node, OpenCode and Pi stand here (seat h203's file).
const E2E = "/data/tsw/checkout/packages/e2e-tests/src";
const h = await import(`${E2E}/bedrock-peer/harness-runtime.ts`);
console.log("node", JSON.stringify(h.pinnedNodeOnPath()));
console.log("opencode", JSON.stringify(h.pinnedOpencodeOnPath()));
const pi = h.ensurePiInstall();
console.log("pi", pi, h.piClosureEntrypoint(pi));
