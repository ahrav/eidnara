// Prints whether this host can live an arm with a daemon, by the tree's own checks.
import { detectHarnessRuntimeSources } from "../src/bedrock-peer/harness-runtime";
import { rustPrereqs } from "../src/rust-scenario-support";

console.log(JSON.stringify({ rust: rustPrereqs, sources: detectHarnessRuntimeSources() }, null, 1));
