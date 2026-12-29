// prereq.ts: the pinned harness prerequisites of the e2e package (no product start)
import { detectHarnessRuntimeSources, ensurePiInstall } from "/data/tsw/checkout/packages/e2e-tests/src/bedrock-peer/harness-runtime";
import { detectPiPrereqs } from "/data/tsw/checkout/packages/e2e-tests/src/pi-runner/spawn";
import { detectRustModePrereqs } from "/data/tsw/checkout/packages/e2e-tests/src/rust-runner/hermetic-host";
const sources = detectHarnessRuntimeSources();
console.log(JSON.stringify({ sources: sources.ok ? "ok" : sources, rust: detectRustModePrereqs(), piPrereqs: detectPiPrereqs() }));
console.log(JSON.stringify({ pi: ensurePiInstall() }));
