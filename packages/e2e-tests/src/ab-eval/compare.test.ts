import { describe, expect, it } from "bun:test";
import { existsSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import type { Arm } from "./arms";
import {
    armPlace,
    type Comparison,
    checkModel,
    compare,
    fusedOf,
    type Heard,
    livedRun,
    type Means,
    marksOf,
    ownInput,
    type RecordHead,
    type RecordRow,
    recordText,
    shareOut,
    turned,
} from "./compare";
import type { Caller, ConverseBody } from "./gateway";
import { type HarnessFile, readHarness } from "./harness-file";
import type { WorkflowTurn } from "./workflow";

const FIXTURE = resolve(
    import.meta.dir,
    "../../../../crates/eval-core/testdata/compare/run-invented/records.jsonl",
);

const STATED = resolve(FIXTURE, "../../run-invented-stated/records.jsonl");

/** `value` with the members of each of its objects the other way round. */
function reversed(value: unknown): unknown {
    if (value === null || typeof value !== "object") return value;
    if (Array.isArray(value)) return value.map(reversed);
    const members = Object.entries(value).reverse();
    return Object.fromEntries(members.map(([name, member]) => [name, reversed(member)]));
}

describe("recordText", () => {
    it("writes the invented run's record byte for byte from its values, in whatever order they come", () => {
        const text = readFileSync(FIXTURE, "utf8");
        const lines = text.trimEnd().split("\n");
        const [head, ...rows] = lines.map((line) => reversed(JSON.parse(line)));
        expect(JSON.stringify(head)).not.toBe(lines[0] as string);
        expect(recordText(head as RecordHead, rows as RecordRow[])).toBe(text);
    });

    it("writes what an arm lived as the reader's invented run states it", () => {
        const [line] = readFileSync(STATED, "utf8").split("\n");
        const { run, ...head } = JSON.parse(line as string) as RecordHead;
        const text = recordText({ run: reversed(run), ...head } as RecordHead, []);
        expect(text).toBe(`${line}\n`);
        // The same from what the driver holds of an arm behind its last session.
        const turn = (turn: string, requests: number, requestBytes: number, tokens: number) => ({
            ...{ turn, requests, requestBytes, estimatedInputTokens: tokens },
        });
        const told = {
            searchAdmission: { waiting: 0, state: "invented" },
            fusedSearches: [true, false],
            sessions: { count: 2, open_ms: 9_000, paused_ms: 4_000 },
            waits: { late: 1, longest_ms: 500, total_ms: 700, turns: 3 },
            workTurns: [turn("0:0", 2, 2048, 512), turn("1:4", 1, 4096, 1024)],
            marks: [{ task: "task-1", cutAttempts: 1 }],
        };
        const arm = (memory: Means, sandboxDir: string) =>
            ({ spec: { memory }, ctx: { sandboxDir } }) as Pick<Arm, "spec" | "ctx">;
        const cached = { cache_write: 0, cache_read: 0 };
        const call = { elapsed_ms: 40, tokens_out: null, ...cached, tokens_in: 300 };
        const behind = {
            history: [{ ...call, owner: "product" as const }],
            own: [
                {
                    ...{ elapsed_ms: 60, tokens_out: 40, ...cached, tokens_in: 900 },
                    owner: "harness" as const,
                },
            ],
            indexes: [{ stood_ms: 8_000, bytes: 4_096, name: "invented/index" }],
        };
        const lived = livedRun(arm("eidnara", "/invented"), { storedCount: 7, told }, behind);
        expect(recordText({ ...head, run: lived }, [])).toBe(`${line}\n`);
        // An arm that gives none of it leaves the member out: the reader takes no null.
        const unread = { ...told, searchAdmission: null };
        const nothing = { storedCount: undefined, told: unread };
        const bare = livedRun(arm("eidnara_off", ""), nothing, behind);
        const { search_admission: _, stored_memories: __, ...rest } = lived;
        expect(bare).toEqual({ ...rest, sandbox: "off" });
        expect("search_admission" in bare || "stored_memories" in bare).toBe(false);
        expect(livedRun(arm("keyed", ""), nothing, { history: [], own: [], indexes: [] })).toEqual({
            sandbox: "off",
            sessions: told.sessions,
            waits: told.waits,
            work_turns: lived.work_turns,
            harness_history_calls: [],
            indexes: [],
        });
    });

    it("marks a task and a turn of history by what its turn met, with no text of it, and a plain turn by nothing", () => {
        const met = [{}, { cutAttempts: 1 }, { lateEvents: 2 }, { refusedSends: 1, lateEvents: 3 }];
        const marks = met.flatMap((met, i) => {
            const lived = { answer: "An invented answer.", ms: 1, ...met };
            return marksOf(i < 3 ? { task: `task-${i}` } : { turn: "0:3" }, lived);
        });
        expect(JSON.stringify(marks)).toBe(
            '[{"task":"task-1","cutAttempts":1},{"task":"task-2","lateEvents":2},{"turn":"0:3","lateEvents":3,"refusedSends":1}]',
        );
    });

    it("puts a call beside the agent's under the work that it was made for, and not under the turn that was open", () => {
        const call = (turn: string | null, inputTokens: number, madeFor?: string, own?: Caller) =>
            ({
                ...{ turn, role: own ? "main" : "closure", status: 200, ms: 1 },
                caller: own ?? "memory_capture",
                ...{ reported: { inputTokens, outputTokens: 1 }, ...(madeFor && { madeFor }) },
            }) as unknown as Heard;
        const row = (upkeep: unknown) =>
            ({ model_calls: [{ owner: "harness" }], upkeep }) as unknown as RecordRow;
        const index = () => row({ index: { product_calls: 0 } });
        const rows = new Map([
            ["1:0", index()],
            ["1:2", index()],
            ["1:4", row("none")],
        ]);
        const beside = [
            call("0:0", 10),
            call("1:0", 20),
            // Made for the history while a task was open, for a task behind a later turn, and behind no turn.
            call("1:0", 30, "0:0"),
            call("1:3", 40, "1:2"),
            call(null, 50),
            call(null, 60, "1:2"),
            call("1:4", 70),
            // The harness's own: a title of a session's first turn, and compactions of the history and of a task.
            call("0:0", 80, undefined, "title"),
            call("1:0", 90, "0:0", "native_compaction"),
            call("1:3", 100, "1:0", "native_compaction"),
        ];
        const read = (calls: RecordRow["model_calls"]) => calls.map((of) => of.tokens_in);
        const history = shareOut(beside, rows);
        expect(read(history)).toEqual([10, 30, 50, 80, 90]);
        expect(history.map(({ owner }) => owner)).toEqual([
            ...Array(3).fill("product"),
            ...Array(2).fill("harness"),
        ]);
        const told: unknown[] = [...rows.values()].map(({ model_calls, upkeep }) => [
            read(model_calls),
            upkeep,
        ]);
        expect(told).toEqual([
            [[undefined, 20, 100], { index: { product_calls: 1 } }],
            [[undefined, 40, 60], { index: { product_calls: 2 } }],
            [[undefined, 70], "none"],
        ]);
    });

    it("reads as a task's own input nothing of an earlier task's, also in one message with its prompt", () => {
        const PROMPT = "Which port?";
        const result = (text: string) => ({ toolResult: { toolUseId: "t", content: [{ text }] } });
        const call = {
            role: "assistant",
            content: [{ toolUse: { toolUseId: "t", name: "s", input: {} } }],
        };
        const user = (...content: object[]) => ({ role: "user", content });
        const own = (...messages: object[]) =>
            ownInput({ messages } as unknown as ConverseBody, PROMPT) as { text: string };
        // The task ahead was stopped behind its search, and the harness sends the result with the next prompt.
        const joined = [
            user({ text: "Which host?" }),
            call,
            user(result("It is 48213."), { text: PROMPT }),
        ];
        expect(own(...joined).text).not.toContain("48213");
        // Or it sends the prompt of that task ahead of this one, in a block of its own or in the same.
        const ahead = "Is it 48213 or 30111?";
        for (const parts of [[ahead, PROMPT], [`${ahead}\n\n${PROMPT}\nAnswer with the value.`]]) {
            const { text } = own(user(...parts.map((text) => ({ text }))));
            expect([text.includes("48213"), text.includes(PROMPT)]).toEqual([false, true]);
        }
        expect(own(...joined, call, user(result("It is 48213."))).text).toContain("48213");
        expect(own(user({ text: PROMPT }, result("It is 48213."))).text).toContain("48213");
        expect(own(user({ text: "Another prompt." }))).toHaveProperty("unseen");
    });

    it("takes from each search of the product's what its result says of the route", () => {
        const search = (matched: string) => ({
            name: "eidnara_search",
            input: {},
            output: `[1] [memory] score=0.90 id=invented match=${matched}\nAn invented row.`,
        });
        const other = { ...search("fused"), name: "bash" };
        expect(fusedOf([search("fused"), other, search("lexical")])).toEqual([true, false]);
    });

    it("writes the members of a fixed input's value by their names, one of the form's among them", () => {
        const fixed = { time: { value: { b: { tokens_in: 1, age: 2 }, a: 3 }, digest: "d" } };
        expect(recordText({ fixed } as unknown as RecordHead, [])).toBe(
            '{"fixed":{"time":{"digest":"d","value":{"a":3,"b":{"age":2,"tokens_in":1}}}}}\n',
        );
        // Elsewhere a member that the form lacks has no place, and the reader would refuse it.
        expect(() => recordText({ fixed, seed: 7 } as unknown as RecordHead, [])).toThrow("seed");
    });

    it("writes what its reader takes: no half of a surrogate pair, and no line past the limit", () => {
        const head = {} as RecordHead;
        const row = (answer: string) => [{ task: "task-1", answer }] as RecordRow[];
        expect(recordText(head, row("cut \ud83d"))).toBe(
            '{}\n{"task":"task-1","answer":"cut \ufffd"}\n',
        );
        const around = '{"task":"task-1","answer":""}'.length;
        const most = "x".repeat(4 * 1024 * 1024 - around);
        expect(recordText(head, row(most)).length).toBe(4 * 1024 * 1024 + 4);
        expect(() => recordText(head, row(`${most}x`))).toThrow("task-1");
    });
});

const PROJECT = {
    commit_date: "2026-01-02T03:04:05Z",
    files: { "README.md": "" },
    sessions: [[{ task: "task-1" }]],
};
const WORKFLOW: Comparison["workflow"] = {
    invented: true,
    schema: "eval-compare-workflow/v1",
    id: "invented-workflow",
    outcome: { rule: "whole_word", abstain: "UNKNOWN" },
    projects: { fresh: PROJECT, aged: PROJECT },
    tasks: [{ id: "task-1", prompt: "What is the invented port?" }],
};

const RECORD: Comparison["stated"] = {
    kind: "held_out",
    started_at: "2026-01-02T03:04:05Z",
    binaries: [],
    checkout: { commit: "0".repeat(40), clean: true },
};

const HARNESSES = resolve(import.meta.dir, "../../harnesses");
const OPENCODE = readHarness(join(HARNESSES, "opencode.json"));

describe("turned", () => {
    it("turns the tasks that stand side by side about, and moves none across a turn of history", () => {
        const [a, b, c, d] = ["a", "b", "c", "d"].map((task) => ({ task })) as { task: string }[];
        const [one, two] = ["One.", "Two."].map((user) => ({ user, steps: [{ text: "Noted." }] }));
        const order = (...turns: object[]) => turned(turns as WorkflowTurn[]) as object[];
        expect(order(a!, b!, one!, c!, d!)).toEqual([b!, a!, one!, d!, c!]);
        expect(order(one!, two!, a!, two!)).toEqual([one!, two!, a!, two!]);
        expect([order(), order(a!), order(one!)]).toEqual([[], [a!], [one!]]);
    });
});

describe("armPlace", () => {
    // A harness prints its working directory into its requests, so a place of `<age>-<means>` hands the model the name
    // of its row and charges each arm for the length of that name.
    it("names neither the age nor the means of an arm, and is as long for each arm of a harness", () => {
        const names = ["fresh", "aged"].flatMap((age) =>
            ["none", "keyed", "eidnara", "eidnara_off"].map((means) => `opencode-${age}-${means}`),
        );
        const places = names.map((name) => armPlace(0, name));
        expect(new Set(places).size).toBe(8);
        // The bound on `--out` counts on this length.
        expect(new Set(places.map((place) => place.length))).toEqual(new Set([10]));
        expect(places.filter((place) => /fresh|aged|none|keyed|eidnara|off/.test(place))).toEqual(
            [],
        );
    });
});

describe("compare", () => {
    const comparison = (dir: string, upstream: Comparison["upstream"]): Comparison => ({
        workflow: WORKFLOW,
        harnesses: [OPENCODE],
        means: ["none"],
        inputs: {
            time: { pace_ms: 0, session_gap_ms: 0, history_deadline_ms: 9, task_deadline_ms: 9 },
            permissions: {
                tools: { opencode: { none: [] }, "claude-code": { none: [], eidnara: [] } },
            },
            model: { identifier: "invented.model", output_tokens: 1 },
            budget: {
                max_model_calls: 1,
                max_tool_calls: 1,
                max_tokens_in: 1,
                max_tokens_out: 1,
                max_no_progress_iterations: 1,
                context_window_tokens: 1,
            },
        },
        upstream,
        fixtureBin: "/nonexistent/fixture",
        dir,
    });

    it("ends ahead of any arm where the model does not answer, or where a run stands already", async () => {
        const dir = mkdtempSync(join(tmpdir(), "compare-"));
        const answering =
            (...events: object[]) =>
            async () => ({
                stream: (async function* () {
                    yield* events;
                })(),
            });
        try {
            const asked: unknown[] = [];
            const silent = join(dir, "silent");
            const refusing = comparison(silent, async ({ input }) => {
                asked.push(input.modelId);
                throw new Error("no such model");
            });
            await expect(compare(refusing)).rejects.toThrow("no such model");
            expect(asked).toEqual(["invented.model"]);
            // A stream that breaks off is no answer.
            const broken = answering({ messageStart: { role: "assistant" } });
            await expect(compare(comparison(silent, broken))).rejects.toThrow("does not answer");
            // Neither took the directory, so the next run can.
            expect(existsSync(silent)).toBe(false);
            writeFileSync(join(dir, "earlier.txt"), "");
            const stop = { messageStop: { stopReason: "end_turn" } };
            const bare = comparison(silent, answering(stop));
            await expect(compare(bare)).rejects.toThrow("does not answer");
            const usage = { metadata: { usage: {} } };
            // An answer that an exception of the provider's stream broke is none, whatever came behind it.
            const failed = { modelStreamErrorException: { message: "invented" } };
            const broke = comparison(silent, answering(failed, stop, usage));
            await expect(compare(broke)).rejects.toThrow("does not answer");
            const whole = answering(stop, usage);
            await expect(compare(comparison(dir, whole))).rejects.toThrow("an earlier run");
        } finally {
            rmSync(dir, { recursive: true, force: true });
        }
    });

    // A wait that nothing ends would hang the suite in place of failing it.
    const late = (signal: AbortSignal) =>
        Promise.race([
            new Promise((done) => signal.addEventListener("abort", done)),
            Bun.sleep(1_000),
        ]);
    /** Gives `events` and holds the stream open to the abort, at which the provider's client ends it and throws nothing. */
    const holding =
        (...events: object[]): Comparison["upstream"] =>
        async (_, { abortSignal }) => ({
            stream: (async function* () {
                yield* events;
                await late(abortSignal);
            })(),
        });

    it.each<[string, Comparison["upstream"]]>([
        ["its answer began and did not end", holding({ messageStart: { role: "assistant" } })],
        [
            "it does not hear the signal and gives up long behind the deadline",
            () => new Promise((_, reject) => setTimeout(reject, 1_000, new Error("too late"))),
        ],
        [
            "its client gives the call up",
            async (_, { abortSignal }) => {
                await late(abortSignal);
                throw new Error("Request aborted");
            },
        ],
        [
            "its answer began and its stream does not hear the signal",
            async () => ({
                stream: (async function* () {
                    yield { messageStart: { role: "assistant" } };
                    await Bun.sleep(1_000);
                    throw new Error("too late");
                })(),
            }),
        ],
    ])("names the deadline of a model where %s, and ends its call", async (_name, upstream) => {
        let call: AbortSignal | undefined;
        const asked: Comparison["upstream"] = (command, sent) => {
            call = sent.abortSignal;
            return upstream(command, sent);
        };
        await expect(checkModel("invented.model", 20, asked)).rejects.toThrow("timed out");
        expect(call?.aborted).toBe(true);
    });

    it("takes a whole answer, however late its stream closes, and ends its call", async () => {
        let call: AbortSignal | undefined;
        const whole = holding({ messageStop: { stopReason: "end_turn" } }, { metadata: {} });
        await checkModel("invented.model", 20, (command, sent) => {
            call = sent.abortSignal;
            return whole(command, sent);
        });
        expect(call?.aborted).toBe(true);
    });

    it("refuses inputs that no file of a run can state, ahead of asking the model", async () => {
        const asked: unknown[] = [];
        const sound = comparison("/nonexistent/run", async (command) => asked.push(command));
        const { inputs } = sound;
        const tools = readHarness(join(HARNESSES, "claude-code.json"));
        const command = tools.command as NonNullable<HarnessFile["command"]>;
        const otherModel = { ...command.model, api: "an-invented-interface" };
        const outside = { ...PROJECT, files: { "../outside": "" } };
        // Ten harnesses alone and an eleventh with Eidnara.
        const eleven = Array.from({ length: 11 }, (_, at) => ({
            ...OPENCODE,
            name: `h${at}`,
            memory: [at < 10 ? "none" : "eidnara_off"] as Means[],
        }));
        const each = eleven.map(({ name, memory: [kind = "none"] }) => [name, { [kind]: [] }]);
        const crowded = {
            harnesses: eleven,
            means: ["none", "eidnara_off"] as Means[],
            inputs: { ...inputs, permissions: { tools: Object.fromEntries(each) } },
        };
        const refused: [Partial<Comparison>, string][] = [
            [{ means: ["none", "none"] }, "distinct"],
            [{ means: ["../none" as "none"] }, "distinct"],
            [{ inputs: { ...inputs, time: { ...inputs.time, pace_ms: 0.5 } } }, "pace_ms"],
            [{ harnesses: [] }, "one or more"],
            // The data root of an arm with Eidnara stands 26 bytes below the run's directory, and takes 82.
            [
                {
                    dir: `/nonexistent/${"x".repeat(44)}`,
                    means: ["eidnara_off"],
                    inputs: {
                        ...inputs,
                        permissions: { tools: { opencode: { eidnara_off: [] } } },
                    },
                },
                "--out is 57 bytes long, and an arm with Eidnara has room for 56. Nothing was started.",
            ],
            // The arms of the eleventh harness stand at `10-`, a byte further below the run's directory.
            [
                { ...crowded, dir: `/nonexistent/${"x".repeat(43)}` },
                "--out is 56 bytes long, and an arm with Eidnara has room for 55. Nothing was started.",
            ],
            // A caller of the driver makes no run of record without its sandbox or its route.
            [{ sandbox: true, stated: RECORD }, "a run of record has the sandbox"],
            [
                { productionSearchManifest: "/invented", stated: RECORD },
                "and the production search",
            ],
            [{ harnesses: [OPENCODE, { ...OPENCODE, version: "0.0.0" }] }, "distinct names"],
            [{ harnesses: [{ ...OPENCODE, extra: 1 } as HarnessFile] }, "$.extra"],
            [{ harnesses: [{ ...OPENCODE, memory: ["keyed"] }] }, "opencode runs none"],
            [{ means: ["none", "keyed"] }, "no tools of opencode with keyed"],
            [{ harnesses: [tools], means: ["eidnara"] }, "claude-code is given no tool mode"],
            // The standing arm of a plugin's harness would run the plugin under the name of the tool mode.
            [
                { harnesses: [{ ...OPENCODE, eidnara: "tools" }], means: ["eidnara"] },
                "opencode is given no tool mode",
            ],
            [
                { harnesses: [{ ...tools, memory: ["eidnara_off"] }], means: ["eidnara_off"] },
                "claude-code is given no tool mode",
            ],
            // Not the tool mode alone: a program is given no plugin either.
            [
                { harnesses: [{ ...tools, eidnara: "plugin" }], means: ["eidnara"] },
                "claude-code is given no tool mode",
            ],
            [
                {
                    harnesses: [{ ...tools, command: { ...command, model: otherModel } }],
                    means: ["none"],
                },
                "another interface than bedrock-converse-stream,anthropic-messages",
            ],
            [{ workflow: { ...WORKFLOW, projects: { fresh: outside, aged: PROJECT } } }, "outside"],
        ];
        for (const [change, named] of refused)
            await expect(compare({ ...sound, ...change })).rejects.toThrow(named);
        expect(asked).toEqual([]);
        // A directory of 56 bytes has room for each arm, so the model is asked.
        const longest = {
            dir: `/nonexistent/${"x".repeat(43)}`,
            means: ["eidnara_off" as const],
            inputs: { ...inputs, permissions: { tools: { opencode: { eidnara_off: [] } } } },
        };
        await expect(compare({ ...sound, ...longest })).rejects.toThrow();
        expect(asked.length).toBe(1);
        // And one of 55 bytes for the arms of an eleventh harness.
        const shorter = { ...crowded, dir: `/nonexistent/${"x".repeat(42)}` };
        await expect(compare({ ...sound, ...shorter })).rejects.toThrow();
        expect(asked.length).toBe(2);
    });
});
