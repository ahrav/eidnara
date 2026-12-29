// real4p.ts: real4.ts on the prototype build, with 45 s ahead of the stop in the place of 8 s; (after real3.ts, whose kill found no process): kills of the product's own daemon inside a delete whose hand-overs take objects (data root <S>/r6/d).
// Twenty-one victims of two messages each are typed in OpenCode; eight seconds later (the claim consumer has passed
// every capture, so a clean delete removes the objects at once) each victim in turn gets the wire's session.delete
// over a route that the lab's own client opened ahead, and the daemon's process is ended by SIGKILL 0 to 20 ms
// behind the send. The killed root is copied, the launcher starts the daemon again, the delete is sent again, and
// at the end each victim's first text is typed once more in a new session (the same bytes published again).
import { spawnSync } from "node:child_process";
import { existsSync, mkdirSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { RustTestHarness } from "/data/tsw/checkout/packages/e2e-tests/src/rust-harness";
import { dialDaemon } from "/data/tsw/checkout/packages/e2e-tests/src/rust-runner/dial";
import { payloadManifestDigest } from "/data/tsw/checkout/packages/e2e-tests/src/rust-runner/payload-host";
import { mkOcEnv, mkRepo, S } from "/data/tsw/tmp/h227.VVhLF8/lab/lib.ts";
import { note } from "/data/tsw/tmp/h227.VVhLF8/lab/lib2.ts";

const root = "r9";
const dataDir = join(S, root, "d");
const cfg = join(S, root, "cfg");
const home = join(S, root, "home");
const payload = "/data/tsw/checkout/packages/host-linux-x64-gnu";
const launcher = join(payload, "payload/bin/eidnara-host");
mkdirSync(dataDir, { recursive: true, mode: 0o700 });
mkdirSync(join(cfg, "eidnara"), { recursive: true, mode: 0o700 });
mkdirSync(home, { recursive: true, mode: 0o700 });
writeFileSync(join(cfg, "eidnara", "eidnara.jsonc"), JSON.stringify({ source_capture: { enabled: true }, memory: { auto_capture: false } }), { mode: 0o600 });
const env = { PATH: "/usr/bin:/bin", XDG_DATA_HOME: dataDir, XDG_CONFIG_HOME: cfg, HOME: home, EIDNARA_HOST_TEST_PHASE_CAP_MS: "30000" };
const lifecycle = (args: string[]) => spawnSync(launcher, args, { encoding: "utf8", env, timeout: 300_000 });
const log = (name: string, value: unknown) => console.log(`${new Date().toISOString()} ${name}: ${typeof value === "string" ? value : JSON.stringify(value)}`);
const start = () => lifecycle(["start", "--payload-dir", payload, "--payload-manifest-digest", payloadManifestDigest(payload)]);
const connectionFile = join(dataDir, "eidnara/run/connection.json");

/** The daemon's process, as its own lifecycle record names it (`eidnara/run/host-lifecycle.json`). This script's launcher started it. */
function daemonPids(): number[] {
    try {
        const record = JSON.parse(readFileSync(join(dataDir, "eidnara/run/host-lifecycle.json"), "utf8"));
        return typeof record.pid === "number" && record.phase === "running" ? [record.pid] : [];
    } catch {
        return [];
    }
}
const gone = async (pids: number[]) => {
    for (let i = 0; i < 200 && pids.some((pid) => existsSync(`/proc/${pid}`)); i += 1) await Bun.sleep(25);
};
const copy = (tag: string) => {
    const target = join(S, "obs", `${root}-${tag}`, "d");
    mkdirSync(target, { recursive: true });
    spawnSync("cp", ["-a", join(dataDir, "eidnara"), join(dataDir, ".eidnara-coordination"), target]);
};

log("start", `${start().status}`);
const host = { connectionFile, hostLog: () => "", stop: async () => undefined };
const pa = mkRepo(join(S, root, "pa"));
const ocEnv = mkOcEnv(join(S, `${root}-oc`), dataDir, pa);
const h = await RustTestHarness.createWithHost(
    { env: ocEnv, modelContextLimit: 1_000_000, eidnaraConfig: { memory: { auto_capture: false }, source_capture: { enabled: true } } } as any,
    async () => host as any,
);
const say = (tag: string, n: number) => `h227${tag}plain${n} the pellam queue was slow on Tuesday, I only mention it.`;
const victims: { tag: string; session: string; delay: number }[] = [];
for (let delay = 0; delay <= 20; delay += 1) {
    const tag = `rk${String(delay).padStart(2, "0")}`;
    const session = await h.createSession(pa);
    for (const n of [1, 2]) {
        await h.sendPrompt(session, say(tag, n));
        note(tag, `plain${n}`, say(tag, n), session, "pa", "gone");
    }
    victims.push({ tag, session, delay });
}
log("typed", victims.length);
await Bun.sleep(8_000);
const wire = async (session: string, killAfter: number | undefined) => {
    const identity = { project_root: pa, harness: "opencode", session };
    const client = await dialDaemon({ connectionFile } as any);
    try {
        const route = await client.routeOpen({ kind: "tool_provider", module_id: "context" } as any, identity as any);
        const pids = daemonPids();
        const sent = Date.now();
        const pending = client.request(route, { method: "session.delete", session_id: session }, { timeoutMs: 15_000 } as any).then(
            (answer) => JSON.stringify(answer),
            (error) => `no answer: ${String(error).slice(0, 60)}`,
        );
        let killedAt: number | undefined;
        if (killAfter !== undefined) {
            await Bun.sleep(killAfter);
            for (const pid of pids) process.kill(pid, "SIGKILL");
            killedAt = Date.now() - sent;
            await gone(pids);
        }
        return { answer: await pending, killedAt, ms: Date.now() - sent, pids };
    } finally {
        await client.closeAsync().catch(() => undefined);
    }
};
// Three clean deletes, timed, of sessions typed for it.
let longest = 0;
for (const n of [1, 2, 3]) {
    const tag = `rc${n}`;
    const session = await h.createSession(pa);
    for (const m of [1, 2]) {
        await h.sendPrompt(session, say(tag, m));
        note(tag, `plain${m}`, say(tag, m), session, "pa", "gone");
    }
    await Bun.sleep(4_000);
    const clean = await wire(session, undefined);
    longest = Math.max(longest, clean.ms);
    log(tag, { answer: clean.answer, ms: clean.ms, pids: clean.pids });
}
const span = Math.max(8, Math.ceil(longest * 1.5));
for (const [index, victim] of victims.entries()) {
    victim.delay = Math.round((index * span) / (victims.length - 1));
    const first = await wire(victim.session, victim.delay);
    copy(`${victim.tag}-killed`);
    const again = start();
    const second = await wire(victim.session, undefined);
    log(victim.tag, { delay: victim.delay, killedAt: first.killedAt, pids: first.pids, first: first.answer, restart: `${again.status} ${again.stdout.slice(0, 90)}`, second: second.answer });
}
await Bun.sleep(3_000);
for (const victim of victims) {
    const session = await h.createSession(pa);
    await h.sendPrompt(session, say(victim.tag, 1));
    note(victim.tag, "plain1-again", say(victim.tag, 1), session, "pa", "kept (typed again in a new session)");
}
log("typed again", victims.length);
await Bun.sleep(45_000);
await h.opencode.kill().catch(() => undefined);
log("stop", `${lifecycle(["stop"]).status}`);
copy("final");
process.exit(0);
