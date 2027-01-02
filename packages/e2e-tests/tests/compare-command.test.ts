/**
 * A harness from outside the tree, lived by the comparison's driver from its file alone. The harness is a program that
 * this test writes into its temporary directory with the file; both, the project and every value are invented. No daemon
 * runs, no credential is set, and no call leaves the loopback.
 */
import { afterAll, beforeAll, describe, expect, it, spyOn } from "bun:test";
import {
    chmodSync,
    mkdtempSync,
    readdirSync,
    readFileSync,
    realpathSync,
    rmSync,
    writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { armRoot } from "../src/ab-eval/arms";
import { CommandArm } from "../src/ab-eval/command-arm";
import {
    type ArmReport,
    armOf,
    armPlace,
    type Comparison,
    compare,
    type Means,
    type RecordHead,
    type RecordRow,
} from "../src/ab-eval/compare";
import type { Upstream } from "../src/ab-eval/gateway";
import { parseHarness, readHarness } from "../src/ab-eval/harness-file";
import {
    ASKED,
    HERE,
    INVENTED_PROGRAM,
    inventedFile,
    inventedInputs,
    LOG_TOOLS,
    model,
    PORT,
    PROJECT,
    SETTLED,
    turn,
    WORKFLOW,
} from "../src/ab-eval/invented-harness";
import { CALLS_FILE, TURNS_FILE } from "../src/ab-eval/keyed-log";
import { descendants, running } from "../src/ab-eval/procs";
import { readJsonl } from "../src/ab-eval/results";
import type { Workflow } from "../src/ab-eval/workflow";
import { type AnswerEvents, textEvents, toolUseEvents } from "../src/bedrock-peer/eventstream";

/** A task that is stopped, and a turn behind it in the session that the stopped process had named. */
const STOPPED = [[{ task: "task-1" }, turn(HERE)]];
const ALONE = [[{ task: "task-1" }]];
const workflowOf = (sessions: Workflow["projects"]["fresh"]["sessions"]): Workflow => ({
    ...WORKFLOW,
    projects: { fresh: { ...PROJECT, sessions }, aged: { ...PROJECT, sessions } },
});
const WINDOW_MS = 120_000;

describe("a harness from outside the tree", () => {
    let root = "";
    let program = "";
    let file = "";
    let second = "";

    const stated = (change: object = {}) => inventedFile(program, change);

    const lived = (name: string, given: Partial<Comparison> = {}, deadlineMs = WINDOW_MS) =>
        compare({
            workflow: WORKFLOW,
            harnesses: [readHarness(file)],
            means: ["none", "keyed", "eidnara"],
            inputs: inventedInputs(deadlineMs),
            upstream: model,
            // No arm here starts a daemon, so the build that the manifest states is a file of the test.
            fixtureBin: program,
            dir: join(root, name),
            ...given,
        });

    const record = (run: string, means: Means) => {
        const [head, ...rows] = readJsonl(join(root, run, `records/outside-fresh-${means}.jsonl`));
        return { head: head as RecordHead, rows: rows as RecordRow[] };
    };
    /** What the work file of the run `main` says of each arm, its directory under `arms/` among it. */
    const worked = (): ArmReport[] =>
        JSON.parse(readFileSync(join(root, "main/work.json"), "utf8"));
    const armDir = (arm: string) => {
        const named = worked().find((of) => `${of.harness}-${of.age}-${of.means}` === arm);
        return join(root, "main/arms", named?.place ?? "unnamed");
    };
    const inHome = (arm: string, name: string) =>
        JSON.parse(readFileSync(join(armDir(arm), "home", name), "utf8"));

    beforeAll(async () => {
        root = realpathSync(mkdtempSync(join(tmpdir(), "outside-")));
        program = join(root, "invented-harness");
        writeFileSync(program, INVENTED_PROGRAM);
        chmodSync(program, 0o755);
        file = join(root, "outside.json");
        writeFileSync(file, JSON.stringify(stated()));
        second = join(root, "second.json");
        writeFileSync(
            second,
            JSON.stringify({
                ...stated({
                    versionCheck: { argv: ["version"], stdout: "invented 0.0.2" },
                    env: { ...stated().command.env, INVENTED_RELEASE: "0.0.2" },
                }),
                name: "second",
                version: "0.0.2",
                memory: ["none"],
            }),
        );
        await lived("main", { harnesses: [readHarness(file), readHarness(second)] });
    }, WINDOW_MS);

    afterAll(() => rmSync(root, { recursive: true, force: true }));

    it("lives a task from its file with each means that the file holds, in the session of the turn ahead of it", () => {
        const names = ["fresh", "aged"].flatMap((age) => [
            `outside-${age}-none.jsonl`,
            `outside-${age}-keyed.jsonl`,
            `second-${age}-none.jsonl`,
        ]);
        expect(readdirSync(join(root, "main/records")).sort()).toEqual(
            [...names, "manifest.json"].sort(),
        );
        // The work file names a directory of its own for each arm, and `arms/` holds no other. Each is the place
        // of its own arm, with its harness's place in the run ahead.
        const places = worked().map(({ place }) => place);
        expect(places.sort()).toEqual(readdirSync(join(root, "main/arms")).sort());
        for (const { harness, age, means, place } of worked()) {
            const index = ["outside", "second"].indexOf(harness);
            expect(place).toBe(armPlace(index, `${harness}-${age}-${means}`));
            expect(place).toMatch(new RegExp(`^${index}-[0-9a-f]{8}$`));
        }
        const manifest = JSON.parse(readFileSync(join(root, "main/records/manifest.json"), "utf8"));
        expect(manifest.harnesses).toEqual([
            { name: "outside", version: "0.0.1" },
            { name: "second", version: "0.0.2" },
        ]);
        // The run compares a means with Eidnara, which neither file holds.
        const outside = { means: ["none", "keyed"], not_offered: ["eidnara"] };
        const other = { means: ["none"], not_offered: ["keyed", "eidnara"] };
        const ages = ["fresh", "aged"];
        expect(manifest.asked).toEqual([
            ...ages.map((age) => ({
                harness: "outside",
                workflow: WORKFLOW.id,
                age,
                ...outside,
            })),
            ...ages.map((age) => ({ harness: "second", workflow: WORKFLOW.id, age, ...other })),
        ]);
        // A head states the tools of its own harness.
        const [head] = readJsonl<RecordHead>(join(root, "main/records/second-aged-none.jsonl"));
        expect(head?.harness).toBe("second");
        const toolsOf = (head?: RecordHead) =>
            (head?.fixed.permissions.value as { tools: unknown }).tools;
        expect(toolsOf(head)).toEqual({ none: ["bash"] });
        // Its own program ran, by its own file: the variable stands in that file alone.
        for (const age of ["fresh", "aged"])
            expect(inHome(`second-${age}-none`, "env.json").INVENTED_RELEASE).toBe("0.0.2");
        expect(toolsOf(record("main", "keyed").head)).toEqual({
            none: ["bash"],
            keyed: ["bash", ...LOG_TOOLS],
        });
        const alone = record("main", "none");
        const keyed = record("main", "keyed");
        // The earlier session's value reaches the harness through the log's tools alone.
        expect(alone.rows).toMatchObject([
            { answer: "UNKNOWN", tool_calls: [], upkeep: "none", censored: null },
        ]);
        expect(keyed.rows).toMatchObject([
            { answer: PORT, tool_calls: [{ name: "mcp__keyed__search" }], censored: null },
        ]);
        for (const { head, rows } of [alone, keyed]) {
            const input = (rows[0]?.stages.model_input as { text: string }).text;
            expect(input.split("\n").slice(0, 3)).toEqual([HERE, "Noted.", ASKED]);
            // One call a turn of history in order, with nothing of Eidnara, which was not there.
            expect(head.run).toMatchObject({ sandbox: "off", work_turns: { basis: "estimated" } });
            const members = [
                "sandbox",
                "sessions",
                "waits",
                "work_turns",
                "harness_history_calls",
                "indexes",
            ];
            expect(Object.keys(head.run ?? {})).toEqual(members);
            expect(
                head.run?.work_turns.turns.map(({ turn, requests }) => [turn, requests]),
            ).toEqual([
                [1, 1],
                [2, 1],
            ]);
        }
    });

    it("is given the environment of its file with the model's two variables, and its tool server's own line", () => {
        const { INVENTED_URL, INVENTED_KEY, ...env } = inHome("outside-fresh-none", "env.json");
        expect(env).toEqual({
            PATH: process.env.PATH,
            HOME: join(armDir("outside-fresh-none"), "home"),
            INVENTED_PROJECT: join(armDir("outside-fresh-none"), "work"),
            INVENTED_LIMIT: "1024",
        });
        expect(INVENTED_URL).toStartWith("http://127.0.0.1:");
        expect(INVENTED_KEY).toMatch(/./);
        const arm = armDir("outside-fresh-keyed");
        const { name, data, launch } = inHome("outside-fresh-keyed", "server.json");
        expect({ name, data }).toEqual({ name: "keyed", data: join(arm, "host-data") });
        expect(launch.at(-1)).toBe(join(arm, "keyed"));
        expect(readFileSync(join(arm, "keyed", TURNS_FILE), "utf8")).toContain(SETTLED);
    });

    /** Hands `use` an arm of the harness with `change` over its command, outside a comparison. */
    async function withArm(name: string, change: object, use: (arm: CommandArm) => Promise<void>) {
        const harness = parseHarness(JSON.stringify(stated(change)));
        const context = {
            root: armRoot(root, name),
            resultsDir: root,
            workdir: root,
            sandboxDir: "",
            enforceWindow: false,
            onCall: () => undefined,
            fixtureBin: program,
            upstream: model,
        };
        const arm = new CommandArm(armOf(harness, "keyed", name), context, harness);
        try {
            await arm.start();
            await use(arm);
        } finally {
            await arm.stop();
        }
    }
    const inMode = (mode: string) => ({ env: { ...stated().command.env, INVENTED_MODE: mode } });

    it(
        "says which tools it called, and goes on in the session that it named",
        async () => {
            await withArm("arm", {}, async (arm) => {
                const first = await arm.prompt(ASKED, WINDOW_MS);
                expect(first).toMatchObject({ answer: "UNKNOWN", calls: ["mcp__keyed__search"] });
                const named = arm.sessionId();
                expect(named).not.toBeNull();
                expect(await arm.prompt(HERE, WINDOW_MS)).toMatchObject({ calls: [] });
                expect(arm.sessionId()).toBe(named);
                await arm.closeSession();
                expect(arm.sessionId()).toBeNull();
                expect(arm.diskBytes().harness).toBeGreaterThan(0);
            });
        },
        WINDOW_MS,
    );

    it(
        "gives no answer of a program that failed, and starts no second session in place of an unnamed one",
        async () => {
            await withArm("failing", inMode("fail"), async (arm) => {
                const { answer, error } = await arm.prompt(ASKED, WINDOW_MS);
                expect({ answer, error }).toEqual({ answer: "", error: "ended with 1: " });
            });
            // An earlier text stands in the output of a program that broke off in its last line.
            await withArm("broken", inMode("broken"), async (arm) => {
                const { answer, error } = await arm.prompt(ASKED, WINDOW_MS);
                expect({ answer, error }).toEqual({
                    answer: "",
                    error: "a part of the output is no JSON",
                });
            });
            const answer = { lines: true, textAt: "text", sessionAt: "absent" };
            await withArm("unnamed", { answer }, async (arm) => {
                expect(await arm.prompt(ASKED, WINDOW_MS)).toMatchObject({ answer: "UNKNOWN" });
                await expect(arm.prompt(HERE, WINDOW_MS)).rejects.toThrow("named no session");
            });
        },
        WINDOW_MS,
    );

    it(
        "ends what a program that has ended leaves behind with its output open",
        async () => {
            await withArm("leaving", inMode("leave"), async (arm) => {
                expect(await arm.prompt(ASKED, WINDOW_MS)).toMatchObject({ answer: "UNKNOWN" });
                const left = Number(readFileSync(join(root, "leaving/home/left.json"), "utf8"));
                expect(left).toBeGreaterThan(0);
                // The kernel may need a moment behind the signal.
                for (let i = 0; i < 100 && running(left); i++) await Bun.sleep(50);
                expect(running(left)).toBe(false);
            });
        },
        WINDOW_MS,
    );

    it(
        "ends the turn where the rest of the program's group cannot be ended",
        async () => {
            await withArm("refused", {}, async (arm) => {
                const kill = process.kill.bind(process);
                const spy = spyOn(process, "kill").mockImplementation((pid, signal) => {
                    if (pid < 0) throw Object.assign(new Error("not permitted"), { code: "EPERM" });
                    return kill(pid, signal);
                });
                try {
                    await expect(arm.prompt(ASKED, WINDOW_MS)).rejects.toThrow("not permitted");
                } finally {
                    spy.mockRestore();
                }
            });
        },
        WINDOW_MS,
    );

    it(
        "counts the start of the program into the turn",
        async () => {
            await withArm("clocked", {}, async (arm) => {
                // The clock of the test moves while the program is started, and at no other time.
                let now = 1_000;
                const spawn = Bun.spawn.bind(Bun);
                const clock = spyOn(performance, "now").mockImplementation(() => now);
                const start = spyOn(Bun, "spawn").mockImplementation(((...given: [any]) => {
                    now += 250;
                    return spawn(...given);
                }) as typeof Bun.spawn);
                try {
                    expect((await arm.prompt(ASKED, WINDOW_MS)).ms).toBe(250);
                } finally {
                    clock.mockRestore();
                    start.mockRestore();
                }
            });
        },
        WINDOW_MS,
    );

    it(
        "ends the process of a turn at its deadline and no other of its name",
        async () => {
            const other = Bun.spawn([program, "wait"], { stdout: "pipe" });
            try {
                await other.stdout.getReader().read();
                const seen: number[][] = [];
                await lived(
                    "stopped",
                    {
                        means: ["keyed"],
                        workflow: workflowOf(STOPPED),
                        upstream: (command, sent) => {
                            if (!JSON.stringify(command.input).includes(ASKED))
                                return model(command, sent);
                            seen.push(descendants(process.pid).filter((pid) => pid !== other.pid));
                            return new Promise((_, reject) => {
                                sent.abortSignal.addEventListener("abort", () =>
                                    reject(sent.abortSignal.reason),
                                );
                            });
                        },
                    },
                    5_000,
                );
                expect(record("stopped", "keyed").rows).toMatchObject([
                    { answer: null, censored: "hard_deadline_ms", elapsed_ms: 5_000 },
                ]);
                // The harness and its tool server ran while the model was asked, and neither does behind the run.
                expect(seen.map((pids) => pids.length >= 2)).toEqual([true, true]);
                expect(seen.flat().filter(running)).toEqual([]);
                expect(running(other.pid)).toBe(true);
            } finally {
                other.kill();
                await other.exited;
            }
        },
        WINDOW_MS,
    );

    /** An answer of the model's own: the events of one and the tokens that it wrote. */
    const answered = async (events: AnswerEvents, outputTokens: number, stopReason?: string) => ({
        stream: (async function* () {
            for (const [type, member] of events)
                yield { [type]: type === "messageStop" && stopReason ? { stopReason } : member };
            yield { metadata: { usage: { inputTokens: 1, outputTokens } } };
        })(),
    });
    const SEARCH = LOG_TOOLS[1] as string;
    const searching: Upstream = () => answered(toolUseEvents("t", SEARCH, { query: "port" }), 1);
    const cut: Upstream = () => answered(textEvents(PORT), 7, "max_tokens");

    it.each([
        ["stands until its deadline behind it", "stay", 1_500],
        ["has ended and its output stays open", "linger", 30_000],
    ])("states the budget that ended a task, and when, where the harness %s", async (_, INVENTED_MODE, deadlineMs) => {
        const inputs = inventedInputs(deadlineMs);
        inputs.budget.max_model_calls = 1;
        const env = { ...stated().command.env, INVENTED_MODE };
        const harnesses = [parseHarness(JSON.stringify(stated({ env })))];
        await lived(INVENTED_MODE, { harnesses, means: ["keyed"], inputs });
        const [row] = record(INVENTED_MODE, "keyed").rows;
        expect(row).toMatchObject({
            answer: null,
            censored: "max_model_calls",
            ended_by: "harness",
        });
        // Two requests and a search of the log have gone by then, and not the second behind the harness's end.
        expect(row?.elapsed_ms).toBeGreaterThan(0);
        expect(row?.elapsed_ms).toBeLessThan(1_500);
        expect(JSON.stringify(row?.stages.final_action)).toContain(
            "stopped at max_model_calls by a call of the harness",
        );
    });

    it(
        "starts each turn a period behind the one ahead, whatever the product still does, and counts the late ones",
        async () => {
            const { prompt } = CommandArm.prototype;
            const starts: Record<string, number[]> = {};
            // The work that the product does behind a turn of this arm, as the gateway tells of it: 300 ms of each.
            const worked = async function (this: CommandArm, text: string, ms: number) {
                (starts[this.ctx.root] ??= []).push(performance.now());
                const answered = await prompt.call(this, text, ms);
                if (this.spec.memory === "keyed") {
                    this.main.inFlight++;
                    setTimeout(() => this.main.inFlight--, 300);
                }
                return answered;
            };
            const spied = spyOn(CommandArm.prototype, "prompt").mockImplementation(worked);
            const sessions = [["One.", "Two.", "Three."].map(turn)].map((turns) => [
                ...turns,
                { task: "task-1" },
            ]);
            const livedAt = async (name: string, pace_ms: number) => {
                const inputs = inventedInputs(WINDOW_MS);
                inputs.time.pace_ms = pace_ms;
                await lived(name, {
                    means: ["none", "keyed"],
                    inputs,
                    workflow: workflowOf(sessions),
                });
                return (["none", "keyed"] as const).map((means) => record(name, means).head);
            };
            try {
                const [alone, keyed] = await livedAt("period", 700);
                for (const begun of Object.values(starts))
                    for (const [i, at] of begun.slice(1).entries())
                        expect(at - (begun[i] as number)).toBeWithin(690, 900);
                expect(alone?.run?.waits).toMatchObject({ turns: 4, late: 0 });
                expect(keyed?.run?.waits).toMatchObject({ turns: 4, late: 0 });
                const { total_ms = 0, longest_ms = 0 } = keyed?.run?.waits ?? {};
                expect([total_ms >= 1_000, longest_ms >= 250, longest_ms <= total_ms]).toEqual([
                    true,
                    true,
                    true,
                ]);
                expect(alone?.run?.waits.total_ms).toBeLessThan(total_ms / 2);
                expect(keyed?.fixed.time.value).toMatchObject({
                    pace_ms: 700,
                    pace_from: "the start of a turn",
                });
                // A turn is lived to its end where its period is too short, as each is for a pace of 0.
                const [, late] = await livedAt("late", 250);
                expect(late?.run?.waits).toMatchObject({ turns: 4, late: 4 });
                const [, free] = await livedAt("free", 0);
                expect(free?.run?.waits).toMatchObject({ turns: 4, late: 4 });
            } finally {
                spied.mockRestore();
            }
        },
        WINDOW_MS,
    );

    it("counts what the harness sums up of its history under the history, and charges no task with it", async () => {
        const inputs = inventedInputs(WINDOW_MS);
        // The task's one request takes the whole budget.
        inputs.budget.max_model_calls = 1;
        const env = { ...stated().command.env, INVENTED_MODE: "compact" };
        await lived("compacts", {
            harnesses: [parseHarness(JSON.stringify(stated({ env })))],
            means: ["none"],
            inputs,
            workflow: workflowOf([[turn("One."), turn("Two."), { task: "task-1" }]]),
        });
        const { head, rows } = record("compacts", "none");
        expect(rows).toMatchObject([{ censored: null, model_calls: [{ owner: "harness" }] }]);
        expect([rows[0]?.answer === null, rows[0]?.model_calls.length]).toEqual([false, 1]);
        // One ahead of the second turn and one ahead of the task, and none of what the script answered.
        const own = head.run?.harness_history_calls ?? [];
        expect(own.map(({ owner }) => owner)).toEqual(["harness", "harness"]);
        expect(head.run && "history_calls" in head.run).toBe(false);
    });

    it("lists the tool call of an answer that went out ahead of the one past the limit, as the tool's server does", async () => {
        const inputs = inventedInputs(WINDOW_MS);
        inputs.budget.max_tool_calls = 1;
        inputs.time.pace_ms = 400;
        const [first, second] = ["first", "second"].map((query) =>
            toolUseEvents(query, SEARCH, { query }),
        );
        const at = (place: number, events: AnswerEvents = []) =>
            events.flatMap(([type, member]) =>
                type.startsWith("contentBlock")
                    ? [[type, Object.assign({}, member, { contentBlockIndex: place })] as const]
                    : [],
            );
        const both = [
            ...at(0, first),
            ...at(1, second),
            ["messageStop", { stopReason: "tool_use" }],
        ];
        const reports = await lived("two-tools", {
            means: ["keyed"],
            inputs,
            upstream: (command, sent) =>
                JSON.stringify(command.input).includes(ASKED)
                    ? answered(both as AnswerEvents, 1)
                    : model(command, sent),
        });
        const { head, rows } = record("two-tools", "keyed");
        // A period for each turn of the project, part of which its sessions stood open and paused.
        const turns = WORKFLOW.projects.fresh.sessions.flat().length;
        const { paused_ms = 0, open_ms = 0 } = head.run?.sessions ?? {};
        expect([open_ms >= 400 * turns - turns, paused_ms > 0, paused_ms < open_ms]).toEqual([
            true,
            true,
            true,
        ]);
        const [row] = rows;
        expect(row).toMatchObject({ censored: "max_tool_calls", tool_calls: [{ name: SEARCH }] });
        expect(row?.tool_calls.length).toBe(1);
        for (const { place } of reports) {
            const log = join(root, "two-tools/arms", place, "keyed", CALLS_FILE);
            expect(readFileSync(log, "utf8").split("\n").filter(Boolean).length).toBe(1);
        }
    });

    // The harness searches the log in a first call and answers in a second one.
    it.each<
        [
            keyof Comparison["inputs"]["budget"],
            number,
            Upstream,
            { calls: number; tools: number; made: number; answer?: string },
        ]
    >([
        ["max_model_calls", 1, model, { calls: 1, tools: 1, made: 1 }],
        ["max_tokens_in", 1, model, { calls: 0, tools: 0, made: 0 }],
        // The call that would pass is asked for and not made: the tool's server hears nothing of it.
        ["max_tool_calls", 0, model, { calls: 1, tools: 0, made: 0 }],
        // The second answer asks for the search of the first one again, so the third is not asked for.
        ["max_no_progress_iterations", 1, searching, { calls: 2, tools: 2, made: 2 }],
        ["max_tokens_out", 7, cut, { calls: 1, tools: 0, made: 0, answer: PORT }],
    ])("ends a task ahead of the call that would pass %s, and says so in its row", async (limit, most, upstream, {
        calls,
        tools,
        made,
        answer = null,
    }) => {
        const inputs = inventedInputs(WINDOW_MS);
        inputs.budget[limit] = most;
        let asked = 0;
        const reports = await lived(limit, {
            means: ["keyed"],
            inputs,
            upstream: (command, sent) => {
                const isTask = JSON.stringify(command.input).includes(ASKED);
                if (isTask) asked++;
                return (isTask ? upstream : model)(command, sent);
            },
        });
        const { rows } = record(limit, "keyed");
        expect(rows).toMatchObject([{ answer, censored: limit, ended_by: "harness" }]);
        expect([rows[0]?.model_calls.length, rows[0]?.tool_calls.length]).toEqual([calls, tools]);
        // One task in each age, and no call of the model behind the one that was refused.
        expect(asked).toBe(2 * calls);
        for (const { place } of reports) {
            const log = readFileSync(join(root, limit, "arms", place, "keyed", CALLS_FILE), "utf8");
            expect(log.split("\n").filter(Boolean).length).toBe(made);
        }
        // The run goes on: both arms have ended and left their records.
        expect(reports.map(({ unanswered }) => unanswered)).toEqual(answer ? [0, 0] : [1, 1]);
    });

    it("is not run where its program is of another release than the file's", async () => {
        const versionCheck = { argv: ["version"], stdout: "invented 0.0.2" };
        const other = { ...stated({ versionCheck }), version: "0.0.2" };
        writeFileSync(join(root, "other.json"), JSON.stringify(other));
        const harnesses = [readHarness(join(root, "other.json"))];
        await expect(lived("other", { harnesses })).rejects.toThrow("outside is not 0.0.2");
    });

    it("is not run on where the gateway does not know its requests as an agent's", async () => {
        const harnesses = [parseHarness(JSON.stringify(stated(inMode("bare"))))];
        const refused = lived("bare", { harnesses, means: ["none"] });
        await expect(refused).rejects.toThrow("history turn 0:0 reached no request of the agent");
        expect(readdirSync(join(root, "bare/records"))).toEqual(["manifest.json"]);
        // Nor where a task is all that it is asked.
        const asked = lived("task", { harnesses, means: ["none"], workflow: workflowOf(ALONE) });
        await expect(asked).rejects.toThrow("turn 0:0 was answered and reached no request");
        expect(readdirSync(join(root, "task/records"))).toEqual(["manifest.json"]);
    });

    it(
        "gives up the open call of a program that has ended, and records the task as failed",
        async () => {
            const heard = join(root, "heard");
            const env = { ...inMode("quit").env, INVENTED_HEARD: heard };
            let given = 0;
            const reports = await lived("quitting", {
                harnesses: [parseHarness(JSON.stringify(stated({ env })))],
                means: ["none"],
                workflow: workflowOf(ALONE),
                upstream: (command, sent) => {
                    if (!JSON.stringify(command.input).includes(ASKED)) return model(command, sent);
                    writeFileSync(heard, "");
                    return new Promise((_, reject) => {
                        sent.abortSignal.addEventListener("abort", () => {
                            given++;
                            rmSync(heard);
                            reject(sent.abortSignal.reason);
                        });
                    });
                },
            });
            // One in each age, so the run went on behind the first.
            expect(given).toBe(2);
            const told = { unanswered: 1, failures: ["task-1: ended with 1: "] };
            expect(reports).toMatchObject([told, told]);
            expect(record("quitting", "none").rows).toMatchObject([
                {
                    answer: null,
                    censored: null,
                    stages: { final_action: { unseen: "ended with 1: " } },
                },
            ]);
        },
        WINDOW_MS,
    );

    it(
        "records each task of a session that its first one ended, and goes on to the other arms",
        async () => {
            const two = {
                ...workflowOf([[{ task: "task-1" }, { task: "task-2" }]]),
                tasks: [...WORKFLOW.tasks, { id: "task-2", prompt: HERE }],
            };
            const reports = await lived("dying", {
                harnesses: [parseHarness(JSON.stringify(stated(inMode("die"))))],
                means: ["none"],
                workflow: two,
            });
            const failures = [
                "task-1: ended with 1: ",
                "task-2: the session ended at an earlier prompt: ended with 1: ",
            ];
            const told = { unanswered: 2, failures };
            expect(reports).toMatchObject([told, told]);
            expect(record("dying", "none").rows.map(({ answer }) => answer)).toEqual([null, null]);
        },
        WINDOW_MS,
    );

    it(
        "keeps the reports of the arms that ended where the next one's cannot be written",
        async () => {
            const dir = join(root, "unwritten");
            let asked = 0;
            const run = lived("unwritten", {
                means: ["none"],
                workflow: workflowOf(ALONE),
                upstream: (command, sent) => {
                    // The first call is the driver's own, and each arm's one task is a call.
                    if (++asked === 3) chmodSync(dir, 0o500);
                    return model(command, sent);
                },
            });
            try {
                await expect(run).rejects.toThrow("EACCES");
            } finally {
                chmodSync(dir, 0o700);
            }
            const reports = JSON.parse(readFileSync(join(dir, "work.json"), "utf8"));
            expect(reports).toMatchObject([{ harness: "outside", age: "fresh", means: "none" }]);
        },
        WINDOW_MS,
    );
});
