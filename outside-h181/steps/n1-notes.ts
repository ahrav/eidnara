import { spawnSync } from "node:child_process";
import { mkdirSync } from "node:fs";
import { join } from "node:path";
import { PiTestHarness } from "/data/tsw/checkout/packages/e2e-tests/src/pi-harness";
import { RustTestHarness } from "/data/tsw/checkout/packages/e2e-tests/src/rust-harness";
import { buildDirectHostFixture } from "/data/tsw/checkout/packages/e2e-tests/src/rust-runner/hermetic-host";
import { runScriptedPiToolCall } from "/data/tsw/checkout/packages/e2e-tests/src/scripted-pi-tool-call";
import { runScriptedToolCall } from "/data/tsw/checkout/packages/e2e-tests/src/scripted-tool-call";
import { mkOcEnv, mkPiEnv } from "/home/tsw/research/outside/lab/lib.ts";

/** Notes by the agent's tool `eidnara_note` in a Pi and an OpenCode session, beside one memory as a control. */
export default async function (ctx: any) {
    const d = join(ctx.S, "r5", "d");
    mkdirSync(d, { recursive: true });
    ctx.host5 = await ctx.product.startHost(d, await buildDirectHostFixture());
    const pn = join(ctx.S, "pn");
    mkdirSync(pn, { recursive: true });
    spawnSync("git", ["init", "-q", pn]);
    const config = { host: { connection_file: ctx.host5.connectionFile }, memory: { enabled: true, auto_capture: false, auto_search: { enabled: false }, git_commit_indexing: { enabled: false } } };
    const pi = await PiTestHarness.create({ env: mkPiEnv(join(ctx.S, "pit-n"), pn), eidnaraConfig: config });
    ctx.piNote = pi;
    const out: Record<string, unknown> = {};
    out.piNote1 = await runScriptedPiToolCall(pi, "eidnara_note", { action: "write", content: "Note of the agent: revisit the plover retry loop after the kestrel release." });
    out.piNote2 = await runScriptedPiToolCall(pi, "eidnara_note", { action: "write", content: "Note of the agent: the user wants the wigeon dashboard polish batched." });
    out.piMemory = await runScriptedPiToolCall(pi, "eidnara_memory", { action: "create", content: "The agent noted that the plover client pins its schema to plover_v2.", category: "CONFIG_VALUES" });
    out.piNoteRead = (await runScriptedPiToolCall(pi, "eidnara_note", { action: "read" })).slice(0, 700);
    const ocEnv = mkOcEnv(join(ctx.S, "oc-n"), join(ctx.S, "oc-n", "data"), pn);
    mkdirSync(join(ocEnv.dataDir, "eidnara"), { recursive: true });
    const oc = await RustTestHarness.createWithHost({ env: ocEnv, eidnaraConfig: { memory: { auto_capture: false, auto_search: { enabled: false } } } }, async () => ({ connectionFile: ctx.host5.connectionFile, hostLog: () => ctx.host5.hostLog(), stop: async () => undefined }));
    ctx.ocNote = oc;
    const session = await oc.createSession();
    out.ocNote = (await runScriptedToolCall(oc, session, { tool: "eidnara_note", input: { action: "write", content: "Note of the agent: the garganey importer is flaky, look at it when touching CI." }, prompt: "Write this note." })).resultText;
    return out;
}
