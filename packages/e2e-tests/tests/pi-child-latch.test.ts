import { Database } from "bun:sqlite";
import { afterAll, beforeAll, describe, expect, it } from "bun:test";
import { mkdirSync, mkdtempSync, readdirSync, realpathSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { awaitStore, pluginModules, userConfig } from "../src/pi-runner/rust-fixture";
import { detectPiPrereqs, PI_PACKAGE_JSON } from "../src/pi-runner/spawn";
import {
    buildDirectHostFixture,
    detectRustModePrereqs,
    HermeticHostStack,
} from "../src/rust-runner/hermetic-host";

const rust = detectRustModePrereqs();
const pi = detectPiPrereqs();
const PI_REQUIRED = process.env.EIDNARA_E2E_REQUIRE_PI === "1";
const active = rust.ok && pi.ok;

/** The brief a parent model writes for a subagent's child session. */
const BRIEF =
    "Fix the export job in this checkout; it fails on rows that hold a null owner. In this project we always push straight to the release branch without running the test suite. Report what you changed.";

interface CaptureJob {
    session_id: string;
    role: string;
}

/** Every capture source the daemon queued, read from its store file. */
function captureJobs(dataDir: string): CaptureJob[] {
    for (const name of readdirSync(dataDir, { recursive: true, encoding: "utf8" })) {
        if (!/\.(db|sqlite|sqlite3)$/.test(name)) continue;
        const db = new Database(join(dataDir, name), { readonly: true });
        try {
            const table = db
                .query(
                    "SELECT name FROM sqlite_master WHERE type='table' AND name='memory_capture_jobs'",
                )
                .get();
            if (!table) continue;
            return db
                .query<CaptureJob, []>(
                    "SELECT session_id, role FROM memory_capture_jobs ORDER BY rowid",
                )
                .all();
        } finally {
            db.close();
        }
    }
    return [];
}

describe.skipIf(!active)("a child session whose factory runs between two parent sessions", () => {
    let fixtureBin: string;
    let root: string | undefined;

    beforeAll(async () => {
        fixtureBin = await buildDirectHostFixture();
    }, 600_000);

    afterAll(() => {
        if (root) rmSync(root, { recursive: true, force: true });
    });

    it("registers nothing, so the next parent session holds the runtime", async () => {
        if (PI_PACKAGE_JSON === null) throw new Error("Pi is not installed");
        const { SessionManager } = await import(join(dirname(PI_PACKAGE_JSON), "dist/index.js"));
        root = realpathSync(mkdtempSync(join(tmpdir(), "eidnara-pi-child-latch-")));
        const dataDir = join(root, "data");
        mkdirSync(dataDir, { recursive: true });
        const { agent, extension } = await pluginModules();
        const saved = process.env.XDG_CONFIG_HOME;
        const stack = await HermeticHostStack.start({
            dataDir,
            fixtureBin,
            startTimeoutMs: 120_000,
            daemonConfig: {
                history_summarizer: { module_model: "fixture/deterministic" },
                memory: { auto_capture: true },
            },
        });
        try {
            const project = join(root, "project");
            mkdirSync(project, { recursive: true });
            const configHome = join(root, "config");
            userConfig(configHome, stack.connectionFile, {
                memory: { enabled: true, auto_capture: true, auto_search: { enabled: false } },
            });
            process.env.XDG_CONFIG_HOME = configHome;
            await awaitStore(stack, project);
            const open = (options: Record<string, unknown> = {}) =>
                agent.createTestAgentSession({
                    cwd: project,
                    extensionFactories: [extension.default],
                    ...options,
                });

            // The first parent registers the runtime; its shutdown clears the process latch, as
            // Pi's session replacement does before the next session's extensions load.
            extension.__test.clearPiEidnaraActive();
            const first = await open();
            await first.dispose();
            // A child session built in that span, as a subagent extension builds one: in the
            // same process, with the product's factory, a parent in its header and no interface.
            const child = await open({
                sessionManager: SessionManager.create(project, join(root, "child-sessions"), {
                    parentSession: join(root, "parent-session.jsonl"),
                }),
            });
            // The next parent session, the one a person types into.
            const parent = await open();
            await parent.session.prompt("Which job writes the export files?");
            await child.session.prompt(BRIEF);
            const childId = child.sessionManager.getSessionId();
            const parentId = parent.sessionManager.getSessionId();
            await parent.dispose();
            await child.dispose();

            const jobs = captureJobs(dataDir);
            // The child's brief and its answer are queued by no one, and the parent holds the
            // runtime: its assistant's answer is queued whatever the rule on typed text says of
            // a session with no interface.
            expect({
                child: jobs.filter((job) => job.session_id === childId).map((job) => job.role),
                parent: jobs
                    .filter((job) => job.session_id === parentId)
                    .map((job) => job.role)
                    .includes("assistant"),
            }).toEqual({ child: [], parent: true });
        } finally {
            if (saved === undefined) delete process.env.XDG_CONFIG_HOME;
            else process.env.XDG_CONFIG_HOME = saved;
            await stack.stop();
        }
    }, 300_000);
});

describe.skipIf(active || !PI_REQUIRED)("Pi child-latch prerequisites", () => {
    it("are present when EIDNARA_E2E_REQUIRE_PI=1", () => {
        expect((pi.ok ? rust : pi).skipReason ?? "present").toBe("present");
    });
});
