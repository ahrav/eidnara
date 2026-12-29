// sdel.ts: sessions typed in OpenCode with source capture on, then five deleted with the wire's session.delete.
import { spawnSync } from "node:child_process";
import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { RustTestHarness } from "/data/tsw/checkout/packages/e2e-tests/src/rust-harness";
import { deliver, log, mkRepo, mkRoot, OUT, openWire, start, stop } from "./lib";

const SESSIONS = 12;
const MESSAGES = 4;
const config = { source_capture: { enabled: true }, memory: { auto_capture: false } };
const root = mkRoot("sdel", config);
start(root);
const host = { connectionFile: root.connectionFile, hostLog: () => "", stop: async () => undefined };
const repos = [mkRepo(join(root.base, "pa")), mkRepo(join(root.base, "pb"))];
const ocEnv = { configDir: join(root.base, "oc/config"), dataDir: root.dataDir, cacheDir: join(root.base, "oc/cache"), workdir: repos[0] as string };
for (const dir of [ocEnv.configDir, ocEnv.cacheDir]) mkdirSync(dir, { recursive: true, mode: 0o700 });
const h = await RustTestHarness.createWithHost({ env: ocEnv, modelContextLimit: 1_000_000, eidnaraConfig: config } as any, async () => host as any);
log("opencode", "started");
const NOUNS = ["pellam queue", "corvane ledger", "brindle export", "tamsin archive"];
const say = (s: number, m: number) => `h260 sdel session ${String(s).padStart(2, "0")} message ${m}: the ${NOUNS[m % NOUNS.length]} was slow on day ${s * 10 + m}, I only mention it.`;
const sessions: { n: number; session: string; workspace: string; texts: string[]; deleted?: unknown }[] = [];
for (let s = 0; s < SESSIONS; s += 1) {
    const workspace = repos[s % 2] as string;
    const session = await h.createSession(workspace);
    const texts: string[] = [];
    for (let m = 0; m < MESSAGES; m += 1) {
        await h.sendPrompt(session, say(s, m));
        texts.push(say(s, m));
    }
    sessions.push({ n: s, session, workspace, texts });
}
log("typed", { sessions: sessions.length, messages: SESSIONS * MESSAGES });
await Bun.sleep(12_000);
await h.opencode.kill().catch(() => undefined);
log("opencode", "ended");
await stop(root);
const artifacts = () => spawnSync("sh", ["-c", `find ${root.dataDir}/eidnara/context/kernel -type f | wc -l`], { encoding: "utf8" }).stdout.trim();
log("kernel files before deletes", artifacts());
writeFileSync(join(OUT, "session-delete.manifest.json"), JSON.stringify({ config, sessions }));
deliver(root, "session-delete-pre", `${SESSIONS} sessions of ${MESSAGES} typed messages each in OpenCode (mock model) with source_capture.enabled true and memory.auto_capture false, over 2 workspaces; OpenCode ended, 12 s wait, daemon stopped; before any delete. OpenCode shares the data root (its own directory opencode/ stands beside eidnara/)`, { sessions: SESSIONS, messages: SESSIONS * MESSAGES, manifest: join(OUT, "session-delete.manifest.json") });

start(root);
const victims = sessions.filter((row) => row.n < 5);
for (const victim of victims) {
    const wire = await openWire(root, victim.workspace, victim.session);
    const began = Date.now();
    victim.deleted = await wire.raw({ method: "session.delete" }, 60_000).catch((error: unknown) => `no answer: ${String(error).slice(0, 200)}`);
    log(`session.delete ${victim.n}`, { answer: victim.deleted, ms: Date.now() - began });
    await wire.close();
}
await Bun.sleep(30_000);
await stop(root);
log("kernel files after deletes", artifacts());
writeFileSync(join(OUT, "session-delete.manifest.json"), JSON.stringify({ config, sessions }));
deliver(root, "session-delete", `the root of session-delete-pre started again; 5 sessions (n 0..4) deleted with the wire's session.delete on a Context route of the session; daemon left running 30 s; stopped`, { sessions: SESSIONS, deleted: victims.length, answers: victims.map((v) => v.deleted), manifest: join(OUT, "session-delete.manifest.json") });
process.exit(0);
