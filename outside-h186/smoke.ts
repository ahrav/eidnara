// smoke.ts: which tools each harness publishes, and what a first request holds.
import { spawnSync } from "node:child_process";
import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { PiTestHarness } from "/data/tsw/checkout/packages/e2e-tests/src/pi-harness";
import { RustTestHarness } from "/data/tsw/checkout/packages/e2e-tests/src/rust-harness";
import { HermeticHostStack } from "/data/tsw/checkout/packages/e2e-tests/src/rust-runner/hermetic-host";
import { mkOcEnv, mkPiEnv } from "./lib.ts";

const S = process.env.H186_RUN as string;
const out = join(S, "out");
mkdirSync(out, { recursive: true });
const proj = join(S, "proj");
mkdirSync(proj, { recursive: true });
spawnSync("git", ["init", "-q", proj]);
writeFileSync(join(proj, "a.txt"), "hello\n");
const host = await HermeticHostStack.start({
    dataDir: join(S, "d"),
    fixtureBin: "/data/tsw/checkout/target/debug/examples/direct_host_fixture",
    daemonConfig: { history_summarizer: { module_model: "fixture/deterministic" } },
});
console.log("host up", host.connectionFile);
const cfg = { host: { connection_file: host.connectionFile }, history_summarizer: { model: "anthropic/claude-haiku-4-5" }, memory: { enabled: true, auto_capture: true, git_commit_indexing: { enabled: false } } };
const pi = await PiTestHarness.create({ env: mkPiEnv(join(S, "pi"), proj), eidnaraConfig: cfg });
pi.mock.setDefault({ text: "smoke answer", usage: { input_tokens: 1000, output_tokens: 10 } });
await pi.sendPrompt("Say hello to the smoke test of seat h186, please.");
writeFileSync(join(out, "pi-requests.json"), JSON.stringify(pi.mock.requests().map((r) => r.body), null, 1));
await pi.dispose();
console.log("pi done");
const oc = await RustTestHarness.createWithHost({ env: mkOcEnv(join(S, "oc"), proj), eidnaraConfig: { history_summarizer: { model: "mock-anthropic/mock-sonnet" }, memory: { enabled: true, auto_capture: true } } }, async () => ({
    connectionFile: host.connectionFile,
    hostLog: () => host.hostLog(),
    stop: async () => undefined,
}));
oc.mock.setDefault({ text: "smoke answer", usage: { input_tokens: 1000, output_tokens: 10 } });
const ses = await oc.createSession();
await oc.sendPrompt(ses, "Say hello to the smoke test of seat h186, please.");
await new Promise((r) => setTimeout(r, 3000));
writeFileSync(join(out, "oc-requests.json"), JSON.stringify(oc.mock.requests().map((r) => r.body), null, 1));
await oc.dispose();
console.log("oc done");
writeFileSync(join(out, "host.log"), host.hostLog());
await host.stop();
process.exit(0);
