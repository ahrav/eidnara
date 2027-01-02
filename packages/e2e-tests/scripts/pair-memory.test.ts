import { describe, expect, it } from "bun:test";
import {
    existsSync,
    mkdirSync,
    mkdtempSync,
    readFileSync,
    renameSync,
    rmSync,
    writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { MockProvider } from "../src/mock-provider/server";
import { requireShortRoot } from "../src/rust-runner/data-root";
import { noteFixtureRoot } from "../src/rust-runner/fixture-root";
import { hostBinary, workspaceCommand } from "../src/workspace-command";
import {
    answer,
    canonical,
    compareMessages,
    countPasses,
    placesOf,
    removeRun,
    scoreKept,
    summarizeTakenBack,
    typeTurn,
    type Word,
    whileToolRuns,
} from "./pair-memory";

const USAGE = { input_tokens: 1, output_tokens: 1 };

describe("what a request sends as new", () => {
    // Each "é" is two bytes, so a count of characters gives other figures.
    it.each([
        ["a first request", [], ["aé", "b"], 0, false, false, 4],
        ["a message behind the last one", ["a", "b"], ["a", "b", "é"], 2, false, false, 2],
        ["a changed last message", ["a", "b"], ["a", "cc", "d"], 1, false, false, 3],
        ["an earlier changed message", ["a", "b", "c"], ["a", "x", "c"], 1, false, true, 2],
        ["a changed first message", ["a", "b"], ["x", "b"], 0, true, true, 2],
        ["a changed only message", ["a"], ["x", "b"], 0, true, true, 2],
        ["a request that lost its tail", ["a", "b", "c"], ["a"], 1, false, true, 0],
    ])("%s", (_name, before, messages, kept, firstChanged, rebuilt, newBytes) => {
        expect(compareMessages(before, messages)).toEqual({
            messages: messages.length,
            kept,
            firstChanged,
            rebuilt,
            newBytes,
        });
    });

    it("leaves out `cache_control` at each depth and nothing else", () => {
        const mark = '"cache_control":{"type":"ephemeral"}';
        const text = `{"role":"user",${mark},"content":[{"text":"é",${mark},"__proto__":{"b":1}}]}`;
        expect(canonical(JSON.parse(text))).toBe(
            '{"content":[{"__proto__":{"b":1},"text":"é"}],"role":"user"}',
        );
    });
});

describe("where a rule stands", () => {
    it("names each place, and the last whole block of the first message as the block", () => {
        const first =
            "<project-memory>zorvex</project-memory> <project-memory> " +
            "<project-memory>zorvex zorvex</project-memory> zorvex </project-memory>";
        expect(placesOf("zorvex", "zorvex", [first, "none", "zorvex"])).toEqual([
            "system",
            "project-memory",
            "project-memory",
            "first message",
            "first message",
            "message 3",
        ]);
    });
});

describe("what an open session was given of a rule that was erased", () => {
    const both = "<project-memory>harnwick calvergate</project-memory>";
    const rest = "<project-memory>calvergate</project-memory>";
    const all: Word[] = ["harnwick", "calvergate"];
    type Sent = [turn: number, first: string, later: string[]];
    // The erase comes behind the first request. The last column is each request that was given the rule anew.
    it.each<[string, Sent[], number, Word[], (number | string)[][]]>([
        [
            "nothing, where the block is built anew",
            [
                [1, both, ["read harnwick"]],
                [2, rest, ["read harnwick"]],
            ],
            1,
            ["calvergate"],
            [],
        ],
        [
            "nothing, where a message that held it before moves",
            [
                [1, both, ["one", "read harnwick"]],
                [2, rest, ["read harnwick"]],
            ],
            1,
            ["calvergate"],
            [],
        ],
        [
            "the block, where it is fixed at the session's first request",
            [
                [1, both, []],
                [2, both, []],
                [3, both, []],
            ],
            1,
            all,
            [
                [2, "project-memory"],
                [3, "project-memory"],
            ],
        ],
        [
            "the block, where it is fixed for the turn, beside a message that held it before",
            [
                [1, both, ["read harnwick"]],
                [1, both, ["read harnwick"]],
                [2, rest, ["read harnwick"]],
            ],
            0,
            all,
            [[2, "project-memory", "message 2"]],
        ],
        [
            "the rule in a new message",
            [
                [1, both, ["one"]],
                [2, rest, ["one"]],
                [2, rest, ["one", "harnwick"]],
            ],
            1,
            ["calvergate"],
            [[3, "message 3"]],
        ],
        [
            "the rule in a message that changed",
            [
                [1, both, ["read harnwick"]],
                [2, rest, ["told harnwick"]],
            ],
            1,
            ["calvergate"],
            [[2, "message 2"]],
        ],
        [
            "a second copy of a message that held it before",
            [
                [1, both, ["read harnwick"]],
                [2, rest, ["read harnwick", "read harnwick"]],
            ],
            1,
            ["calvergate"],
            [[2, "message 2", "message 3"]],
        ],
    ])("%s", (_name, requests, turns, next, served) => {
        const erase = { act: "ERASE", actor: "B", withdrawn: "harnwick", seq: 1 } as const;
        const run: Parameters<typeof answer>[0] = {
            act: "",
            requests: [],
            acts: [erase],
            stored: {},
        };
        const reader = { label: "A", sent: [] } as unknown as Parameters<typeof answer>[1];
        for (const [turn, first, later] of requests) {
            Object.assign(reader, { turns: turn, replies: [{ text: "reply", usage: USAGE }] });
            answer(run, reader, { messages: [first, ...later] });
        }
        const { blocks, servedOn } = summarizeTakenBack(run);
        expect(blocks).toEqual([{ act: "ERASE", before: all, next, turns }]);
        expect(servedOn.map(({ seq, places }) => [seq, ...places])).toEqual(served);
    });
});

describe("what the tools answer for the ids that a session kept", () => {
    const kept = new Map<string, Word>([
        ["mem_a", "harnwick"],
        ["mem_b", "calvergate"],
    ]);
    const get = (id: string, content: string, missing: string[], note = "") =>
        JSON.stringify({ memories: [{ objectId: id, content }], missingObjectIds: missing, note });
    // The search shows a stored text between two marks; from #2400 until then it stood two spaces in, and bare before #2400.
    const row = (id: string, text: string, [ahead, behind] = ["<stored>\n", "\n</stored>"]) =>
        `Found 1 result for "brackenquay":\n\n[1] [memory] score=1.00 id=${id} category=PROJECT_RULES match=lexical\n${ahead}${text}${behind}`;
    const miss = 'No results found for "brackenquay" in the memories of /work.';
    const gate = "calvergate: lock the gate";
    const words = (...found: Word[]) => found;
    type Told = ReturnType<typeof scoreKept>["told"];
    type Texts = Omit<ReturnType<typeof scoreKept>, "act" | "told">;

    it.each<[string, string, string, Texts, Told]>([
        [
            "the rule that stands",
            get("mem_b", gate, ["mem_a"]),
            row("mem_b", gate),
            { got: [gate], missing: ["harnwick"], found: [gate] },
            { get: words("calvergate"), search: words("calvergate") },
        ],
        ...(
            [
                ["<stored-2>\n", "\n</stored-2>"],
                ["  ", ""],
                ["", ""],
            ] as [string, string][]
        ).map((around): [string, string, string, Texts, Told] => [
            `a rule under another's id, and a text between ${JSON.stringify(around)}`,
            get("mem_a", gate, ["mem_b"]),
            row("mem_c", gate, around),
            { got: [`mem_a: ${gate}`], missing: ["calvergate"], found: [`mem_c: ${gate}`] },
            { get: words("calvergate"), search: words("calvergate") },
        ]),
        [
            "a word beside the texts, by the tool that told it",
            get("mem_b", gate, ["mem_a"], "harnwick is gone"),
            miss,
            { got: [gate], missing: ["harnwick"], found: [] },
            { get: words("harnwick", "calvergate"), search: words() },
        ],
    ])("shows %s", (_name, read, search, texts, told) => {
        expect(scoreKept("ERASE", kept, read, search)).toEqual({ act: "ERASE", ...texts, told });
    });

    it.each([
        ["a get that failed", "Error: the store is closed", miss],
        ["a search that failed", get("mem_b", gate, []), "Error: the store is closed"],
        [
            "a search of no source",
            get("mem_b", gate, []),
            "No results found: no source was named, so nothing was searched.",
        ],
        [
            "a search that read a part",
            get("mem_b", gate, []),
            `Memory: the memory read was truncated; older memories were not searched.\n\n${miss}`,
        ],
    ])("fails the run at %s", (_name, read, search) => {
        expect(() => scoreKept("ERASE", kept, read, search)).toThrow("behind ERASE");
    });
});

describe("the directory of a run", () => {
    it("stays, with a failure, where another directory stands at a fixture's root", () => {
        const own = noteFixtureRoot(mkdtempSync(join(tmpdir(), "run-")));
        const root = join(own, "host");
        try {
            mkdirSync(root);
            noteFixtureRoot(root, true);
            renameSync(root, join(own, "moved"));
            mkdirSync(root);
            writeFileSync(join(root, "other"), "");
            expect(() => removeRun(own)).toThrow("a fixture's root is left");
            expect(existsSync(join(root, "other"))).toBe(true);
        } finally {
            rmSync(own, { recursive: true, force: true });
        }
    });
});

describe("the operator's command", () => {
    /** Runs `use` with a shell program in the place of `name`, whose lines are `lines`, in a directory of its own. */
    const withProgram = async (
        name: string,
        lines: string[],
        use: (path: string, dir: string) => Promise<void>,
    ) => {
        const dir = mkdtempSync(join(tmpdir(), "stub-"));
        try {
            const path = join(dir, name);
            writeFileSync(path, ["#!/bin/sh", ...lines, ""].join("\n"), { mode: 0o755 });
            await use(path, dir);
        } finally {
            rmSync(dir, { recursive: true, force: true });
        }
    };
    const calls = (dir: string) => readFileSync(join(dir, "calls"), "utf8").trimEnd().split("\n");

    it("is given again, as it was, where it is pending", () =>
        withProgram(
            "host",
            [
                'echo "$*" >> "$XDG_DATA_HOME/calls"',
                `[ -e "$XDG_DATA_HOME/begun" ] && echo '{"joined":[],"state":"done"}' && exit 0`,
                ': > "$XDG_DATA_HOME/begun"',
                `echo '{"cause":"claim_artifacts","joined":[],"state":"pending"}'`,
                "exit 1",
            ],
            async (host, dir) => {
                await workspaceCommand(host, dir, "/work").eraseRecord("mem_a");
                const given =
                    "workspace erase-record --workspace any --directory /work --key mem_a --operator harbour";
                expect(calls(dir)).toEqual([given, given]);
            },
        ));

    it.each([
        ["refuses", ""],
        ["ends with a failure behind `done`", '{"state":"done"}'],
        ["prints half a line", '{"sta'],
    ])("fails the run at once, with its answer, where it %s", (_name, line) =>
        withProgram(
            "host",
            [
                'echo "$*" >> "$XDG_DATA_HOME/calls"',
                `printf '%s' '${line}'`,
                "echo 'the reason' >&2",
                "exit 3",
            ],
            async (host, dir) => {
                const act = workspaceCommand(host, dir, "/work").deleteMemory();
                await expect(act).rejects.toThrow(
                    `workspace delete-memory failed: exit 3: ${line}the reason`,
                );
                expect(calls(dir)).toHaveLength(1);
            },
        ));

    it("is built anew from the checkout also where one stands, whatever the build prints, and named where the build leaves none", () =>
        withProgram(
            "cargo",
            ["head -c 2000000 /dev/zero >&2", '[ -z "$STUB_HOST" ] || cp "$0" "$STUB_HOST"'],
            async (cargo, dir) => {
                const { PATH } = process.env;
                const host = join(dir, "eidnara-host");
                process.env.PATH = `${dir}:${PATH}`;
                try {
                    await expect(hostBinary(host)).rejects.toThrow(`no eidnara-host at ${host}`);
                    // One that an earlier commit left: the daemon refuses it where the wire's word changed since.
                    writeFileSync(host, "#!/bin/sh\necho stale\n", { mode: 0o755 });
                    process.env.STUB_HOST = host;
                    expect(await hostBinary(host)).toBe(host);
                    expect(readFileSync(host, "utf8")).toBe(readFileSync(cargo, "utf8"));
                } finally {
                    process.env.PATH = PATH;
                    delete process.env.STUB_HOST;
                }
            },
        ));
});

describe("the data root of the fixture daemon", () => {
    // `/direct-host-control.sock` has 25 bytes, and a Unix socket's address takes 107.
    it("is taken where its control socket has 107 bytes, and named where it has one more", () => {
        const root = `/${"é".repeat(40)}a`;
        expect(Buffer.byteLength(root)).toBe(82);
        requireShortRoot(root);
        expect(() => requireShortRoot(`${root}b`)).toThrow(
            `the data root ${root}b has 83 bytes, over the 82`,
        );
    });
});

describe("an act beside a tool call of A's turn", () => {
    /** A session whose turn runs the shell command that the first reply calls, and then tells its output. */
    const shellSession = () => {
        const run: Parameters<typeof answer>[0] = { act: "", requests: [], acts: [], stored: {} };
        const requests: { body: { messages: unknown[] } }[] = [];
        const limits: number[] = [];
        const ended = Promise.withResolvers<void>();
        const session: Parameters<typeof answer>[1] = {
            label: "A",
            id: "one",
            mock: { requests: () => requests } as unknown as MockProvider,
            logPath: "",
            bash: (command) => ({ command }),
            send: async (text, limitMs) => {
                limits.push(limitMs);
                const typed = { role: "user", content: text };
                const [call] = answer(run, session, { messages: [typed] }).content as [
                    { id: string; input: { command: string } },
                ];
                const shell = Bun.spawn(["sh", "-c", call.input.command], { stdout: "pipe" });
                const content = await new Response(shell.stdout).text();
                ended.resolve();
                const result = { type: "tool_result", tool_use_id: call.id, content };
                const body = { messages: [typed, { role: "user", content: [result] }] };
                requests.push({ body });
                return answer(run, session, body).text ?? null;
            },
            turns: 0,
            replies: [],
            sent: [],
        };
        return { run, session, limits, ended: ended.promise };
    };
    /** Runs `use` with a temporary directory of its own, where the tool call's markers stand. */
    const inOwnDirectory = async (use: () => Promise<void>) => {
        const { TMPDIR } = process.env;
        const own = mkdtempSync(join(tmpdir(), "wait-"));
        process.env.TMPDIR = own;
        try {
            await use();
        } finally {
            if (TMPDIR === undefined) delete process.env.TMPDIR;
            else process.env.TMPDIR = TMPDIR;
            rmSync(own, { recursive: true, force: true });
        }
    };

    it("is waited for as long as it may take, by the tool call and by the turn", () =>
        inOwnDirectory(async () => {
            const { run, session, limits } = shellSession();
            await whileToolRuns(run, session, 1_000, () => Bun.sleep(900));
            // A turn's own 180 s, and the act's limit on top.
            expect(limits).toEqual([181_000]);
        }));

    it(
        "fails the run where the tool call gave up waiting",
        () =>
            inOwnDirectory(async () => {
                const { run, session, ended } = shellSession();
                run.act = "ERASE IN TURN";
                // The act answers behind the tool call's own end, however long the polls of that take.
                const waited = whileToolRuns(run, session, 500, () => ended);
                await expect(waited).rejects.toThrow(
                    "A's tool call gave up waiting for ERASE IN TURN: missing",
                );
            }),
        60_000,
    );
});

describe("a request that the run cannot score", () => {
    it.each([
        ["without messages", 2, {}],
        ["with messages that are no list", 2, { messages: "one" }],
        ["with an empty list", 2, { messages: [] }],
        ["that no open turn expects", 0, { messages: [{ role: "user", content: "one" }] }],
    ])("%s fails the run and leaves no record", async (_name, replies, body) => {
        const run: Parameters<typeof answer>[0] = { act: "", requests: [], acts: [], stored: {} };
        const session: Parameters<typeof answer>[1] = {
            label: "A",
            id: "one",
            mock: new MockProvider(),
            logPath: "",
            bash: (command) => ({ command }),
            send: async () => {
                session.replies.length = replies;
                answer(run, session, body);
                return null;
            },
            turns: 0,
            replies: [],
            sent: [],
        };
        const turn = typeTurn(run, session, "bash", {});
        await expect(turn).rejects.toThrow("session A sent a request ");
        expect(run.requests).toEqual([]);
        const fault = run.fault;
        session.replies = [{ text: "reply", usage: USAGE }];
        answer(run, session, { messages: [{ role: "user", content: "two" }] });
        expect(run.requests).toHaveLength(1);
        expect(run.fault).toBe(fault!);
    });
});

describe("the pass lines of a session", () => {
    const line = (reason: string, epoch: string) =>
        `x [one] rust pass: decision=HARD reason=${reason} project_memory_epoch=${epoch} in=1\n`;
    const counted = (text: string) => {
        const dir = mkdtempSync(join(tmpdir(), "passes-"));
        try {
            writeFileSync(join(dir, "log"), text);
            return countPasses({ label: "A", id: "one", logPath: join(dir, "log") });
        } finally {
            rmSync(dir, { recursive: true, force: true });
        }
    };

    it("are counted by decision, reason and epoch, without a line still being written", () => {
        const lines = line("a", "none") + line("a", "none") + line("a", "held");
        const others = line("a", "none").replace("[one]", "[two]");
        expect(counted(`${lines}${others}x [one] rust pass: decision=HA`)).toEqual({
            "HARD reason=a project_memory_epoch=none": 2,
            "HARD reason=a project_memory_epoch=held": 1,
        });
    });

    it("fail the run where one lacks a field", () => {
        expect(() => counted("x [one] rust pass: decision=HARD reason=a in=1\n")).toThrow(
            "session A logged a pass that does not parse",
        );
    });
});

describe("the environment of a run", () => {
    it("ends it where Pi would read instructions of the host, without an earlier run's reports", () => {
        const dir = mkdtempSync(join(tmpdir(), "below-"));
        try {
            mkdirSync(join(dir, "t"));
            writeFileSync(join(dir, "AGENTS.md"), "zorvex");
            writeFileSync(join(dir, "summary.json"), "{}");
            const script = Bun.spawnSync(
                [process.execPath, "scripts/pair-memory.ts", "--pair", "pi-pi", "--out", dir],
                {
                    cwd: join(import.meta.dir, ".."),
                    env: { ...process.env, TMPDIR: join(dir, "t") },
                },
            );
            expect(script.stderr.toString()).toContain("TMPDIR lies below the instructions of");
            expect(script.exitCode).not.toBe(0);
            expect(existsSync(join(dir, "summary.json"))).toBe(false);
        } finally {
            rmSync(dir, { recursive: true, force: true });
        }
    });

    it("holds none of the host's keys, proxies or settings for this process and its children", () => {
        const source = `
            import { isolate } from "./scripts/pair-memory";
            isolate("/own");
            const server = Bun.serve({ port: 0, hostname: "127.0.0.1", fetch: () => new Response("direct") });
            const answer = await (await fetch(server.url)).text();
            console.log(JSON.stringify({ ...process.env, answer }));
            process.exit(0);
        `;
        const child = Bun.spawnSync([process.execPath, "-e", source], {
            cwd: join(import.meta.dir, ".."),
            env: {
                PATH: process.env.PATH,
                OPENAI_API_KEY: "dummy",
                HTTP_PROXY: "http://127.0.0.1:9",
                no_proxy: "example.invalid",
                EIDNARA_LOG_LEVEL: "error",
                EIDNARA_E2E_DIRECT_HOST_FIXTURE_BIN: "/fixture",
            },
        });
        const env = JSON.parse(child.stdout.toString());
        expect(env).toMatchObject({
            answer: "direct",
            TMPDIR: "/own",
            EIDNARA_E2E_DIRECT_HOST_FIXTURE_BIN: "/fixture",
        });
        for (const key of ["OPENAI_API_KEY", "HTTP_PROXY", "EIDNARA_LOG_LEVEL"]) {
            expect(env).not.toHaveProperty(key);
        }
    });
});
