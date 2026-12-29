// Seat h264's walk of a store that the tip left behind, opened by the prototype. Run from packages/e2e-tests:
//   H264_TIP_BIN=<tip's direct_host_fixture> H264_PROTO_BIN=<the branch's> bun test ../../outside/h264/rig/walk-upgrade.test.ts --timeout 900000
// OpenCode, source capture on, four listed documents. On the tip's daemon a session captures the documents, then
// STRUCTURE.md is deleted and a second session composes: the tip retires the descriptor and leaves its evidence.
// The daemon is stopped and the branch's daemon starts on the same data root; a third session composes. Then
// docs/GUIDE.md leaves the list, both processes start anew and a fourth session composes. After each phase: the
// kernel's live document descriptors and the evidence rows of the four documents.
import { Database } from "bun:sqlite";
import { expect, it } from "bun:test";
import { copyFileSync, existsSync, mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

import { createIsolatedEnv } from "../../../packages/e2e-tests/src/opencode-runner/spawn.ts";
import { RustTestHarness } from "../../../packages/e2e-tests/src/rust-harness.ts";
import { HermeticHostStack } from "../../../packages/e2e-tests/src/rust-runner/hermetic-host.ts";
import { record, userFile, writeWorkspace } from "./lib.ts";
import { scriptedModel, sized } from "./model.ts";

const TIP = process.env.H264_TIP_BIN ?? "";
const PROTO = process.env.H264_PROTO_BIN ?? "";
const name = "oc-upgrade";

/** The evidence rows of the documents (`canonical`), by byte count, live or invalidated, read from a copy of the store. */
function evidence(dataDir: string): string[] {
    const scratch = mkdtempSync(join(tmpdir(), "h264-upgrade-"));
    const source = join(dataDir, "eidnara", "context", "kernel", "kernel.sqlite");
    const copy = join(scratch, "kernel.sqlite");
    copyFileSync(source, copy);
    for (const tail of ["-wal", "-shm"]) if (existsSync(source + tail)) copyFileSync(source + tail, copy + tail);
    const db = new Database(copy);
    try {
        const rows = db
            .query("SELECT byte_length AS bytes, invalidated_commit_seq IS NULL AS live FROM evidence_meta WHERE retention_class='canonical' ORDER BY byte_length")
            .all() as Array<{ bytes: number; live: number }>;
        return rows.map((row) => `${row.bytes}:${row.live ? "live" : "invalidated"}`);
    } finally {
        db.close();
        rmSync(scratch, { recursive: true, force: true });
    }
}

it("opens a store that the tip left with a retired document's evidence", async () => {
    expect(existsSync(TIP) && existsSync(PROTO)).toBe(true);
    const env = createIsolatedEnv();
    writeWorkspace(env.workdir, "oc-on");
    const file = userFile(true);
    const first = await HermeticHostStack.start({ dataDir: env.dataDir, fixtureBin: TIP, daemonConfig: file });
    const h = await RustTestHarness.createWithHost({ modelContextLimit: 1_000_000, eidnaraConfig: file, env }, async () => first);
    const base = join(env.dataDir, "..");
    h.mock.addMatcher(scriptedModel(sized));
    h.mock.addMatcher((body) => ({ text: "ok", usage: sized(body) }));
    const documents = async (host: HermeticHostStack) =>
        (await host.liveSourceDescriptors()).filter((d) => d.class === "repository_documents").map((d) => d.identity.relative_path).sort();
    const turn = async (host: HermeticHostStack, text: string) => {
        const session = await h.createSession(env.workdir);
        await h.sendPrompt(session, text);
        await host.settledSourceCapture();
        await h.sendPrompt(session, "A closing turn.");
        await host.settledSourceCapture();
    };
    const phases: Array<Record<string, unknown>> = [];
    const note = async (phase: string, host: HermeticHostStack) => {
        const live = await documents(host);
        await host.terminateHost();
        phases.push({ phase, live, evidence: evidence(env.dataDir) });
        record(name, "facts.json", phases);
    };
    let second: HermeticHostStack | undefined;
    try {
        await turn(first, "A first session on the tip's daemon.");
        rmSync(join(env.workdir, "STRUCTURE.md"));
        await turn(first, "A second session, behind the delete of STRUCTURE.md, still on the tip's daemon.");
        await note("the tip: captured, then STRUCTURE.md deleted and a composition", first);
        second = await HermeticHostStack.start({ dataDir: env.dataDir, fixtureBin: PROTO, daemonConfig: file });
        await turn(second, "A third session, on the branch's daemon over the same store.");
        await note("the branch's daemon on the same store, a composition", second);
        (file.project_docs as { files: string[] }).files = ["ARCHITECTURE.md", "STRUCTURE.md", "docs/LOCKED.md"];
        await second.restartHost();
        await h.restart({ eidnaraConfig: file, modelContextLimit: 1_000_000 });
        await turn(second, "A fourth session, behind docs/GUIDE.md leaving the list.");
        await note("the branch's daemon, docs/GUIDE.md off the list, a composition", second);
    } finally {
        record(name, "facts.json", phases);
        await second?.stop().catch(() => undefined);
        await h.dispose().catch(() => undefined);
        if (existsSync(base)) rmSync(base, { recursive: true, force: true });
    }
    expect(phases.length).toBe(3);
}, 900_000);
