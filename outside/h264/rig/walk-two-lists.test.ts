// Seat h264's walk of two open sessions whose routes froze different lists. Run from packages/e2e-tests:
//   EIDNARA_E2E_DIRECT_HOST_FIXTURE_BIN=<fixture> H264_ROUNDS=3 bun test ../../outside/h264/rig/walk-two-lists.test.ts --timeout 900000
// OpenCode, source capture on, four listed documents. Session S1 opens under the list of four. The daemon's user file
// is rewritten with docs/GUIDE.md off the list while every process goes on, and session S2 opens: its route loads
// the file anew. Then the two sessions are driven to compose in turn (a fold each). After every turn that moved a
// document counter of the capture: the kernel's live document descriptors, the evidence rows of the documents, the
// kernel's commits by cause, and whether the session's own first message still shows docs/GUIDE.md.
import { Database } from "bun:sqlite";
import { expect, it } from "bun:test";
import { copyFileSync, existsSync, mkdtempSync, readdirSync, rmSync, statSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

import { ballastProse } from "../../../packages/e2e-tests/src/ballast.ts";
import { createIsolatedEnv } from "../../../packages/e2e-tests/src/opencode-runner/spawn.ts";
import { RustTestHarness } from "../../../packages/e2e-tests/src/rust-harness.ts";
import { buildDirectHostFixture, HermeticHostStack } from "../../../packages/e2e-tests/src/rust-runner/hermetic-host.ts";
import { DOCS_AFTER, record, type Shown, shownBy, userFile, writeWorkspace } from "./lib.ts";
import { textsOf } from "./markers.ts";
import { scriptedModel, sized } from "./model.ts";

const WINDOW = 60_000;
const ROUNDS = Number(process.env.H264_ROUNDS ?? 3);
const name = "oc-two-lists";
const order = (value: Record<string, unknown>) => `h264:${JSON.stringify(value)}`;
const MOVED = ["documents_retired", "documents_unchanged", "documents_missing", "documents_unreadable", "documents_refused"];

/** Bytes and files under `dir`. */
function tree(dir: string): { files: number; bytes: number } {
    let files = 0;
    let bytes = 0;
    if (!existsSync(dir)) return { files, bytes };
    for (const entry of readdirSync(dir, { withFileTypes: true, recursive: true })) {
        if (!entry.isFile()) continue;
        files += 1;
        bytes += statSync(join(entry.parentPath, entry.name)).size;
    }
    return { files, bytes };
}

/** The kernel as a copy of its files shows it; a copy torn by a write is taken again. */
function kernel(dataDir: string): Record<string, unknown> {
    const root = join(dataDir, "eidnara", "context", "kernel");
    const source = join(root, "kernel.sqlite");
    for (let attempt = 1; ; attempt++) {
        const scratch = mkdtempSync(join(tmpdir(), "h264-two-"));
        const copy = join(scratch, "kernel.sqlite");
        try {
            copyFileSync(source, copy);
            for (const tail of ["-wal", "-shm"]) if (existsSync(source + tail)) copyFileSync(source + tail, copy + tail);
            const db = new Database(copy);
            try {
                const all = (sql: string) => db.query(sql).all() as Array<Record<string, unknown>>;
                return {
                    commits: (all("SELECT max(commit_seq) AS n FROM commit_log")[0]?.n as number) ?? 0,
                    causes: Object.fromEntries(all("SELECT coalesce(cause,'') AS cause, count(*) AS n FROM commit_log GROUP BY 1").map((row) => [row.cause, row.n])),
                    evidence: all(
                        "SELECT byte_length AS bytes, sum(invalidated_commit_seq IS NULL) AS live, sum(invalidated_commit_seq IS NOT NULL) AS invalidated FROM evidence_meta WHERE retention_class='canonical' GROUP BY 1 ORDER BY 1",
                    ).map((row) => `${row.bytes}: ${row.live} live, ${row.invalidated} invalidated`),
                    objects: Object.fromEntries(
                        all("SELECT object_kind AS kind, sum(invalidated_commit_seq IS NULL) AS live, sum(invalidated_commit_seq IS NOT NULL) AS invalidated FROM object_registry GROUP BY 1").map((row) => [row.kind, `${row.live} live, ${row.invalidated} invalidated`]),
                    ),
                    sqliteBytes: statSync(source).size + (existsSync(`${source}-wal`) ? statSync(`${source}-wal`).size : 0),
                    artifacts: tree(join(root, "artifacts")),
                    attempt,
                };
            } finally {
                db.close();
            }
        } catch (error) {
            if (attempt >= 5) return { error: String(error) };
            Bun.sleepSync(200);
        } finally {
            rmSync(scratch, { recursive: true, force: true });
        }
    }
}

it("drives two open sessions with different lists to compose in turn", async () => {
    const env = createIsolatedEnv();
    const texts = writeWorkspace(env.workdir, "oc-on");
    const guide = textsOf("oc-on").find((text) => text.path === "docs/GUIDE.md");
    const file = userFile(true);
    const host = await HermeticHostStack.start({ dataDir: env.dataDir, fixtureBin: await buildDirectHostFixture(), daemonConfig: file });
    const h = await RustTestHarness.createWithHost({ modelContextLimit: WINDOW, eidnaraConfig: file, env }, async () => host);
    const base = join(env.dataDir, "..");
    h.mock.addMatcher(scriptedModel(sized));
    h.mock.addMatcher((body) => ({ text: "ok", usage: sized(body) }));
    const steps: Shown[] = [];
    const states: Array<Record<string, unknown>> = [];
    const facts: Record<string, unknown> = { name, rounds: ROUNDS, fixture: process.env.EIDNARA_E2E_DIRECT_HOST_FIXTURE_BIN ?? "built" };
    let signature = "";
    const began = Date.now();
    /** One turn of `session`; where the capture's document counters moved behind it, the state is noted. Returns whether they moved. */
    const say = async (who: string, session: string, step: string, text: string): Promise<boolean> => {
        const response = await h.sendPrompt(session, text);
        const parts = (response as { data?: { parts?: Array<{ type?: string; text?: string }> } })?.data?.parts ?? [];
        const shown = shownBy(step, h.mainRequests().at(-1)?.body, parts.filter((p) => p.type === "text").map((p) => p.text ?? "").join(" "), texts);
        steps.push(shown);
        const counters = await host.settledSourceCapture();
        const now = MOVED.map((key) => counters[key] ?? 0).join(",");
        if (now === signature) return false;
        signature = now;
        const live = (await host.liveSourceDescriptors()).filter((d) => d.class === "repository_documents").map((d) => d.identity.relative_path).sort();
        states.push({
            who,
            step,
            turn: steps.length,
            seconds: Math.round((Date.now() - began) / 100) / 10,
            live,
            showsGuide: guide ? shown.m0.includes(`${guide.road}.s`) : null,
            requestBytes: shown.bytes,
            counters: Object.fromEntries([...MOVED, "units_published", "completed", "publish_ms_last", "publish_ms_max", "kernel_error"].map((key) => [key, counters[key] ?? 0])),
            ...kernel(env.dataDir),
        });
        record(name, "states.json", states);
        return true;
    };
    /** Fills `session` until one of its passes composes (a document counter moves), `most` turns at the most; two short turns behind it. */
    const compose = async (who: string, session: string, label: string, most: number) => {
        let turns = 0;
        let moved = false;
        while (!moved && turns < most) {
            turns += 1;
            moved = await say(who, session, `${label}.fill${turns}`, `${label} filler ${turns}: ${ballastProse(2_500)}`);
        }
        for (let i = 1; i <= 2; i++) await say(who, session, `${label}.short${i}`, `A short turn. ${order({ verb: "say", text: "Yes." })}`);
        return { turns, moved };
    };
    try {
        const s1 = await h.createSession(env.workdir);
        await say("S1", s1, "s1.first", `The first session opens under the list of four. ${order({ verb: "say", text: "Hello." })}`);
        await say("S1", s1, "s1.second", `A second turn. ${order({ verb: "say", text: "Yes." })}`);
        // The list changes on disk while the daemon, OpenCode and S1 go on.
        writeFileSync(join(env.dataDir, "fixture-config", "eidnara", "eidnara.jsonc"), JSON.stringify({ ...file, project_docs: { files: [...DOCS_AFTER] } }), { mode: 0o600 });
        const s2 = await h.createSession(env.workdir);
        await say("S2", s2, "s2.first", `The second session opens behind the edit of the list. ${order({ verb: "say", text: "Hello." })}`);
        await say("S2", s2, "s2.second", `A second turn. ${order({ verb: "say", text: "Yes." })}`);
        const folds: Array<Record<string, unknown>> = [];
        for (let round = 1; round <= ROUNDS; round++) {
            folds.push({ round, who: "S1", ...(await compose("S1", s1, `r${round}.s1`, 24)) });
            folds.push({ round, who: "S2", ...(await compose("S2", s2, `r${round}.s2`, 24)) });
        }
        facts.folds = folds;
        facts.turns = steps.length;
        facts.seconds = Math.round((Date.now() - began) / 1000);
        const counters = await host.settledSourceCapture();
        facts.counters = counters;
        await host.terminateHost();
        facts.end = kernel(env.dataDir);
        facts.hostLogTail = host.hostLog().slice(-2_000);
    } finally {
        record(name, "steps.json", steps);
        record(name, "states.json", states);
        record(name, "facts.json", facts);
        await h.dispose().catch(() => undefined);
        if (existsSync(base)) rmSync(base, { recursive: true, force: true });
    }
    expect(states.length).toBeGreaterThan(1);
}, 900_000);
