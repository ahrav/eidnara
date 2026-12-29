// real.ts: the product's own daemon (the built payload's `eidnara-host start`, release build of the tip) on a data
// root of its own (<S>/r3/d), with its own configuration directory, a real OpenCode with the built plugin and the e2e
// package's scripted Anthropic mock. Source capture is consented in the daemon's user file; no memory is captured
// (no model stands for it), so every capture here is uncited. Three sessions: q1 is deleted twelve seconds behind its
// last message, q3 is deleted right behind its last message, q2 is kept. Then the daemon is stopped by its launcher.
import { spawnSync } from "node:child_process";
import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { RustTestHarness } from "/data/tsw/checkout/packages/e2e-tests/src/rust-harness";
import { payloadManifestDigest } from "/data/tsw/checkout/packages/e2e-tests/src/rust-runner/payload-host";
import { mkOcEnv, mkRepo, S } from "/data/tsw/tmp/h227.VVhLF8/lab/lib.ts";
import { note } from "/data/tsw/tmp/h227.VVhLF8/lab/lib2.ts";

const root = process.env.H227_ROOT ?? "r3";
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
log("start", `${started.status} ${started.stdout.trim().slice(0, 300)} ${started.stderr.trim().slice(0, 300)}`);
const host = {
    connectionFile: join(dataDir, "eidnara/run/connection.json"),
    hostLog: () => "",
    stop: async () => undefined,
};
const pa = mkRepo(join(S, root, "pa"));
const ocEnv = mkOcEnv(join(S, `${root}-oc`), dataDir, pa);
const h = await RustTestHarness.createWithHost(
    { env: ocEnv, modelContextLimit: 1_000_000, eidnaraConfig: { memory: { auto_capture: false }, source_capture: { enabled: true } } } as any,
    async () => host as any,
);
log("opencode", h.opencode.url);
const say = (tag: string, n: number) => `h227${tag}plain${n} the pellam queue was slow on Tuesday, I only mention it.`;
const type = async (tag: string, expect: string) => {
    const session = await h.createSession(pa);
    for (const n of [1, 2]) {
        await h.sendPrompt(session, say(tag, n));
        note(tag, `plain${n}`, say(tag, n), session, "pa", expect);
    }
    log(`typed ${tag}`, session);
    return session;
};
const remove = async (session: string) => {
    const deleted = await (h.client as any).session.delete({ path: { id: session }, query: { directory: pa } });
    log(`deleted ${session}`, JSON.stringify(deleted.data ?? deleted.error).slice(0, 120));
};
const q1 = await type("q1", "gone");
await type("q2", "kept");
await Bun.sleep(12_000);
await remove(q1);
const q3 = await type("q3", "gone");
await remove(q3);
await Bun.sleep(6_000);
const status = lifecycle(["status"]);
log("status", status.stdout.trim().slice(0, 200));
await h.opencode.kill().catch(() => undefined);
const stopped = lifecycle(["stop"]);
log("stop", `${stopped.status} ${stopped.stdout.trim().slice(0, 200)}`);
process.exit(0);
