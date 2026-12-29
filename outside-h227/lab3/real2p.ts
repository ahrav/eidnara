// real2p.ts: real2.ts on the prototype build (the maintenance pass asks the collector for what a delete ended), with 45 s more ahead of the stop; as real.ts, on the data root <S>/r4/d: eight sessions of two messages each, each deleted through
// OpenCode's own API a set time behind the return of its last turn (0, 1, 2, 3, 4, 6, 8 and 12 s), one kept.
// The sessions are typed one after another, so each delete is the newest act of the store when it is sent.
import { spawnSync } from "node:child_process";
import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { RustTestHarness } from "/data/tsw/checkout/packages/e2e-tests/src/rust-harness";
import { payloadManifestDigest } from "/data/tsw/checkout/packages/e2e-tests/src/rust-runner/payload-host";
import { mkOcEnv, mkRepo, S } from "/data/tsw/tmp/h227.VVhLF8/lab/lib.ts";
import { note } from "/data/tsw/tmp/h227.VVhLF8/lab/lib2.ts";

const root = "r8";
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

const started = lifecycle(["start", "--payload-dir", payload, "--payload-manifest-digest", payloadManifestDigest(payload)]);
log("start", `${started.status} ${started.stdout.trim().slice(0, 120)}`);
const host = { connectionFile: join(dataDir, "eidnara/run/connection.json"), hostLog: () => "", stop: async () => undefined };
const pa = mkRepo(join(S, root, "pa"));
const ocEnv = mkOcEnv(join(S, `${root}-oc`), dataDir, pa);
const h = await RustTestHarness.createWithHost(
    { env: ocEnv, modelContextLimit: 1_000_000, eidnaraConfig: { memory: { auto_capture: false }, source_capture: { enabled: true } } } as any,
    async () => host as any,
);
const say = (tag: string, n: number) => `h227${tag}plain${n} the pellam queue was slow on Tuesday, I only mention it.`;
const type = async (tag: string, expect: string) => {
    const session = await h.createSession(pa);
    for (const n of [1, 2]) {
        await h.sendPrompt(session, say(tag, n));
        note(tag, `plain${n}`, say(tag, n), session, "pa", expect);
    }
    return session;
};
// A first session, kept, so that the daemon's first pass and its consumer's registration lie behind.
await type("t9", "kept");
await Bun.sleep(8_000);
for (const seconds of [0, 1, 2, 3, 4, 6, 8, 12]) {
    const tag = `t${seconds}s`;
    const session = await type(tag, "gone");
    const typedAt = Date.now();
    await Bun.sleep(seconds * 1000);
    const deleted = await (h.client as any).session.delete({ path: { id: session }, query: { directory: pa } });
    log(`${tag} ${session}`, `deleted ${Date.now() - typedAt} ms behind its last turn: ${JSON.stringify(deleted.data ?? deleted.error).slice(0, 60)}`);
    await Bun.sleep(7_000);
}
await Bun.sleep(45_000);
await h.opencode.kill().catch(() => undefined);
const stopped = lifecycle(["stop"]);
log("stop", `${stopped.status} ${stopped.stdout.trim().slice(0, 120)}`);
process.exit(0);
