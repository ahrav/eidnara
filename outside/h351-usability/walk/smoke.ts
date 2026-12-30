// Seat h351, smoke: one Pi session on the README's install, a greeting, and one `/eidnara-aug`.
// It prints the tools that each model is offered and what the researcher's search returns.
import { mkdirSync, writeFileSync } from "node:fs";
import {
    ensurePiInstall,
    piClosureEntrypoint,
    pinnedNodeOnPath,
} from "/data/tsw/checkout/packages/e2e-tests/src/bedrock-peer/harness-runtime";
import { CREDENTIALS, MODEL_REF } from "/data/tsw/checkout/packages/e2e-tests/src/bedrock-peer/scenario";
import { Store } from "/data/tsw/checkout/packages/e2e-tests/src/installed-update";
import { ToolPeer, toolResults } from "./peer";
import { isolateLogin, piUser, StandingInstall } from "./pi-user";

const OUT = "/home/tsw/research/outside/smoke";
mkdirSync(OUT, { recursive: true });
const node = pinnedNodeOnPath();
if (!node.ok) throw new Error(node.reason);
const pi = piClosureEntrypoint(ensurePiInstall());
console.log("pi:", pi);
const restore = isolateLogin();
const peer = new ToolPeer(CREDENTIALS);
await peer.start();
peer.script = (caller, body) => {
    if (caller !== "context_researcher") return undefined;
    const results = toolResults(body);
    if (results.length === 0)
        return { tool: { name: "eidnara_search", input: { query: "port build listens" } } };
    return { text: `Relevant project memories, as the search returned them:\n${results.join("\n")}` };
};
const install = new StandingInstall();
const user = piUser(install, peer, pi, {
    execute_threshold_percentage: 25,
    protected_tags: 1,
    history_summarizer: { model: MODEL_REF },
    context_researcher: { model: MODEL_REF },
    memory: {
        enabled: true,
        auto_capture: true,
        auto_search: { enabled: false },
        git_commit_indexing: { enabled: false },
    },
});
console.log("dataDir:", user.dataDir, "workdir:", user.workdir);
const store = new Store(user.dataDir);
let s: Awaited<ReturnType<typeof user.open>> | undefined;
try {
    s = await user.open();
    const t0 = Date.now();
    for (;;) {
        await s.prompt("Please note for this project: The build listens on port 4242.");
        await Bun.sleep(2_000);
        let queued = 0;
        try {
            queued = store.queue(s.sessionId).queued;
        } catch {}
        console.log("queued", queued, "after", Date.now() - t0, "ms; told:", s.told.length);
        if (queued > 0 || Date.now() - t0 > 240_000) break;
    }
    await Bun.sleep(15_000);
    console.log("queue:", store.queue(s.sessionId));
    await s.prompt("/eidnara-aug Which port does the build listen on?");
    await Bun.sleep(3_000);
    const names = (body: { toolConfig?: { tools?: { toolSpec?: { name?: string } }[] } }) =>
        (body?.toolConfig?.tools ?? []).map((tool) => tool.toolSpec?.name);
    for (const [at, raw] of peer.raw.entries()) {
        console.log(at, raw.capture.caller, raw.capture.status, JSON.stringify(names(raw.body)));
        writeFileSync(`${OUT}/request-${String(at).padStart(3, "0")}-${raw.capture.caller}.json`, JSON.stringify(raw.body, null, 1));
    }
    console.log("told:", JSON.stringify(s.told, null, 1));
    console.log("session file:", s.sessionFile);
} catch (error) {
    console.error("FAILED", error);
    console.error(s?.stderr().slice(-3000));
} finally {
    await s?.quit().catch(() => undefined);
    console.log(await install.stopDaemon(user.dataDir).catch((error) => `stop: ${error}`));
    await peer.stop();
    restore();
    console.log("left for reading:", user.env.baseDir, user.dataDir);
}
