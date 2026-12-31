/**
 * An invented harness with the driver `command` for the tests of a comparison: a program and its file, which a
 * test writes into its temporary directory, and what a run of it is given. Every text and figure is invented.
 */
import { chmodSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { missingPayloadFiles } from "../rust-runner/payload-host";
import type { GivenInputs } from "./compare";
import { REGISTRATION_PATH, registered } from "./registration";
import { launcher } from "./sandbox";
import { scriptedModel } from "./scripted-model";
import type { Labels, Workflow } from "./workflow";

/** The harness: it keeps a session's messages under its home, and takes its tools from the server registered there. */
export const INVENTED_PROGRAM = `#!/usr/bin/env bun
import { existsSync, readFileSync, rmSync, symlinkSync, writeFileSync } from "node:fs";
const { HOME, INVENTED_URL, INVENTED_KEY } = process.env;
const [verb, ...rest] = process.argv.slice(2);
const flag = (name) => (rest.includes(name) ? rest[rest.indexOf(name) + 1] : undefined);
const read = (file) => JSON.parse(readFileSync(HOME + "/" + file, "utf8"));
const write = (file, value) => writeFileSync(HOME + "/" + file, JSON.stringify(value));

if (verb === "version") {
    // The run's manifest as the first process of the arm finds it.
    const manifest = HOME + "/../../../records/manifest.json";
    if (existsSync(manifest)) writeFileSync(HOME + "/manifest.json", readFileSync(manifest));
    console.log("invented " + (process.env.INVENTED_RELEASE ?? "0.0.1"));
    process.exit(0);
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
write("env.json", process.env);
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

if (INVENTED_MODE === "die") process.exit(1);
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
        if (INVENTED_MODE === "link" && server) {
            const calls = server.launch.at(-1) + "/calls.jsonl";
            rmSync(calls);
            symlinkSync(process.argv[1], calls);
        }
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

/** The harness's file for the program at `executable`, with `change` over its command. */
export const inventedFile = (executable: string, change: object = {}) => ({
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
        executable,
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

export const PORT = "41877";
export const SETTLED = `Decision for the record: the invented port is ${PORT}.`;
export const ASKED = "What did we settle on for the invented port?";
/** A text with what a careless filling of the command line would replace. */
export const HERE = "Good morning to {project}, $& and {session}.";
export const turn = (user: string) => ({ user, steps: [{ text: "Noted." }] });
export const PROJECT = {
    commit_date: "2026-01-02T03:04:05Z",
    files: { "README.md": "# An invented project\n" },
    sessions: [[turn(SETTLED)], [turn(HERE), { task: "task-1" }]],
};
export const WORKFLOW: Workflow = {
    invented: true,
    schema: "eval-compare-workflow/v1",
    id: "invented-workflow",
    outcome: { rule: "whole_word", abstain: "UNKNOWN" },
    projects: { fresh: PROJECT, aged: PROJECT },
    tasks: [{ id: "task-1", prompt: ASKED }],
};
const MODEL = "invented.scripted-model-v1";
export const model = scriptedModel({
    abstain: "UNKNOWN",
    tasks: [{ prompt: ASKED, query: "invented port", required: PORT, replaced: [] }],
    captures: [],
});
export const LOG_TOOLS = ["mcp__keyed__lookup", "mcp__keyed__search"];

/** The fixed inputs of a run of it, whose task is stopped at `deadlineMs`. */
export const inventedInputs = (deadlineMs: number): GivenInputs => ({
    time: {
        pace_ms: 0,
        session_gap_ms: 0,
        history_deadline_ms: 120_000,
        task_deadline_ms: deadlineMs,
    },
    permissions: {
        tools: {
            outside: { none: ["bash"], keyed: ["bash", ...LOG_TOOLS] },
            second: { none: ["bash"] },
        },
    },
    model: { identifier: MODEL, output_tokens: 1024 },
    budget: {
        max_model_calls: 8,
        max_tool_calls: 8,
        max_tokens_in: 100_000,
        max_tokens_out: 1024,
        max_no_progress_iterations: 3,
        context_window_tokens: 100_000,
    },
});

const LABELS: Labels = {
    invented: true,
    schema: "eval-compare-labels/v1",
    workflow: WORKFLOW.id,
    tasks: {
        "task-1": {
            stratum: "decision/cross_session",
            entry: "capture",
            required: PORT,
            replaced: { fresh: [], aged: [] },
        },
    },
};

/** One bound on quality that the harness alone misses, and one on cost that it keeps. */
const THRESHOLDS = {
    invented: true,
    quality: {
        none_right: {
            score: "correctness",
            means: "none",
            age: "fresh",
            direction: "at_least",
            value: { numerator: 1, denominator: 1 },
        },
    },
    cost: {
        calls_none: {
            score: "calls",
            means: "none",
            age: "fresh",
            direction: "at_most",
            value: { numerator: 1000, denominator: 1 },
        },
    },
};

/**
 * A checkout of the test's own with the harness's file in it, and beside it all that `eval:compare` takes. For a run of
 * record `root` has to stand where the sandbox hides the labels, under `/tmp`. The checkout tracks a registration of the
 * thresholds and, with `isHeldOut`, of this harness, workflow and labels as the held-out ones; without it the
 * registration holds out three files that are none of them, as a run of the kind `development` needs. `ofRecord` holds
 * what a run of record takes beside its kind.
 */
export function inventedArguments(root: string, isHeldOut = true) {
    const repo = join(root, "checkout");
    const program = join(root, "bin/invented-harness");
    const fixture = join(root, "fixture");
    const files = {
        harness: join(repo, "outside.json"),
        workflow: join(root, "workflow.json"),
        inputs: join(root, "inputs.json"),
        labels: join(root, "labels.json"),
        payload: join(root, "payload-manifest.json"),
        thresholds: join(root, "thresholds.json"),
        opening: join(root, "opening.json"),
    };
    mkdirSync(join(root, "bin"));
    mkdirSync(join(repo, "crates/eval-core"), { recursive: true });
    writeFileSync(program, INVENTED_PROGRAM);
    chmodSync(program, 0o755);
    writeFileSync(fixture, "#!/bin/sh\nexit 1\n");
    chmodSync(fixture, 0o755);
    writeFileSync(files.payload, JSON.stringify({ schema: "eidnara.payload-manifest/v1" }));
    for (const file of missingPayloadFiles(root)) {
        mkdirSync(dirname(join(root, file)), { recursive: true });
        writeFileSync(join(root, file), "An invented part of a payload.");
    }
    writeFileSync(join(repo, "crates/eval-core/fault-cases.tsv"), "# An invented registry.\n");
    writeFileSync(files.harness, JSON.stringify(inventedFile(program)));
    writeFileSync(files.workflow, JSON.stringify(WORKFLOW));
    writeFileSync(files.inputs, JSON.stringify(inventedInputs(120_000)));
    writeFileSync(files.labels, JSON.stringify(LABELS));
    writeFileSync(files.thresholds, JSON.stringify(THRESHOLDS));
    const { thresholds, inputs: other } = files;
    const held = isHeldOut ? files : { harness: other, workflow: other, labels: other };
    const made = registered({ ...held, thresholds });
    writeFileSync(files.opening, JSON.stringify(made.opening));
    mkdirSync(dirname(join(repo, REGISTRATION_PATH)), { recursive: true });
    writeFileSync(join(repo, REGISTRATION_PATH), `${JSON.stringify(made.registration, null, 2)}\n`);
    const ofRecord = ["--payload-manifest", files.payload]
        .concat("--thresholds", thresholds)
        .concat("--opening", files.opening);
    const git = (...words: string[]) => {
        const own = ["-c", "user.name=invented", "-c", "user.email=invented@example.invalid"];
        const env = {
            PATH: process.env.PATH,
            GIT_CONFIG_GLOBAL: "/dev/null",
            GIT_CONFIG_NOSYSTEM: "1",
        };
        const done = Bun.spawnSync(["git", "-C", repo, ...own, ...words], { env });
        if (done.exitCode !== 0) throw new Error(done.stderr.toString());
        return done.stdout.toString().trim();
    };
    git("init", "--quiet");
    git("add", ".");
    git("commit", "--quiet", "-m", "An invented checkout");
    const { harness, workflow, inputs, labels } = files;
    const argv = ["--harnesses", harness, "--workflow", workflow, "--inputs", inputs]
        .concat("--labels", labels, "--means", "none,keyed")
        // No arm of this harness starts a daemon, so the build that the manifest states is a file of the test.
        .concat("--fixture-bin", fixture);
    return { repo, program, fixture, files, git, argv, ofRecord };
}

/** A program for each command that the sandbox's script starts as root. None makes a namespace or a mount. */
const STAND_INS = {
    // `sudo` can set both variables for the user that it runs as, and adds names of its own.
    sudo: `while [ "$1" != /bin/sh ]; do shift; done
HOME=/root PATH=/nonexistent SUDO_USER=invented SUDO_COMMAND=invented exec "$@"`,
    // The script first binds the arm's own root and each kept path into a staging directory, and then each back.
    mount: `case "$2 $3" in
*" /dev/shm/abst."*) echo "$3 $2" >> "$(dirname "$0")/binds";;
/dev/shm/abst.*) echo "$3" >> "$(dirname "$0")/targets";;
"remount,bind,ro "*) echo "$3" >> "$(dirname "$0")/read-only";;
esac`,
    umount: "exit 0",
    setpriv: `while [ "$1" != "--" ]; do shift; done
shift
exec "$@"`,
};

/**
 * Runs `use` with stand-ins for the commands of the sandbox's script that need root, so that the script itself runs and
 * starts the harness. Returns what each launch kept, by its real paths and in the order of the launches. With `masked`
 * the masks, wherever they stand, empty that directory for good and no other, and each bind is a copy: what is kept then
 * has to be small.
 */
export async function withoutNamespaces(
    root: string,
    use: () => Promise<unknown>,
    masked?: string,
): Promise<string[][]> {
    const dir = join(root, "stand-ins");
    mkdirSync(dir, { recursive: true });
    const standIns = { ...STAND_INS };
    if (masked) {
        standIns.mount += `
case "$1" in
-t) rm -rf "${masked}"/*;;
--rbind) cp -a "$2/." "$3";;
esac`;
        standIns.umount = 'rm -rf "$2"/*';
    }
    for (const [name, script] of Object.entries(standIns)) {
        writeFileSync(join(dir, name), `#!/bin/sh\n${script}\n`);
        chmodSync(join(dir, name), 0o755);
    }
    const { path } = launcher;
    launcher.path = `${dir}:/usr/bin:/bin`;
    try {
        await use();
    } finally {
        launcher.path = path;
    }
    const launches = new Map<string, string[]>();
    for (const line of readFileSync(join(dir, "binds"), "utf8").trim().split("\n")) {
        const [, stage = "", kept = ""] = /^(\/dev\/shm\/[^/]+)\/\d+ (.*)$/.exec(line) ?? [];
        launches.set(stage, [...(launches.get(stage) ?? []), kept]);
    }
    return [...launches.values()];
}
