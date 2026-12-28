// prereq.ts: the pinned harness prerequisites of the e2e package (a fetch of the pinned Pi from the registry; no product start)
import { detectHarnessRuntimeSources, ensurePiInstall } from "/data/tsw/tmp/h187.vKv03H/tip/packages/e2e-tests/src/bedrock-peer/harness-runtime";
import { detectPiPrereqs } from "/data/tsw/tmp/h187.vKv03H/tip/packages/e2e-tests/src/pi-runner/spawn";
console.log(JSON.stringify({ sources: detectHarnessRuntimeSources(), pi: ensurePiInstall(), piPrereqs: detectPiPrereqs() }));
