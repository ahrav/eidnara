import { afterAll, beforeAll, describe, expect, it } from "bun:test";
import { existsSync, readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { storageSubtreePath } from "@eidnara/opencode/shared/data-path";
import { openCodeChildEnv } from "../src/opencode-runner/spawn";
import { RustTestHarness } from "../src/rust-harness";
import { buildDirectHostFixture, HermeticHostStack } from "../src/rust-runner/hermetic-host";

const prereqs = RustTestHarness.detectPrereqs();

/** Far more than a start of OpenCode and each bound of an instance's end take. */
const ENDS_WITHIN_MS = 60_000;

describe.skipIf(!prereqs.ok)("a session deleted at a shell", () => {
    let h: RustTestHarness<HermeticHostStack>;

    /** `opencode session delete` of the installed OpenCode with the built plugin, and the plugin's log of that process. */
    function deleteAtShell(sessionId: string): string {
        const logPath = join(h.env.cacheDir, `${sessionId}.log`);
        const { exitCode, stdout, stderr } = Bun.spawnSync(
            ["opencode", "session", "delete", sessionId],
            {
                cwd: h.env.workdir,
                env: openCodeChildEnv(h.env, {
                    fixtureKey: true,
                    extraEnv: {
                        EIDNARA_LOG_PATH: logPath,
                        EIDNARA_LOG_LEVEL: "info",
                        // OpenCode reads its project directory from `PWD` ahead of its own.
                        PWD: h.env.workdir,
                        // Without a network OpenCode installs its plugin package anew at each start, and a process that
                        // ends meanwhile leaves the lock of that for a minute. So each command has locks of its own.
                        XDG_STATE_HOME: join(h.env.cacheDir, `${sessionId}.state`),
                    },
                }),
                timeout: ENDS_WITHIN_MS,
                killSignal: "SIGKILL",
            },
        );
        expect(exitCode, `${stdout}\n${stderr}`).toBe(0);
        return readFileSync(logPath, "utf8");
    }

    /** The files of the deletions that the plugin has noted and that no daemon has confirmed. */
    function noteFiles(): string[] {
        const directory = join(storageSubtreePath(h.env.dataDir), "deletions");
        return existsSync(directory)
            ? readdirSync(directory).map((name) => join(directory, name))
            : [];
    }

    function notesOf(session: string): { sessionId: string; notedAt: number }[] {
        return noteFiles()
            .map((file) => JSON.parse(readFileSync(file, "utf8")))
            .filter(({ sessionId }) => sessionId === session);
    }

    /** Runs one turn of the next OpenCode, which sends what is noted, and waits until no note is left. */
    async function sendByTheNext(): Promise<void> {
        await h.restart();
        try {
            await h.sendPrompt(await h.createSession(), "Say that you are done.");
            await h.waitFor(() => noteFiles().length === 0, { label: "no deletion is noted" });
        } finally {
            await h.opencode.kill();
        }
    }

    /** How many rows of the session the daemon's own answer to its deletion counts. */
    async function rowsDeleted(sessionId: string): Promise<unknown> {
        const answer = await h.host.contextRequest(
            { project_root: h.env.workdir, harness: "opencode", session: sessionId },
            { method: "session.delete", session_id: sessionId },
        );
        return answer.deleted_rows;
    }

    /** Sessions with one turn each, of an OpenCode that has ended. */
    let sessions: { deleted: string[]; kept: string; unanswered: string };

    beforeAll(async () => {
        h = await RustTestHarness.createWithHost({}, async (env) =>
            HermeticHostStack.start({
                dataDir: env.dataDir,
                fixtureBin: await buildDirectHostFixture(),
                startTimeoutMs: 120_000,
            }),
        );
        const session = async () => {
            const id = await h.createSession();
            await h.sendPrompt(id, "Say that you are done.");
            return id;
        };
        sessions = {
            deleted: [await session(), await session(), await session()],
            kept: await session(),
            unanswered: await session(),
        };
        await h.opencode.kill();
    }, 600_000);

    afterAll(async () => {
        await h?.dispose();
    });

    it("has no row in the store and no note once the command has ended", async () => {
        // The plugin's end waits two seconds of real time for the daemon, which a busy machine can use up with no defect,
        // and the test changes no bound of the product. So the case is made up to three times, each with a session of its
        // own, and the first attempt that leaves no note and no row passes it.
        const attempts: { notes: unknown[]; rows: unknown }[] = [];
        for (const session of sessions.deleted) {
            const { row_version } = await h.host.primaryStatus(
                session,
                h.env.workdir,
                "session.status",
            );
            expect(row_version).toBeGreaterThan(0);
            deleteAtShell(session);
            const attempt = { notes: notesOf(session), rows: await rowsDeleted(session) };
            attempts.push(attempt);
            if (attempt.notes.length === 0 && attempt.rows === 0) break;
        }
        expect(attempts.at(-1), JSON.stringify(attempts)).toEqual({ notes: [], rows: 0 });
        // The control: the same question finds the rows of a session that nobody has deleted.
        expect(await rowsDeleted(sessions.kept)).toBeGreaterThan(0);
    }, 240_000);

    it("leaves its note where the daemon does not answer, and the command ends all the same and the next OpenCode deletes it", async () => {
        await h.host.pauseHost();
        let log: string;
        try {
            log = deleteAtShell(sessions.unanswered);
        } finally {
            await h.host.resumeHost();
        }
        const noted = notesOf(sessions.unanswered);
        expect(noted).toHaveLength(1);
        // OpenCode ends the plugin's instance behind the event that notes the deletion, so that end can wait for it.
        const disposal = log.split("\n").find((line) => line.includes("instance disposed"));
        const disposedAt = Date.parse(/^\[(\S+)\]/.exec(disposal ?? "")?.[1] ?? "");
        expect(disposedAt).toBeGreaterThanOrEqual(noted[0]?.notedAt ?? Number.NaN);
        await sendByTheNext();
        expect(await rowsDeleted(sessions.unanswered)).toBe(0);
    }, 240_000);
});
