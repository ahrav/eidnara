/**
 * Outside seat h422 (use, ergonomics; statement O5.1): the project's line in `eidnara projects` once the person has
 * deleted the OpenCode session in which the agent wrote a note. The README says what stays behind a session's
 * delete: the memories. The operator's command names a project by its path "where the store keeps one", and the
 * store keeps a path with a session's stored state alone. It stands on the seat's own branch and belongs to no pull
 * request.
 *
 * Real OpenCode with the suite's mock provider; `opencode session delete` at a shell, as `shell-delete-opencode`
 * runs it; `eidnara projects` from a process of its own with the daemon's data home.
 */

import { afterAll, beforeAll, describe, expect, it } from "bun:test";
import { spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import { appendFileSync, mkdirSync } from "node:fs";
import { join, resolve } from "node:path";
import { openCodeChildEnv } from "../src/opencode-runner/spawn";
import { RustTestHarness } from "../src/rust-harness";
import { buildDirectHostFixture, HermeticHostStack } from "../src/rust-runner/hermetic-host";
import { runScriptedToolCall } from "../src/scripted-tool-call";

const prereqs = RustTestHarness.detectPrereqs();
const CLI = resolve(import.meta.dir, "../../cli/dist/index.js");

describe.skipIf(!prereqs.ok)("a project whose one OpenCode session the person deleted", () => {
    let h: RustTestHarness<HermeticHostStack>;

    const note = (line: string) => {
        if (process.env.H422_RECORD) appendFileSync(process.env.H422_RECORD, `${line}\n`);
    };

    /** `eidnara projects` from a process of its own with the daemon's data home: its lines on standard output. */
    function projects(label: string): string[] {
        const run = spawnSync(process.execPath, [CLI, "projects"], {
            env: {
                PATH: process.env.PATH ?? "",
                HOME: h.env.cacheDir,
                XDG_DATA_HOME: h.env.dataDir,
            },
            encoding: "utf8",
        });
        note(`## ${label}\n$ eidnara projects\n${run.stdout}${run.stderr}[status ${run.status}]`);
        expect(run.status, run.stderr).toBe(0);
        return run.stdout.trim().split("\n");
    }

    /** `opencode session delete` of the installed OpenCode with the built plugin. */
    function deleteAtShell(sessionId: string): void {
        const { exitCode, stdout, stderr } = Bun.spawnSync(
            ["opencode", "session", "delete", sessionId],
            {
                cwd: h.env.workdir,
                env: openCodeChildEnv(h.env, {
                    fixtureKey: true,
                    extraEnv: {
                        PWD: h.env.workdir,
                        XDG_STATE_HOME: join(h.env.cacheDir, `${sessionId}.state`),
                    },
                }),
                timeout: 60_000,
                killSignal: "SIGKILL",
            },
        );
        note(`$ opencode session delete ${sessionId}\n${stdout}${stderr}[status ${exitCode}]`);
        expect(exitCode, `${stdout}\n${stderr}`).toBe(0);
    }

    beforeAll(async () => {
        h = await RustTestHarness.createWithHost({ mockDefault: { text: "Done." } }, async (env) =>
            HermeticHostStack.start({
                dataDir: env.dataDir,
                fixtureBin: await buildDirectHostFixture(),
                startTimeoutMs: 120_000,
            }),
        );
    }, 600_000);

    afterAll(async () => {
        await h?.dispose();
    });

    it("still shows a project whose one note the agent archived, behind the delete of its session", async () => {
        // A directory of its own, so that the other test's project is another one.
        const root = join(h.env.workdir, "archived");
        mkdirSync(root, { recursive: true });
        const session = await h.createSession(root);
        const created = await runScriptedToolCall(h, session, {
            tool: "eidnara_memory",
            input: {
                action: "create",
                content: "The numbatcherry gateway is reached through jump-3.",
                category: "CONFIG_VALUES",
            },
            prompt: "Use the memory tool.",
        });
        const id = /"objectId":"(mem_[0-9a-f]{32})"/.exec(created.resultText)?.[1] ?? "";
        expect(id).toMatch(/^mem_/);
        h.resetMock();
        const archived = await runScriptedToolCall(h, session, {
            tool: "eidnara_memory",
            input: { action: "archive", objectId: id, reason: "wrong" },
            prompt: "Use the memory tool again.",
        });
        note(`OpenCode, eidnara_memory archive ${id}\n  answer: ${archived.resultText}`);
        expect(archived.resultText).toContain("Its text stays stored until the user erases it.");
        const before = projects("behind the agent's archive");
        expect(before.some((line) => line.startsWith(`${root}  `))).toBe(true);

        await h.opencode.kill();
        try {
            deleteAtShell(session);
            await h.waitFor(
                async () => {
                    const answer = await h.host.contextRequest(
                        { project_root: root, harness: "opencode", session },
                        { method: "session.delete", session_id: session },
                    );
                    return answer.deleted_rows === 0;
                },
                { label: "the daemon holds no row of the session" },
            );
            const behind = projects("behind the delete of the archived note's session");
            // The archived note's text stays in the store until an erase, so the data root still holds something of
            // the project: a line of the list says so, by the project's path or by the digest of that path.
            const digest = createHash("sha256").update(root).digest("hex");
            const line = behind.find(
                (text) => text.startsWith(`${root}  `) || text.startsWith(`project:${digest}  `),
            );
            expect(line, behind.join("\n")).toBeDefined();
        } finally {
            // The next test has an OpenCode of its own to end.
            await h.restart();
        }
    }, 600_000);

    it("keeps the path of the project in the operator's list while the project's memory stands", async () => {
        const root = h.env.workdir;
        const session = await h.createSession();
        const { resultText } = await runScriptedToolCall(h, session, {
            tool: "eidnara_memory",
            input: {
                action: "create",
                content: "The bettongplum runner is restarted with make runner.",
                category: "PROJECT_RULES",
            },
            prompt: "Use the memory tool.",
        });
        note(`OpenCode, eidnara_memory create\n  answer: ${resultText}`);
        expect(resultText).toContain('"outcome":"applied"');
        const before = projects("behind the agent's create");
        expect(before.find((line) => line.startsWith(`${root}  `))).toContain(
            "memories stored: 1 ",
        );

        await h.opencode.kill();
        deleteAtShell(session);
        // The plugin's end waits for the daemon's answer to the delete; the daemon's own read is asked until the session is gone.
        await h.waitFor(
            async () => {
                const answer = await h.host.contextRequest(
                    { project_root: root, harness: "opencode", session },
                    { method: "session.delete", session_id: session },
                );
                return answer.deleted_rows === 0;
            },
            { label: "the daemon holds no row of the session" },
        );
        const behind = projects("behind the session's delete");
        const stored = behind.filter((line) => line.includes("memories stored: 1 "));
        expect(stored, behind.join("\n")).toHaveLength(1);
        // The memory stays, as the README says of a session's delete, and the operator still finds its project by the path.
        expect(stored[0], behind.join("\n")).toStartWith(`${root}  `);
    }, 600_000);
});
