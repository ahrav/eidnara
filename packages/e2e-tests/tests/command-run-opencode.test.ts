import { afterAll, beforeAll, describe, expect, it } from "bun:test";
import { spawn } from "node:child_process";
import { createdId } from "../src/memory-tool-results";
import { openCodeChildEnv, stopChild } from "../src/opencode-runner/spawn";
import { RustTestHarness } from "../src/rust-harness";
import { buildDirectHostFixture, HermeticHostStack } from "../src/rust-runner/hermetic-host";
import { runScriptedToolCall } from "../src/scripted-tool-call";

const prereqs = RustTestHarness.detectPrereqs();

/** Far more than a start of OpenCode and one answer of the daemon take. */
const ENDS_WITHIN_MS = 60_000;
/** A process that the run left behind can hold its pipes open, so their end is not waited for without a bound. */
const CLOSES_WITHIN_MS = 5_000;
/** The limit of a test with this many runs: what each may take, and a minute for the tool call and the rows ahead of them. */
const withinRuns = (runs: number) => runs * (ENDS_WITHIN_MS + CLOSES_WITHIN_MS) + 60_000;

describe.skipIf(!prereqs.ok)("a command of Eidnara in a script", () => {
    let h: RustTestHarness<HermeticHostStack>;

    /** One `opencode run --command` of the installed OpenCode with the built plugin; `ended` says that it exited by itself. */
    async function runCommand(command: string, ...options: string[]) {
        const child = spawn("opencode", ["run", "--command", command, ...options], {
            cwd: h.env.workdir,
            env: openCodeChildEnv(h.env, {
                fixtureKey: true,
                // OpenCode's `run` reads its project directory from `PWD` ahead of its own.
                extraEnv: { EIDNARA_LOG_PATH: h.logPath, PWD: h.env.workdir },
            }),
            stdio: ["ignore", "pipe", "pipe"],
        });
        const output = { stdout: "", stderr: "" };
        for (const name of ["stdout", "stderr"] as const) {
            child[name].on("data", (chunk) => {
                output[name] += String(chunk);
            });
        }
        const exited = new Promise<boolean>((resolve) => {
            child.once("exit", () => resolve(true));
            child.once("error", (error) => {
                output.stderr += String(error);
                resolve(false);
            });
        });
        const closed = new Promise<void>((resolve) => child.once("close", () => resolve()));
        const ended = await Promise.race([exited, Bun.sleep(ENDS_WITHIN_MS).then(() => false)]);
        const status = child.exitCode;
        await stopChild(child);
        // The last of the output can come behind the exit.
        await Promise.race([closed, Bun.sleep(CLOSES_WITHIN_MS)]);
        child.stdout.destroy();
        child.stderr.destroy();
        const { stdout, stderr } = output;
        expect({ ended, status }, `${stdout}\n${stderr}`).toEqual({ ended: true, status: 1 });
        // The daemon answers each command, so the main model receives zero requests.
        expect(h.mainRequests()).toEqual([]);
        return { stdout, stderr: Bun.stripANSI(stderr) };
    }

    beforeAll(async () => {
        h = await RustTestHarness.createWithHost(
            {
                mockDefault: { text: "Done." },
                // With a summarizer model the compaction is on, and `/eidnara-flush` asks the daemon.
                eidnaraConfig: { history_summarizer: { model: "fixture/deterministic" } },
            },
            async (env) =>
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

    // `opencode run` waits for its session to become idle, and a session that sends nothing never does. The
    // text of a failed request ends the run, and OpenCode exits with 1 behind it, whatever the text says.
    it.each([
        ["eidnara-status", /^Error: Eidnara Status\n\n### Module Cache\n- Usage: /m],
        [
            "eidnara-flush",
            /^Error: Eidnara Flush: (?:Done\n\nFlushed: |Nothing Pending\n\nNo pending operations )/m,
        ],
        ["eidnara-memory-mark", /^Error: Eidnara Memory\n\n\S/m],
    ])(
        "%s prints its answer and ends",
        async (command, answer) => {
            const { stderr } = await runCommand(command);
            expect(stderr).toMatch(answer);
        },
        90_000,
    );

    it("a command prints its answer in the error field of a JSON line and ends", async () => {
        const { stdout } = await runCommand("eidnara-status", "--format", "json");
        const events = stdout
            .split("\n")
            .filter((line) => line.startsWith("{"))
            .map((line) => JSON.parse(line) as { type?: string; error?: unknown });
        const errors = events.filter(({ type }) => type === "error").map(({ error }) => error);
        expect(errors).toEqual([
            expect.stringMatching(/^Eidnara Status\n\n### Module Cache\n- Usage: /),
        ]);
    }, 90_000);

    it(
        "the list takes a page in the form of its footer, and `--all` behind the two hyphens",
        async () => {
            const { resultText } = await runScriptedToolCall(h, await h.createSession(), {
                tool: "eidnara_memory",
                input: { action: "create", content: "Spaces indent.", category: "PROJECT_RULES" },
                prompt: "Record this convention.",
            });
            const anchor = createdId(resultText);
            h.resetMock();
            const number = "55007731";
            const seeded = ["c", "d", "e", "f"].map((digit) => `mem_${digit.repeat(32)}`);
            for (const id of seeded)
                await h.host.memorySeed(anchor, id, "PROJECT_RULES", `${id}: ${number}.`);
            const list = async (...words: string[]) =>
                (await runCommand("eidnara-memory-mark", "--", "list", ...words)).stderr;
            const idsOf = (text: string) =>
                [...text.matchAll(/^- (\S+)$/gm)].map((match) => match[1]);

            const first = await list();
            const next = /^\/eidnara-memory-mark list (0\d+)$/m.exec(first)?.[1] ?? "";
            expect(next, first).toBe("02");
            // README says it of this version alone. A later one can take a bare number behind `--`, and then its sentence goes.
            const version = Bun.spawnSync(["opencode", "--version"], {
                env: openCodeChildEnv(h.env, { fixtureKey: true }),
            })
                .stdout.toString()
                .trim();
            for (const words of version === "1.19.6" ? [["2"], ["--all", number]] : [])
                expect(await list(...words)).not.toContain("Eidnara Memory");
            const second = await list(next);
            expect(second).toMatch(/, page 2 of \d+\.\n/);
            const all = idsOf(await list("--all"));
            expect(all).toEqual(expect.arrayContaining([...seeded, anchor]));
            expect(all.slice(0, 6)).toEqual([...idsOf(first), ...idsOf(second)]);
            // A page of two digits passes in the same form.
            expect(await list("010")).toContain("\nNo page 010: there are ");

            const holding = await runCommand("eidnara-memory-mark", "list", number, "--", "--all");
            expect(idsOf(holding.stderr)).toEqual([...seeded].reverse());
        },
        withinRuns(7),
    );

    it(
        "a mark in the form that its answer gives keeps each flag",
        async () => {
            const { resultText } = await runScriptedToolCall(h, await h.createSession(), {
                tool: "eidnara_memory",
                input: { action: "create", content: "Tabs indent.", category: "PROJECT_RULES" },
                prompt: "Record this convention.",
            });
            const anchor = createdId(resultText);
            h.resetMock();
            const [stale, disputed] = [`mem_${"a".repeat(32)}`, `mem_${"b".repeat(32)}`];
            for (const id of [stale, disputed]) {
                const { visibility } = await h.host.memorySeed(
                    anchor,
                    id,
                    "PROJECT_RULES",
                    `${id}.`,
                );
                expect(visibility).toBe("automatic");
            }
            const mark = async (...words: string[]) =>
                (await runCommand("eidnara-memory-mark", "--", ...words)).stderr;

            const path = `src/lib.rs@${"0".repeat(40)}`;
            for (const [words, change] of [
                [["mark_stale", stale], "active -> stale"],
                [["mark_disputed", disputed, "--path", path], "active -> disputed"],
            ] as const) {
                const asked = await mark(...words);
                expect(asked).toContain("Error: Eidnara Memory: Confirmation Needed\n");
                const run = "opencode run --command eidnara-memory-mark -- ";
                const line = asked.split("\n").find((text) => text.startsWith(run)) ?? "";
                expect(line).toBe(`${run}${words.join(" ")} --yes`);
                const applied = await mark(...line.slice(run.length).split(" "));
                expect(applied).toContain("Error: Eidnara Memory: Applied\n");
                expect(applied).toContain(`Disposition ${change}, by ${words[0]} on ${words[1]}`);
            }
            const unknown = await mark("contradict", stale, "--evidence", "ev-unknown", "--yes");
            expect(unknown).toContain("Error: Eidnara Memory: Preview Refused\n");
            expect(await mark("contradict", stale, "--yes")).toContain("Invalid Arguments");
        },
        withinRuns(6),
    );
});
