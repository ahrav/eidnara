import { describe, expect, it } from "bun:test";
import { createHash } from "node:crypto";
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import type { Arm } from "./arms";
import {
    armPlace,
    type Comparison,
    checkModel,
    compare,
    environmentDigest,
    fusedOf,
    livedRun,
    type Means,
    pastBudget,
    type RecordHead,
    type RecordRow,
    recordText,
    treeDigest,
} from "./compare";
import { type HarnessFile, readHarness } from "./harness-file";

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
            ...{ turn, requests, requestBytes, estimatedInputTokens: tokens, productCalls: 3 },
        });
        const told = {
            searchAdmission: { waiting: 0, state: "invented" },
            fusedSearches: [true, false],
            workTurns: [turn("0:0", 2, 2048, 512), turn("1:4", 1, 4096, 1024)],
        };
        const arm = (memory: Means, sandboxDir: string) =>
            ({ spec: { memory }, ctx: { sandboxDir } }) as Pick<Arm, "spec" | "ctx">;
        const lived = livedRun(arm("eidnara", "/invented"), { storedCount: 7, told });
        expect(recordText({ ...head, run: lived }, [])).toBe(`${line}\n`);
        // An arm that gives none of it leaves the member out: the reader takes no null.
        const unread = { ...told, searchAdmission: null };
        const bare = livedRun(arm("eidnara_off", ""), { storedCount: undefined, told: unread });
        const { search_admission: _, stored_memories: __, ...rest } = lived;
        expect(bare).toEqual({ ...rest, sandbox: "off" });
        expect("search_admission" in bare || "stored_memories" in bare).toBe(false);
        expect(livedRun(arm("keyed", ""), { storedCount: undefined, told: unread })).toEqual({
            sandbox: "off",
            work_turns: lived.work_turns,
        });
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

const HARNESSES = resolve(import.meta.dir, "../../harnesses");
const OPENCODE = readHarness(join(HARNESSES, "opencode.json"));

describe("pastBudget", () => {
    const budget = {
        max_model_calls: 2,
        max_tool_calls: 1,
        max_tokens_in: 100,
        max_tokens_out: 10,
        max_no_progress_iterations: 3,
        context_window_tokens: 1000,
    };
    const call = (owner: "harness" | "product", tokens: (number | null)[] = [1, 0, 0, 1]) => {
        const [tokens_in, cache_read, cache_write, tokens_out] = tokens as (number | null)[];
        return { owner, tokens_in, cache_read, cache_write, tokens_out, elapsed_ms: 1 } as never;
    };
    const tool = { name: "read", key: "k" };

    // The stated budgets were written into every head and held against no row: a means that made two calls a task
    // under a budget of one was scored beside a means that kept it.
    it("names the first stated budget that a task's own calls passed, and none that they only reached", () => {
        const two = [call("harness"), call("harness")];
        expect(pastBudget(budget, { model_calls: two, tool_calls: [tool] })).toBeNull();
        const three = [...two, call("harness")];
        expect(pastBudget(budget, { model_calls: three, tool_calls: [] })).toBe("max_model_calls");
        expect(pastBudget(budget, { model_calls: two, tool_calls: [tool, tool] })).toBe(
            "max_tool_calls",
        );
        expect(pastBudget(budget, { model_calls: three, tool_calls: [tool, tool] })).toBe(
            "max_model_calls",
        );
    });

    it("leaves the product's calls out, and counts cached tokens in and a missing figure as nothing", () => {
        const upkeep = [call("harness"), call("harness"), call("product", [500, 0, 0, 500])];
        expect(pastBudget(budget, { model_calls: upkeep, tool_calls: [] })).toBeNull();
        const cached = [call("harness", [40, 30, 31, 1])];
        expect(pastBudget(budget, { model_calls: cached, tool_calls: [] })).toBe("max_tokens_in");
        const exact = [call("harness", [40, 30, 30, 10])];
        expect(pastBudget(budget, { model_calls: exact, tool_calls: [] })).toBeNull();
        const long = [call("harness", [1, 0, 0, 11])];
        expect(pastBudget(budget, { model_calls: long, tool_calls: [] })).toBe("max_tokens_out");
        const unseen = [call("harness", [null, null, null, null])];
        expect(pastBudget(budget, { model_calls: unseen, tool_calls: [] })).toBeNull();
    });
});

describe("environmentDigest", () => {
    const digest = (text: string) => createHash("sha256").update(text).digest("hex");

    // A head's fixed inputs are digests of what the run was asked, so an arm that was started with a variable more
    // (a clock's shim, a registry's address, a zone) stated the same head as its twin.
    it("is one for two arms started alike, whatever their directories, ports and order, and another for a variable more or changed", () => {
        const one = "HOME=/runs/r/arms/0-aa/home\0PATH=/usr/bin\0BASE=http://127.0.0.1:40111/v1\0";
        const other =
            "BASE=http://127.0.0.1:38222/v1\0PATH=/usr/bin\0HOME=/runs/r/arms/0-bb/home\0";
        // Worked by hand: the arm's directory and the port taken out, the variables by their names.
        const expected = digest("BASE=http://127.0.0.1:<port>/v1\nHOME=<arm>/home\nPATH=/usr/bin");
        expect(environmentDigest(one, "/runs/r/arms/0-aa")).toBe(expected);
        expect(environmentDigest(other, "/runs/r/arms/0-bb")).toBe(expected);
        expect(environmentDigest(`${one}TZ=Etc/GMT+12\0`, "/runs/r/arms/0-aa")).not.toBe(expected);
        const moved = one.replace("PATH=/usr/bin", "PATH=/opt/node/bin:/usr/bin");
        expect(environmentDigest(moved, "/runs/r/arms/0-aa")).not.toBe(expected);
        // Another arm's directory in a value is no directory of this arm's.
        expect(environmentDigest(other, "/runs/r/arms/0-aa")).not.toBe(expected);
    });
});

describe("treeDigest", () => {
    // The manifest's `build` is the daemon's alone, and an arm loads its harness's plugin from files that a build
    // beside the run can replace: a digest of the names alone, or of the bytes alone, would pass a changed file or a
    // moved one.
    it("is one for the same files in any order of making, and another for a changed, moved or added file", () => {
        const made = (files: [string, string][]) => {
            const dir = mkdtempSync(join(tmpdir(), "tree-digest-"));
            for (const [path, text] of files) {
                mkdirSync(join(dir, path, ".."), { recursive: true });
                writeFileSync(join(dir, path), text);
            }
            const digest = treeDigest(dir);
            rmSync(dir, { recursive: true });
            return digest;
        };
        const files: [string, string][] = [
            ["index.js", "a"],
            ["hooks/capture.js", "b"],
        ];
        const digest = made(files);
        expect(digest).toMatch(/^[0-9a-f]{64}$/);
        expect(made([...files].reverse())).toBe(digest);
        expect(made([files[0] as [string, string], ["hooks/capture.js", "c"]])).not.toBe(digest);
        expect(made([files[0] as [string, string], ["hooks/other.js", "b"]])).not.toBe(digest);
        expect(made([...files, ["hooks/more.js", ""]])).not.toBe(digest);
        expect(
            made([
                ["index.js", "b"],
                ["hooks/capture.js", "a"],
            ]),
        ).not.toBe(digest);
        // What `skip` takes is left out with everything below it.
        const skipped = (files: [string, string][]) => {
            const dir = mkdtempSync(join(tmpdir(), "tree-digest-"));
            for (const [path, text] of files) {
                mkdirSync(join(dir, path, ".."), { recursive: true });
                writeFileSync(join(dir, path), text);
            }
            const digest = treeDigest(dir, (path) => path === ".git");
            rmSync(dir, { recursive: true });
            return digest;
        };
        expect(skipped([...files, [".git/index", "x"], [".git/objects/aa", "y"]])).toBe(digest);
        expect(skipped([...files, [".gitignore", "x"]])).not.toBe(digest);
    });
});

describe("armPlace", () => {
    // A harness prints its working directory into every request, so a place of `<age>-<means>` hands the model the
    // name of its row and charges each arm for the length of that name.
    it("names neither the age nor the means of an arm, and is as long for each arm of a harness", () => {
        const names = ["fresh", "aged"].flatMap((age) =>
            ["none", "keyed", "eidnara", "eidnara_off"].map((means) => `opencode-${age}-${means}`),
        );
        const places = names.map((name) => armPlace(0, name));
        expect(new Set(places).size).toBe(8);
        expect(new Set(places.map((place) => place.length)).size).toBe(1);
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
        const outside = { ...PROJECT, files: { "../outside": "" } };
        const refused: [Partial<Comparison>, string][] = [
            [{ means: ["none", "none"] }, "distinct"],
            [{ means: ["../none" as "none"] }, "distinct"],
            [{ inputs: { ...inputs, time: { ...inputs.time, pace_ms: 0.5 } } }, "pace_ms"],
            [{ harnesses: [] }, "one or more"],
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
            [{ harnesses: [tools] }, "another interface than bedrock-converse-stream"],
            [{ workflow: { ...WORKFLOW, projects: { fresh: outside, aged: PROJECT } } }, "outside"],
        ];
        for (const [change, named] of refused)
            await expect(compare({ ...sound, ...change })).rejects.toThrow(named);
        expect(asked).toEqual([]);
    });
});
