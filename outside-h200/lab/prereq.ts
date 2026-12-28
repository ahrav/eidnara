// prereq.ts: the pinned harness prerequisites of the e2e package (a fetch of the pinned Pi from the registry; no product start)
import { detectHarnessRuntimeSources, ensurePiInstall } from "/data/tsw/tmp/h200.zrbA2t/src/packages/e2e-tests/src/bedrock-peer/harness-runtime";
import { detectPiPrereqs } from "/data/tsw/tmp/h200.zrbA2t/src/packages/e2e-tests/src/pi-runner/spawn";
console.log(JSON.stringify({ sources: detectHarnessRuntimeSources(), pi: ensurePiInstall(), piPrereqs: detectPiPrereqs() }));
