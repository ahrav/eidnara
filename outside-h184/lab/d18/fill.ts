// fill.ts (run from the e2e package of the tree of 18 December, 08e4308ea): that tree's fixture daemon on <S>/d18/d,
// OpenCode over the e2e package's scripted Anthropic mock, notes through the memory tool in two projects, marks by
// the user's command, the fixture's graceful shutdown and a copy of the stopped root to <S>/d18base/d.
// Pi is left out: that tree's lock pins Pi 0.80.2 on Node 24.18.0, which this host does not carry.
import { spawnSync } from "node:child_process";
import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { RustTestHarness } from "@REPO@/packages/e2e-tests/src/rust-harness";
import { HermeticHostStack } from "@REPO@/packages/e2e-tests/src/rust-runner/hermetic-host";
import { runScriptedToolCall } from "@REPO@/packages/e2e-tests/src/scripted-tool-call";

const S = process.env.H184_S as string;
const root = join(S, "d18", "d");
const [pa, pb] = [join(S, "pa"), join(S, "pb")];
mkdirSync(root, { recursive: true, mode: 0o700 });
const out: Record<string, unknown> = {};
const host: any = await HermeticHostStack.start({ dataDir: root, fixtureBin: process.env.H184_FIXTURE as string, startTimeoutMs: 180_000 });
const base = join(S, "d18-oc");
const env = { configDir: join(base, "config"), dataDir: join(base, "data"), cacheDir: join(base, "cache"), workdir: pa };
for (const dir of [env.configDir, env.dataDir, env.cacheDir, join(env.dataDir, "eidnara")]) mkdirSync(dir, { recursive: true, mode: 0o700 });
const oc: any = await (RustTestHarness as any).createWithHost({ env, eidnaraConfig: { memory: { auto_capture: false, auto_search: { enabled: false } } } }, async () => ({
    connectionFile: host.connectionFile,
    hostLog: () => host.hostLog(),
    stop: async () => undefined,
}));
const sesA = await oc.createSession(pa);
const sesB = await oc.createSession(pb);
const log: string[] = [];
const tool = async (session: string, input: Record<string, unknown>) => {
    const text = String((await runScriptedToolCall(oc, session, { tool: "eidnara_memory", input, prompt: "Record this." } as any)).resultText);
    log.push(`${JSON.stringify(input).slice(0, 100)} => ${text.slice(0, 160)}`);
    return text;
};
const idOf = (text: string) => /"objectId":"(mem_[0-9a-f]{32})"/.exec(text)?.[1] ?? "";
const CATEGORIES = ["PROJECT_RULES", "ARCHITECTURE", "CONSTRAINTS", "CONFIG_VALUES", "NAMING"];
const note = (tag: string, n: number) => `The agent noted that the ${tag} batch ${n} of the fenwick console keeps ${100 + n} rows a page (note ${tag}${String(n).padStart(3, "0")}).`;
const ids: Record<string, string> = {};
for (let n = 0; n < 40; n += 1) ids[`A${n}`] = idOf(await tool(sesA, { action: "create", content: note("dan", n), category: CATEGORIES[n % 5] }));
for (let n = 0; n < 10; n += 1) ids[`B${n}`] = idOf(await tool(sesB, { action: "create", content: note("dbn", n), category: CATEGORIES[n % 5] }));
out.anti = (await tool(sesA, { action: "create", category: "REJECTED_APPROACH", antiMemory: { trigger: "making the dovrin reporter faster", rejectedStrategy: "reading the mistral table directly", rejectionReason: "the mistral table is not kept in step with the yarrow log" } })).slice(0, 200);
for (const n of [0, 1, 2, 3, 4]) out[`revise${n}`] = (await tool(sesA, { action: "revise", objectId: ids[`A${n}`], content: `${note("dan", n)} Revised: ${300 + n} rows.`, category: CATEGORIES[n % 5] })).slice(0, 120);
for (const n of [5, 6, 7]) out[`archive${n}`] = (await tool(sesA, { action: "archive", objectId: ids[`A${n}`], reason: "the console was dropped" })).slice(0, 120);
const command = async (args: string) => {
    const { error, response } = await oc.client.session.command({ path: { id: sesA }, body: { command: "eidnara-memory-mark", arguments: args, model: "mock-anthropic/mock-sonnet" } });
    return `${response?.status} ${typeof error === "string" ? error : JSON.stringify(error)}`.slice(0, 160);
};
for (const n of [10, 11, 12]) out[`stale${n}`] = await command(`mark_stale ${ids[`A${n}`]} --yes`);
out.created = Object.values(ids).filter((id) => id.length > 0).length;
out.log = log.slice(0, 2).concat(log.slice(-2));
await host.control?.gracefulShutdown();
const child = host.child;
if (child && child.exitCode === null && child.signalCode === null) await new Promise<void>((resolve) => child.once("exit", () => resolve()));
out.exit = `code ${child?.exitCode} signal ${child?.signalCode}`;
out.copy = spawnSync("cp", ["-a", root, join(S, "d18base", "d")], { encoding: "utf8" }).status;
writeFileSync(join(S, "d18-fill.json"), JSON.stringify(out, null, 1));
await oc.dispose().catch(() => undefined);
await host.stop().catch(() => undefined);
process.exit(0);
