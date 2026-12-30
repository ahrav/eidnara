// Seat h302, joint C (Pi): does a typed sentence reach the daemon's capture queue and come back as a rule, when the
// plugin is of this tree's release and the daemon is the direct-host fixture of another build?
// The fixture is started by this tree's own `HermeticHostStack`, as `typed-capture-pi.test.ts` starts it.
// Usage (from packages/e2e-tests of a release's tree): bun h302-c-pi.ts <fixture binary> <out file>
import { Database } from "bun:sqlite";
import { mkdirSync, mkdtempSync, readdirSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { PiTestHarness } from "./src/pi-harness";
import { awaitStore } from "./src/pi-runner/rust-fixture";
import { createPiIsolatedEnv } from "./src/pi-runner/spawn";
import { HermeticHostStack } from "./src/rust-runner/hermetic-host";

const [fixtureBin, outFile] = process.argv.slice(2);
const usage = { input_tokens: 100, output_tokens: 10, cache_creation_input_tokens: 100 };
const out: Record<string, unknown> = { harness: "pi" };
const cut = (value: unknown, n: number): string => String(value).slice(0, n);
const TYPED = "Always check the tide table before the ferry sails.";

function storeFiles(dataDir: string): string[] {
    return readdirSync(dataDir, { recursive: true, encoding: "utf8" })
        .filter((name) => /\.(db|sqlite|sqlite3)$/.test(name))
        .map((name) => join(dataDir, name));
}

function captureJobs(dataDir: string): Array<Record<string, unknown>> {
    for (const file of storeFiles(dataDir)) {
        const db = new Database(file, { readonly: true });
        try {
            const table = db
                .query("SELECT name FROM sqlite_master WHERE type='table' AND name='memory_capture_jobs'")
                .get();
            if (!table) continue;
            return db.query("SELECT * FROM memory_capture_jobs ORDER BY rowid").all() as Array<Record<string, unknown>>;
        } finally {
            db.close();
        }
    }
    return [];
}

function counts(dataDir: string): Record<string, Record<string, number>> {
    const all: Record<string, Record<string, number>> = {};
    for (const file of storeFiles(dataDir)) {
        const db = new Database(file, { readonly: true });
        try {
            const names = db.query("SELECT name FROM sqlite_master WHERE type='table' ORDER BY name").all() as Array<{ name: string }>;
            const found: Record<string, number> = {};
            for (const { name } of names) {
                if (!/capture|memor|decision|candidate|hint/.test(name)) continue;
                const n = (db.query(`SELECT COUNT(*) AS n FROM "${name}"`).get() as { n: number }).n;
                if (n !== 0) found[name] = n;
            }
            all[file.slice(dataDir.length + 1)] = found;
        } catch (error) {
            all[file.slice(dataDir.length + 1)] = { error: -1 };
        } finally {
            db.close();
        }
    }
    return all;
}

function brief(jobs: Array<Record<string, unknown>>): unknown[] {
    return jobs.map((job) => ({ role: job.role, text: cut(job.text, 70), keys: Object.keys(job).length }));
}

const hostRoot = realpathSync(mkdtempSync(join(tmpdir(), "h302c-")));
const dataDir = join(hostRoot, "data");
mkdirSync(dataDir, { recursive: true });
const env = createPiIsolatedEnv();
const config = {
    memory: { enabled: true, auto_capture: true, auto_search: { enabled: false }, git_commit_indexing: { enabled: false } },
};
let stack: HermeticHostStack | undefined;
let h: PiTestHarness | undefined;
try {
    stack = await HermeticHostStack.start({
        dataDir,
        fixtureBin: fixtureBin as string,
        startTimeoutMs: 120_000,
        daemonConfig: {
            history_summarizer: { module_model: "fixture/deterministic" },
            memory: { auto_capture: true },
        },
    });
    await awaitStore(stack, env.workdir);
    out.fixture_started = true;
    h = await PiTestHarness.create({
        env,
        eidnaraConfig: { host: { connection_file: stack.connectionFile }, ...config },
        mockDefault: { text: "Noted.", usage },
    });
    const turn = await h.sendPrompt(TYPED, { timeoutMs: 120_000 });
    out.turn1 = { assistantText: turn.assistantText };
    let jobs: Array<Record<string, unknown>> = [];
    for (let i = 0; i < 100; i++) {
        jobs = captureJobs(dataDir);
        if (jobs.some((job) => job.role === "user")) break;
        await Bun.sleep(100);
    }
    out.jobs_after_turn1 = brief(jobs);
    out.job_columns = jobs[0] ? Object.keys(jobs[0]).sort() : [];
    await h.sendPrompt("Thank you, go on.", { timeoutMs: 120_000 });
    await Bun.sleep(8_000);
    out.jobs_after_turn2 = brief(captureJobs(dataDir));
    out.counts_after_session1 = counts(dataDir);
    await h.dispose();
    h = undefined;
    // A second process and session on the same project.
    h = await PiTestHarness.create({
        env,
        eidnaraConfig: { host: { connection_file: stack.connectionFile }, ...config },
        mockDefault: { text: "Ready.", usage },
    });
    await h.sendPrompt("What should I do before the ferry sails?", { timeoutMs: 120_000 });
    const request = h.mock.lastRequest() as { body: { messages?: unknown; system?: unknown } } | null;
    const said = JSON.stringify([request?.body.messages, request?.body.system]);
    out.session2 = {
        block_in_messages: said.includes("<project-memory>"),
        typed_sentence_in_block: said.includes("check the tide table before the ferry sails"),
    };
    out.counts_after_session2 = counts(dataDir);
} catch (error) {
    out.error = cut(error, 2500);
} finally {
    await h?.dispose().catch(() => undefined);
    await stack?.stop().catch((error: unknown) => {
        out.stop_error = cut(error, 300);
    });
    rmSync(env.baseDir, { recursive: true, force: true });
    rmSync(hostRoot, { recursive: true, force: true });
}
writeFileSync(outFile as string, `${JSON.stringify(out)}\n`);
console.log(`H302-RESULT ${JSON.stringify(out)}`);
process.exit(0);
