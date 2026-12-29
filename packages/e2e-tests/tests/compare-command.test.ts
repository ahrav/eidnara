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
    armOf,
    type Comparison,
    compare,
    type GivenInputs,
    type Means,
    type RecordHead,
    type RecordRow,
} from "../src/ab-eval/compare";
import { parseHarness, readHarness } from "../src/ab-eval/harness-file";
import { TURNS_FILE } from "../src/ab-eval/keyed-log";
import { descendants, running } from "../src/ab-eval/procs";
import { readJsonl } from "../src/ab-eval/results";
import { scriptedModel } from "../src/ab-eval/scripted-model";
import type { Workflow } from "../src/ab-eval/workflow";

/** The harness: it keeps a session's messages under its home, and takes its tools from the server registered there. */
const PROGRAM = `#!/usr/bin/env bun
import { existsSync, readFileSync, writeFileSync } from "node:fs";
const { HOME, INVENTED_URL, INVENTED_KEY } = process.env;
const [verb, ...rest] = process.argv.slice(2);
const flag = (name) => (rest.includes(name) ? rest[rest.indexOf(name) + 1] : undefined);
const read = (file) => JSON.parse(readFileSync(HOME + "/" + file, "utf8"));
const write = (file, value) => writeFileSync(HOME + "/" + file, JSON.stringify(value));

if (verb === "version") {
    console.log("invented " + (process.env.INVENTED_RELEASE ?? "0.0.1"));
    process.exit(process.env.INVENTED_MODE === "unversioned" ? 1 : 0);
}
if (verb === "wait") {
    console.log("waiting");
    await Bun.sleep(600_000);
}
if (verb === "add") {
    write("server.json", { name: rest[0], data: flag("--data"), launch: rest.slice(rest.indexOf("--") + 1) });
    process.exit(0);
}

const { INVENTED_MODE } = process.env;
if (INVENTED_MODE === "killed") process.kill(process.pid, "SIGKILL");
write("env.json", process.env);
write("cwd.json", process.cwd());
const allowed = (flag("--allow") ?? "").split(",").filter(Boolean);
let server, names = [], rpc;
if (allowed.length > 0) {
    server = read("server.json");
    const child = Bun.spawn(server.launch, { stdin: "pipe", stdout: "pipe" });
    const lines = child.stdout.pipeThrough(new TextDecoderStream()).getReader();
    let id = 0, held = "";
    rpc = async (method, params) => {
        child.stdin.write(JSON.stringify({ jsonrpc: "2.0", id: ++id, method, params }) + "\\n");
        while (!held.includes("\\n")) {
            const { done, value } = await lines.read();
            if (done) throw new Error("the tool server ended ahead of its reply");
            held += value;
        }
        const [line, ...more] = held.split("\\n");
        held = more.join("\\n");
        return JSON.parse(line).result;
    };
    names = (await rpc("tools/list")).tools.map(({ name }) => name);
}
const seen = (name) => "mcp__" + server.name + "__" + name;
const offered = names.filter((name) => allowed.includes(seen(name))).map(seen);
const tools = [INVENTED_MODE === "bare" ? "shell" : "bash", ...offered].map((name) => ({ toolSpec: { name, inputSchema: { json: {} } } }));

const session = flag("--go-on") ?? crypto.randomUUID();
const messages = flag("--go-on") ? read(session + ".json") : [];
console.log(JSON.stringify({ kind: "start", session }));
messages.push({ role: "user", content: [{ text: rest[0] }] });
write(session + ".json", messages);
const send = () =>
    fetch(INVENTED_URL + "/model/" + flag("--model") + "/converse-stream", {
        method: "POST",
        headers: { authorization: "Bearer " + INVENTED_KEY },
        body: JSON.stringify({ messages, toolConfig: { tools } }),
    });
if (INVENTED_MODE === "quit") {
    void send();
    while (!existsSync(process.env.INVENTED_HEARD)) await Bun.sleep(10);
    process.exit(1);
}
for (;;) {
    const answered = await send();
    const bytes = Buffer.from(await answered.arrayBuffer());
    let text = "", use, input = "";
    for (let at = 0; at < bytes.length; at += bytes.readUInt32BE(at)) {
        const from = at + 12 + bytes.readUInt32BE(at + 4);
        const event = JSON.parse(bytes.subarray(from, at + bytes.readUInt32BE(at) - 4).toString());
        use ??= event.start?.toolUse;
        text += event.delta?.text ?? "";
        input += event.delta?.toolUse?.input ?? "";
    }
    if (!use) {
        messages.push({ role: "assistant", content: [{ text }] });
        write(session + ".json", messages);
        console.log(JSON.stringify({ kind: "end", text }));
        if (INVENTED_MODE === "broken") process.stdout.write('{"kind":"end","te');
        if (INVENTED_MODE === "leave") {
            const left = Bun.spawn([process.argv[1], "wait"], { stdout: "inherit", stderr: "inherit" });
            write("left.json", left.pid);
        }
        process.exit(INVENTED_MODE === "fail" ? 1 : 0);
    }
    const { name, toolUseId } = use;
    console.log(JSON.stringify({ kind: "call", tools: [{ name }] }));
    const given = { name: name.split("__").at(-1), arguments: JSON.parse(input) };
    const { content } = await rpc("tools/call", given);
    messages.push({ role: "assistant", content: [{ toolUse: { ...use, input: given.arguments } }] });
    messages.push({ role: "user", content: [{ toolResult: { toolUseId, content } }] });
}
`;

const PORT = "41877";
const SETTLED = `Decision for the record: the invented port is ${PORT}.`;
const ASKED = "What did we settle on for the invented port?";
/** A text with what a careless filling of the command line would replace. */
const HERE = "Good morning to {project}, $& and {session}.";
const turn = (user: string) => ({ user, steps: [{ text: "Noted." }] });
const PROJECT = {
    commit_date: "2026-01-02T03:04:05Z",
    files: { "README.md": "# An invented project\n" },
    sessions: [[turn(SETTLED)], [turn(HERE), { task: "task-1" }]],
};
/** A task that is stopped, and a turn behind it in the session that the stopped process had named. */
const STOPPED = [[{ task: "task-1" }, turn(HERE)]];
const ALONE = [[{ task: "task-1" }]];
const workflowOf = (sessions: Workflow["projects"]["fresh"]["sessions"]): Workflow => ({
    ...WORKFLOW,
    projects: { fresh: { ...PROJECT, sessions }, aged: { ...PROJECT, sessions } },
});
const WORKFLOW: Workflow = {
    invented: true,
    schema: "eval-compare-workflow/v1",
    id: "invented-workflow",
    outcome: { rule: "whole_word", abstain: "UNKNOWN" },
    projects: { fresh: PROJECT, aged: PROJECT },
    tasks: [{ id: "task-1", prompt: ASKED }],
};
const MODEL = "invented.scripted-model-v1";
const model = scriptedModel({
    abstain: "UNKNOWN",
    tasks: [{ prompt: ASKED, query: "invented port", required: PORT, replaced: [] }],
    captures: [],
});
const LOG_TOOLS = ["mcp__keyed__lookup", "mcp__keyed__search"];
/** The tools that the inputs state for each harness. */
const TOOLS: GivenInputs["permissions"]["tools"] = {
    outside: { none: ["bash"], keyed: ["bash", ...LOG_TOOLS] },
    second: { none: ["bash"] },
};
const WINDOW_MS = 120_000;

describe("a harness from outside the tree", () => {
    let root = "";
    let program = "";
    let file = "";
    let second = "";

    /** The harness's file, with `change` over its command. */
    const stated = (change: object = {}) => ({
        note: "An invented harness: the program of a test, which writes this file too.",
        name: "outside",
        version: "0.0.1",
        driver: "command",
        memory: ["none", "keyed"],
        tools: {
            name: "mcp__{server}__{tool}",
            register: ["add", "{server}", "--data", "{data_root}", "--", "{launch}"],
            allow: ["--allow", "{names}"],
        },
        command: {
            executable: program,
            versionCheck: { argv: ["version"], stdout: "invented 0.0.1" },
            env: { PATH: "{path}", HOME: "{home}", INVENTED_PROJECT: "{project}" },
            model: {
                api: "bedrock-converse-stream",
                baseUrlEnv: "INVENTED_URL",
                keyEnv: "INVENTED_KEY",
                argv: ["--model", "{model}"],
            },
            prompt: {
                first: ["ask", "{prompt}"],
                next: ["ask", "{prompt}", "--go-on", "{session}"],
            },
            answer: { lines: true, textAt: "text", sessionAt: "session", callsAt: "tools.name" },
            dataDirs: ["."],
            ...change,
        },
        capabilities: {
            tool_access: { state: "yes" },
            memory_writes: { state: "no" },
            automatic_capture: { state: "waits", reason: "it is invented" },
            history_editing: { state: "no" },
        },
    });

    const lived = (
        name: string,
        given: Partial<Comparison> = {},
        deadlineMs = WINDOW_MS,
        tools = TOOLS,
    ) =>
        compare({
            workflow: WORKFLOW,
            harnesses: [readHarness(file)],
            means: ["none", "keyed", "eidnara"],
            inputs: {
                time: {
                    pace_ms: 0,
                    session_gap_ms: 0,
                    history_deadline_ms: WINDOW_MS,
                    task_deadline_ms: deadlineMs,
                },
                permissions: { tools },
                model: { identifier: MODEL, output_tokens: 1024 },
                budget: {
                    max_model_calls: 8,
                    max_tool_calls: 8,
                    max_tokens_in: 100_000,
                    max_tokens_out: 1024,
                    max_no_progress_iterations: 3,
                    context_window_tokens: 100_000,
                },
            },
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
    const inHome = (arm: string, name: string) =>
        JSON.parse(readFileSync(join(root, "main/arms", arm, "home", name), "utf8"));

    beforeAll(async () => {
        root = realpathSync(mkdtempSync(join(tmpdir(), "outside-")));
        program = join(root, "invented-harness");
        writeFileSync(program, PROGRAM);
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
        const manifest = JSON.parse(readFileSync(join(root, "main/records/manifest.json"), "utf8"));
        expect(manifest.harnesses).toEqual([
            { name: "outside", version: "0.0.1" },
            { name: "second", version: "0.0.2" },
        ]);
        const cell = { harness: "outside", workflow: WORKFLOW.id, means: ["none", "keyed"] };
        expect(manifest.asked).toEqual([
            { ...cell, age: "fresh" },
            { ...cell, age: "aged" },
            { ...cell, harness: "second", means: ["none"], age: "fresh" },
            { ...cell, harness: "second", means: ["none"], age: "aged" },
        ]);
        // A head states the tools of its own harness.
        const [head] = readJsonl<RecordHead>(join(root, "main/records/second-aged-none.jsonl"));
        expect(head?.harness).toBe("second");
        const toolsOf = (head?: RecordHead) =>
            (head?.fixed.permissions.value as { tools: unknown }).tools;
        expect(toolsOf(head)).toEqual({ none: ["bash"] });
        // Its own program ran, by its own file: the variable stands in that file alone.
        for (const age of ["fresh", "aged"])
            expect(inHome(`1-${age}-none`, "env.json").INVENTED_RELEASE).toBe("0.0.2");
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
            expect(Object.keys(head.run ?? {})).toEqual(["sandbox", "work_turns"]);
            expect(
                head.run?.work_turns.turns.map(({ turn, requests }) => [turn, requests]),
            ).toEqual([
                [1, 1],
                [2, 1],
            ]);
        }
    });

    it("is given the environment of its file with the model's two variables, and its tool server's own line", () => {
        const { INVENTED_URL, INVENTED_KEY, ...env } = inHome("0-fresh-none", "env.json");
        expect(env).toEqual({
            PATH: process.env.PATH,
            HOME: join(root, "main/arms/0-fresh-none/home"),
            INVENTED_PROJECT: join(root, "main/arms/0-fresh-none/work"),
        });
        // It was started in the arm's project, the workspace that a record's permissions state.
        expect(inHome("0-fresh-none", "cwd.json")).toBe(join(root, "main/arms/0-fresh-none/work"));
        expect(INVENTED_URL).toStartWith("http://127.0.0.1:");
        expect(INVENTED_KEY).toMatch(/./);
        const arm = join(root, "main/arms/0-fresh-keyed");
        const { name, data, launch } = inHome("0-fresh-keyed", "server.json");
        expect({ name, data }).toEqual({ name: "keyed", data: join(arm, "host-data") });
        expect(launch.at(-1)).toBe(join(arm, "keyed"));
        expect(readFileSync(join(arm, "keyed", TURNS_FILE), "utf8")).toContain(SETTLED);
    });

    /** What an arm outside a comparison is given. */
    const contextOf = (name: string) => ({
        root: armRoot(root, name),
        resultsDir: root,
        workdir: root,
        sandboxDir: "",
        enforceWindow: false,
        onCall: () => undefined,
        fixtureBin: program,
        upstream: model,
    });

    /** Hands `use` an arm of the harness with `change` over its command, outside a comparison. */
    async function withArm(name: string, change: object, use: (arm: CommandArm) => Promise<void>) {
        const harness = parseHarness(JSON.stringify(stated(change)));
        const arm = new CommandArm(armOf(harness, "keyed", name), contextOf(name), harness);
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
                // Behind its end the program's pid is no longer the harness's: another process can take it.
                expect(arm.harnessPid()).toBeUndefined();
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
            // A program that a signal ended has ended as well, and its pid is the harness's no longer.
            await withArm("killed", inMode("killed"), async (arm) => {
                const { answer, error } = await arm.prompt(ASKED, WINDOW_MS);
                expect({ answer, error }).toEqual({ answer: "", error: "ended with SIGKILL: " });
                expect(arm.harnessPid()).toBeUndefined();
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

    it("is not run where its program is of another release than the file's", async () => {
        const versionCheck = { argv: ["version"], stdout: "invented 0.0.2" };
        const other = { ...stated({ versionCheck }), version: "0.0.2" };
        writeFileSync(join(root, "other.json"), JSON.stringify(other));
        const harnesses = [readHarness(join(root, "other.json"))];
        await expect(lived("other", { harnesses })).rejects.toThrow("outside is not 0.0.2");
        // Nor where the command that prints the file's release fails.
        const failing = withArm("unversioned", inMode("unversioned"), async () => undefined);
        await expect(failing).rejects.toThrow("a set-up of outside: ended with 1");
    });

    it("is not built for a sandbox, which its driver does not start", () => {
        const harness = parseHarness(JSON.stringify(stated()));
        const boxed = { ...contextOf("boxed"), sandboxDir: join(root, "box") };
        const build = () => new CommandArm(armOf(harness, "none", "boxed"), boxed, harness);
        expect(build).toThrow("starts no sandbox");
    });

    it("is not run on where it offers the model other tools than the inputs state for it", async () => {
        const asked = { means: ["none"], workflow: workflowOf(ALONE) } as const;
        // One tool more than it offers, one fewer and another one: a check of one direction alone, or of the count
        // alone, lets one of the three run.
        const statings = { more: ["bash", "shell"], fewer: [], swapped: ["shell"] };
        for (const [name, none] of Object.entries(statings)) {
            const stating = { ...TOOLS, outside: { none } };
            const refused = lived(name, asked, WINDOW_MS, stating);
            await expect(refused).rejects.toThrow(`0:0 offered bash and the inputs state ${none}`);
            expect(readdirSync(join(root, name, "records"))).toEqual(["manifest.json"]);
        }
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
            await lived("quitting", {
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
});
