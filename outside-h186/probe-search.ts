// probe-search.ts: which words find a record that the person's rule and the model's results never held.
//   TMPDIR=<out>/t bun probe-search.ts --a pi|oc --out <out>
// Harness A takes the six steps (extractor `observed`); then a session of the same harness and the gateway's Find
// are each asked one query a word of the product's own: a prefix it writes ahead of a text, a member of the
// provenance it keeps beside one, a digit pair that an id can hold.
import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { PiTestHarness } from "/data/tsw/checkout/packages/e2e-tests/src/pi-harness";
import { RustTestHarness } from "/data/tsw/checkout/packages/e2e-tests/src/rust-harness";
import { HermeticHostStack } from "/data/tsw/checkout/packages/e2e-tests/src/rust-runner/hermetic-host";
import { captureStatus, kernelRows, mkOcEnv, mkPiEnv, sleep } from "./lib.ts";
import { type Action, planA, Script, toolkit } from "./model.ts";
import { GO_ON, makeRepo, MARKS, RULE, TASK } from "./repo.ts";
import { ToolServer } from "./tool-harness.ts";

const arg = (name: string): string => process.argv[process.argv.indexOf(`--${name}`) + 1] as string;
const A = arg("a") as "pi" | "oc";
const out = arg("out");
mkdirSync(out, { recursive: true });
const proj = join(out, "proj");
makeRepo(proj);
const MODEL = A === "pi" ? "anthropic/claude-haiku-4-5" : "mock-anthropic/mock-sonnet";
const host = await HermeticHostStack.start({
    dataDir: join(out, "d"),
    fixtureBin: "/data/tsw/checkout/target/debug/examples/direct_host_fixture",
    daemonConfig: { history_summarizer: { module_model: MODEL } },
});
const hostRef = { connectionFile: host.connectionFile, hostLog: () => host.hostLog(), stop: async () => undefined };
const memory = { enabled: true, auto_capture: true };

async function open(phase: "A" | "B") {
    if (A === "pi") {
        const pi = await PiTestHarness.create({
            env: mkPiEnv(join(out, `pi${phase}`), proj),
            eidnaraConfig: { host: { connection_file: host.connectionFile }, history_summarizer: { model: MODEL }, memory },
        });
        const script = new Script(pi.mock, "observed");
        script.phase = phase;
        return { script, prompt: async (text: string) => (await pi.sendPrompt(text)).sessionId ?? "", end: () => pi.dispose(), harness: "pi" };
    }
    const oc = await RustTestHarness.createWithHost(
        { env: mkOcEnv(join(out, `oc${phase}`), proj), eidnaraConfig: { history_summarizer: { model: MODEL }, memory } },
        async () => hostRef,
    );
    const script = new Script(oc.mock, "observed");
    script.phase = phase;
    const session = await oc.createSession();
    return { script, prompt: async (text: string) => (await oc.sendPrompt(session, text), session), end: () => oc.dispose(), harness: "opencode" };
}

const a = await open("A");
const plans = planA(A, proj, "observed");
let session = "";
for (const [at, text] of [TASK, RULE, GO_ON].entries()) {
    a.script.queue = plans[at] as Action[];
    session = await a.prompt(text);
}
for (let waited = 0; waited < 240; waited++) {
    const status: any = await captureStatus(host, { project_root: proj, harness: a.harness, session }).catch(() => undefined);
    if (status?.pending === 0 && Number(status?.completed) >= 3) break;
    await sleep(500);
}
await a.end();
const rows = await kernelRows(host, { project_root: proj, harness: "pi", session: "h186-lookup" });
writeFileSync(join(out, "rows.json"), JSON.stringify(rows, null, 1));

const QUERIES = (process.env.H186_QUERIES ?? "reported,assistant,stated,user,anchored,memory_capture,speaker,lasting,citation,msg,ses,00,11,a1,zzqq").split(",");
const b = await open("B");
const t = toolkit(A, proj);
b.script.queue = [...QUERIES.map((query) => ({ tool: t.memSearch(query), step: query })), { text: "Done." }];
await b.prompt("Search the memory for each of these words, one search a word.");
const last = b.script.served.filter((served) => served.kind === "main").at(-1)?.body as { messages: Array<{ content?: unknown }> };
const results: string[] = [];
for (const message of last.messages)
    if (Array.isArray(message.content))
        for (const block of message.content as Array<{ type?: string; content?: unknown }>)
            if (block.type === "tool_result")
                results.push(typeof block.content === "string" ? block.content : (block.content as Array<{ text?: string }>).map((part) => part.text ?? "").join(""));
await b.end();
const server = new ToolServer(join(out, "d"), {
    request_id: "launch", versions: [1], workspace: "ws-h186", principal: "me", host_session: "probe",
    sources: ["memory"], operations: ["find", "read"], directory: proj, existing_project: true,
});
await server.start();
const table: Array<Record<string, unknown>> = [];
for (const [at, query] of QUERIES.entries()) {
    const text = results[at] ?? "";
    const found = await server.call("memory_find", { query, sources: ["memory"], limit: 32 });
    table.push({
        query,
        plugin: /Found (\d+) result/.exec(text)?.[1] ?? (text.includes("No results found") ? "0" : "?"),
        pluginHolds: Object.entries(MARKS).filter(([, mark]) => text.includes(mark)).map(([name]) => name).join("+"),
        find: (found?.structuredContent?.results ?? []).length,
    });
}
await server.close();
writeFileSync(join(out, "probe.json"), JSON.stringify({ a: A, rows: rows.length, table, results }, null, 1));
await host.stop();
console.log(JSON.stringify(table));
process.exit(0);
