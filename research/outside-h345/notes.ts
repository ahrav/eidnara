// Seat h345: the agent's note (`eidnara_note`) across one path that comes to name a second place: written in the first
// place, read in the second. The Memory Store keys notes by the project's path. Research file.
import { mkdirSync, rmSync } from "node:fs";
import { PiTestHarness } from "/data/tsw/checkout/packages/e2e-tests/src/pi-harness";
import { awaitStore } from "/data/tsw/checkout/packages/e2e-tests/src/pi-runner/rust-fixture";
import { createPiIsolatedEnv, type PiIsolatedEnv } from "/data/tsw/checkout/packages/e2e-tests/src/pi-runner/spawn";
import { runScriptedPiToolCall } from "/data/tsw/checkout/packages/e2e-tests/src/scripted-pi-tool-call";
import { startHost } from "/data/tsw/tmp/h345.euOxyj/lib.ts";
import { plain } from "/data/tsw/tmp/h345.euOxyj/waydefs.ts";

const S = "/data/tsw/tmp/h345.euOxyj";
const NAME = process.env.H345_NAME ?? "tip";
const DATA = `${S}/dn-${NAME}`;
const base = `${S}/wn-${NAME}`;
const ANSWER = { text: "Done.", usage: { input_tokens: 100, output_tokens: 10 } };

const host = await startHost(DATA, { daemonConfig: { memory: { auto_capture: false } } });
const CONFIG = {
    host: { connection_file: host.connectionFile },
    memory: { enabled: true, auto_capture: false, auto_search: { enabled: false }, git_commit_indexing: { enabled: false } },
};
/** One Pi session at `env.workdir` that calls the note tool once with `input`; the tool's answer as the model gets it. */
async function note(env: PiIsolatedEnv, input: Record<string, unknown>): Promise<string> {
    await awaitStore(host, env.workdir);
    const h = await PiTestHarness.create({ env, mockDefault: ANSWER, eidnaraConfig: CONFIG });
    try {
        return await runScriptedPiToolCall(h, "eidnara_note", input);
    } finally {
        await h.dispose();
    }
}
const short = (text: string): string => text.replaceAll(S, "$S").replace(/\s+/g, " ").slice(0, 420);
try {
    rmSync(base, { recursive: true, force: true });
    mkdirSync(base, { recursive: true });
    const home = createPiIsolatedEnv();
    const P = `${base}/proj`;
    plain(P, "first");
    plain(`${base}/other`, "second");
    const env = { ...home, workdir: P };
    console.log(`${NAME}: the first place writes a note: ${short(await note(env, { action: "write", content: "NOTEONE: the deploy key lives in the vault under falcon." }))}`);
    console.log(`${NAME}: the first place, a new session reads: ${short(await note(env, { action: "read" }))}`);
    rmSync(`${base}/aside`, { recursive: true, force: true });
    mkdirSync(`${base}/aside`);
    // The first folder is moved away and another folder is moved to its path.
    const { renameSync } = await import("node:fs");
    renameSync(P, `${base}/aside/first`);
    renameSync(`${base}/other`, P);
    console.log(`${NAME}: the second place, a new session reads: ${short(await note(env, { action: "read" }))}`);
    console.log(`${NAME}: the second place writes a note: ${short(await note(env, { action: "write", content: "NOTETWO: the second place ships on Fridays." }))}`);
    renameSync(P, `${base}/other`);
    renameSync(`${base}/aside/first`, P);
    console.log(`${NAME}: the first place again, a new session reads: ${short(await note(env, { action: "read" }))}`);
    rmSync(home.baseDir, { recursive: true, force: true });
} catch (error) {
    console.error(String(error instanceof Error ? error.stack : error));
    console.error(`host log tail:\n${host.hostLog().slice(-2000)}`);
    process.exitCode = 1;
} finally {
    await host.stop().catch(() => undefined);
}
