import { afterEach, describe, expect, it, setDefaultTimeout, spyOn } from "bun:test";
import {
    appendFileSync,
    existsSync,
    mkdirSync,
    mkdtempSync,
    readdirSync,
    readFileSync,
    realpathSync,
    rmSync,
    writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, relative } from "node:path";
import { connectionFilePath } from "@eidnara/opencode/shared/host-lifecycle/paths";
import { PayloadHost } from "../src/rust-runner/payload-host";
import { type PluginSession, readmeBind, runAll } from "./run-cross-harness-correction";

type Json = Record<string, any>;

/** The ids and the texts of the runs' one record, written by hand. */
const KEY = "mem_0123456789abcdef0123456789abcdef";
/** The id of a record that no run makes. */
const OTHER = "mem_fedcba9876543210fedcba9876543210";
const DECISION = "The qilvane exporter writes its frames to the queue marrow-one.";
const REVISION = "The qilvane exporter writes its frames to the queue tindle-two.";
const CORRECTION = "The qilvane exporter writes its frames to the queue brack-three.";
const README = readFileSync(join(import.meta.dir, "../../../README.md"), "utf8");
const VERSION = /run headless on `(\d+\.\d+\.\d+)`/.exec(README)?.[1] ?? "no version";

// One case starts some thirty programs one behind another.
setDefaultTimeout(90_000);

/** A call of the tool mode, as a fault reads it. */
interface Call {
    by: "harness" | "script";
    /** Whether the server's Bind maps the project. */
    isMapped: boolean;
    name: string;
    /** What the call states. */
    args: Json;
    /** The restarts of the run's daemon so far. */
    restarts: number;
}

/** What a scripted world does otherwise than a sound one. */
interface Fault {
    /** The daemon's restart, by its number, that ends nothing. */
    keepsAt?: number;
    /** What the tool mode answers in place of `answer`. */
    tools?: (answer: Json, call: Call) => Json;
    /** What the harness prints in place of a line of its stream, of which the model is not told. */
    stream?: (line: string) => string;
    /** The tool server's first text block is no JSON. */
    torn?: true;
    /** The line that the host's task prints. */
    task?: (used: Json) => Json;
    /** What a plugin's search prints, behind `restarts` restarts. */
    search?: (text: string, restarts: number) => string;
    /** The daemon's head of a session's first request. */
    head?: string;
    /** The system part of a session's first request. */
    system?: string;
    /** The action of a plugin's memory tool that is refused, and that leaves the store as it is. */
    refuses?: "create" | "revise";
    /** The first Find behind each start and restart of the daemon is not whole and names nothing. */
    opensLate?: true;
    /** The third-party harness makes each of its writes twice. */
    repeats?: true;
    /** The servers of the third-party harness's first event. */
    servers?: Json[];
    /** What the launcher's `stop` prints, with its exit status, and what its `restart` does. */
    stop?: string;
    restart?: string;
    /** The harness's install fails. */
    npmFails?: true;
    /** A signal comes during the plugin's first call. */
    aborts?: true;
}

const roots: string[] = [];
const { PATH, TMPDIR } = process.env;
afterEach(() => {
    Object.assign(process.env, { PATH, TMPDIR });
    if (TMPDIR === undefined) delete process.env.TMPDIR;
    for (const root of roots.splice(0)) rmSync(root, { recursive: true, force: true });
});

const OK = `echo '{"ok":true}'`;

/**
 * A directory with a payload whose launcher starts, restarts and stops nothing, and notes each start of itself. It writes
 * a daemon's id as the daemon does: a list of numbers.
 */
function payloadIn({ keepsAt, stop = OK, restart = OK }: Fault = {}) {
    const world = mkdtempSync(join(realpathSync(tmpdir()), "xw-"));
    roots.push(world);
    const file = (name: string, text: string, mode = 0o644) => {
        mkdirSync(dirname(join(world, name)), { recursive: true });
        writeFileSync(join(world, name), text, { mode });
    };
    file("starts", "");
    file("payload/payload-manifest.json", "{}\n");
    file("payload/payload/model/gte-modernbert-base-f32/manifest.json", "{}\n");
    const connection = `$XDG_DATA_HOME/${relative("/x", connectionFilePath("/x"))}`;
    file(
        "payload/payload/bin/eidnara-host",
        `#!/bin/sh
[ "$1" = gateway ] && exec '${join(world, "bin/gateway")}' "$@"
echo "$*" >> '${join(world, "starts")}'
[ "$1" = stop ] && { ${stop}; exit; }
count=$(grep -c ^restart '${join(world, "starts")}')
[ "$1 $count" = "restart ${keepsAt ?? "none"}" ] || {
    mkdir -p "$(dirname "${connection}")"
    echo "{\\"daemon_id\\":[$(($$ / 256)),$(($$ % 256))]}" > "${connection}"
}
[ "$1" = restart ] && { ${restart}; exit; }
${OK}
`,
        0o755,
    );
    return { world, payload: join(world, "payload"), file };
}

type Content = { category: string; summary: string; rationale: string };

/**
 * Makes the three runs in a world where stand-ins take the place of `npm`, the harness that it installs, the payload's
 * launcher, the reference example and the two plugins, over a list of one record's revisions in place of the store.
 * Returns the exit status, what the script printed, and the starts of the programs with the acts of the plugins.
 */
async function run(fault: Fault = {}) {
    const { world, payload, file } = payloadIn(fault);
    const starts = () => readFileSync(join(world, "starts"), "utf8").trimEnd().split("\n");
    const note = (line: string) => appendFileSync(join(world, "starts"), `${line}\n`);
    // The lines of `starts` ahead of the current run.
    let earlier = 0;
    const restarts = () =>
        starts()
            .slice(earlier)
            .filter((line) => line.startsWith("restart ")).length;
    const raw: string[][] = [];
    let store: Content[] = [];
    let registered: Json = {};
    /** The starts and restarts of a daemon behind which a first Find was answered. */
    const opened = new Set<string>();
    /** The id under which a plugin lists the record: its first one, and another behind each change. */
    const listed = () => (store.length === 1 ? KEY : `mem_${String(store.length).repeat(32)}`);
    const pair = () => ({ source: "memory", key: KEY, revision: store.length });

    const answered = (bind: Json, name: string, args: Json): Json => {
        const isMapped = bind.existing_project === true;
        const sources = [{ source: "memory", outcome: "complete", freshness: "current" }];
        const isHead = (named: Json) => named.key === KEY && named.revision === store.length;
        const changed = { outcome: "changed", key: KEY, revision: store.length };
        if (name === "memory_find")
            return {
                results: isMapped && store.length > 0 ? [{ ...pair(), label: "inferred" }] : [],
                sources,
            };
        if (name === "memory_read") {
            if (!isMapped) return { outcome: "missing" };
            return isHead(args) ? { outcome: "content", content: store.at(-1) } : changed;
        }
        if (args.correct && !isHead(args.correct)) return changed;
        store.push((args.put ?? args.correct).content);
        return { outcome: "written", key: KEY, revision: store.length };
    };
    const tools = (by: Call["by"], bind: Json, name: string, args: Json): Json => {
        const behind = `${earlier}:${restarts()}`;
        if (fault.opensLate && by === "script" && name === "memory_find" && !opened.has(behind)) {
            opened.add(behind);
            return { results: [], sources: [{ source: "memory", outcome: "unavailable" }] };
        }
        const answer = answered(bind, name, args);
        const isMapped = bind.existing_project === true;
        const given =
            fault.tools?.(answer, { by, isMapped, name, args, restarts: restarts() }) ?? answer;
        // A Find names as many results as it was asked for, and no more.
        return name === "memory_find"
            ? { ...given, results: given.results?.slice(0, args.limit) }
            : given;
    };

    /** The harness's headless run: it asks the scripted model until that calls nothing more. */
    const turn = async (model: string, wait: unknown): Promise<string> => {
        // The tool server takes 6 seconds here, the README's figure, and the run's first event comes behind its wait.
        const status = Number(wait) > 6000 ? "connected" : "pending";
        const servers = [{ name: "eidnara", status, source: "local" }];
        const events: Json[] = [{ type: "system", mcp_servers: fault.servers ?? servers }];
        const offered = ["Bash", "ToolSearch"];
        for (;;) {
            const messages = events.flatMap(({ message }) => (message ? [message] : []));
            const body = JSON.stringify({ messages, tools: offered.map((name) => ({ name })) });
            const asked = await fetch(`${model}/v1/messages`, { method: "POST", body });
            const { content } = (await asked.json()) as { content: Json[] };
            events.push({ message: { role: "assistant", content } });
            const { type, id, name, input } = content[0] as Json;
            if (type !== "tool_use") {
                const printed = events.map((event) => JSON.stringify(event));
                return printed.map((line) => fault.stream?.(line) ?? line).join("\n");
            }
            const tool = String(name).replace("mcp__eidnara__", "");
            if (tool === "ToolSearch")
                offered.push(...input.query.slice("select:".length).split(","));
            const { key, revision } = input.correct ?? input;
            const times = fault.repeats && tool === "memory_write" ? 2 : 1;
            for (let made = 1; made <= times; made += 1) {
                // A call that the harness makes again stands in its stream as a second call of the same id.
                if (made > 1) events.push({ message: { role: "assistant", content } });
                note(`the harness calls ${tool}${key ? ` of ${key} at ${revision}` : ""}`);
                const text =
                    tool === "ToolSearch"
                        ? "loaded"
                        : JSON.stringify(tools("harness", registered, tool, input));
                const result = {
                    type: "tool_result",
                    tool_use_id: id,
                    content: [{ type: "text", text }],
                };
                events.push({ message: { role: "user", content: [result] } });
            }
        }
    };

    /** What each program says, by its role and its arguments. */
    const programs: Record<string, (args: string[], asked: Json) => Json | Promise<Json>> = {
        npm(args) {
            store = [];
            earlier = starts().length;
            if (fault.npmFails) return { status: 1 };
            const bin = join(args[args.indexOf("--prefix") + 1] ?? "", "bin");
            mkdirSync(bin, { recursive: true });
            writeFileSync(join(bin, "claude"), program("claude"), { mode: 0o755 });
            return {};
        },
        async claude(args, { model, wait }) {
            if (args[0] === "--version") return { out: `${VERSION} (Claude Code)` };
            if (args[0] === "-p") return { out: await turn(model, wait) };
            registered = JSON.parse(args.at(-1) ?? "");
            return {};
        },
        gateway(args, { lines }) {
            const bind = JSON.parse(args.at(-1) ?? "");
            const replies = (lines as string[]).map((line) => {
                const { id, params } = JSON.parse(line);
                const answer = tools("script", bind, params.name, params.arguments);
                const content = [
                    { type: "text", text: fault.torn ? "{" : JSON.stringify(answer) },
                    { type: "text", text: "A sentence on the next step." },
                ];
                return JSON.stringify({ jsonrpc: "2.0", id, result: { content } });
            });
            return { out: replies.join("\n") };
        },
        task([state = ""]) {
            if (!existsSync(state)) {
                writeFileSync(state, String(store.length));
                return {
                    err: "resumed_task: half way; the state is in `task.json`\n",
                    holds: true,
                };
            }
            const isHead = readFileSync(state, "utf8") === String(store.length);
            const used = { ...pair(), label: "inferred", content: store.at(-1) };
            const line = { told: isHead ? "content" : "changed", ...used };
            return { out: JSON.stringify(fault.task?.(line) ?? line) };
        },
    };
    const server = Bun.serve({
        port: 0,
        hostname: "127.0.0.1",
        async fetch(request) {
            const asked = (await request.json()) as Json;
            const [role, ...args] = asked.args as [string, ...string[]];
            raw.push(args);
            const bind = role === "gateway" ? JSON.parse(args.at(-1) ?? "") : undefined;
            const isRepository = bind && existsSync(join(bind.directory, ".git"));
            const place = isRepository ? "a repository" : "no repository";
            if (role === "task") note(existsSync(args[0] ?? "") ? "task goes on" : "task begins");
            else note(bind ? `gateway of ${bind.workspace} in ${place}` : `${role} ${args[0]}`);
            return Response.json(await programs[role]?.(args, asked));
        },
    });
    const program = (role: string) =>
        `#!/bin/sh\nexec '${process.execPath}' '${join(world, "program.ts")}' ${role} "$@"\n`;
    file(
        "program.ts",
        `const args = process.argv.slice(2);
const lines = args[0] === "gateway" ? (await Bun.stdin.text()).trimEnd().split("\\n") : [];
const { ANTHROPIC_BASE_URL: model, CLAUDE_CODE_MCP_STARTUP_WAIT_MS: wait } = process.env;
const body = JSON.stringify({ args, lines, model, wait });
const said = await (await fetch("${server.url}", { method: "POST", body })).json();
process.stdout.write(said.out ?? "");
process.stderr.write(said.err ?? "");
if (said.holds) await Bun.stdin.text();
process.exitCode = said.status ?? 0;\n`,
    );
    file("bin/gateway", program("gateway"), 0o755);
    file("bin/npm", program("npm"), 0o755);
    file("example", program("task"), 0o755);
    mkdirSync(join(world, "t"));

    const stop = new AbortController();
    /** A plugin's session. Its first request holds the daemon's head alone, and its second the result as well. */
    const openPlugin = async (name: string): Promise<PluginSession> => ({
        async call(tool, input: Json) {
            note(`${name}: ${tool} ${input.action ?? input.query}`);
            const { category, content: summary } = input;
            if (fault.aborts) stop.abort(new Error("stopped by SIGTERM"));
            let result: string;
            if (tool === "eidnara_search") {
                const row = `id=${listed()} category=ARCHITECTURE source=eidnara_memory match=lexical trust=[labeled] (kept for search; no line of its own in <project-memory>)`;
                const text = `Found 1 result for "${input.query}":\n\n[1] [memory] score=1.00 ${row}\n  ${store.at(-1)?.summary}`;
                result = fault.search?.(text, restarts()) ?? text;
            } else if (input.action === fault.refuses) result = "Error: the memory tool refused";
            else if (input.action === "revise" && input.objectId !== listed())
                result = "Error: no such memory";
            else {
                store.push({ category, summary, rationale: "" });
                result = `{"objectId":"${listed()}"}`;
            }
            // A fault's head and system part stand in the first request alone.
            const sound = "<session-history></session-history>";
            const first = { system: fault.system, messages: [fault.head ?? sound] };
            return { result, sent: [first, { messages: [sound, result] }] };
        },
        end: async () => note(`${name} ends`),
    });

    Object.assign(process.env, { PATH: `${join(world, "bin")}:${PATH}`, TMPDIR: join(world, "t") });
    const quiet = ["log", "error", "warn"] as const;
    const spies = quiet.map((name) => spyOn(console, name).mockImplementation(() => undefined));
    const [, , warned] = spies;
    const lines: string[] = [];
    try {
        const print = (line: string) => lines.push(line);
        const example = join(world, "example");
        const parts = { payload, example, openPlugin, print, stop: stop.signal };
        const status = await runAll(parts);
        const left = readdirSync(join(world, "t"));
        const warnings = warned?.mock.calls.map(String) ?? [];
        return { status, lines, starts: starts(), raw, left, warnings };
    } finally {
        for (const spy of spies) spy.mockRestore();
        await server.stop(true);
    }
}

const FIRST = "OpenCode records, the tool-only harness corrects, in a repository";
const REVERSED = "the tool-only harness records, Pi corrects, in a repository";
const BARE = "OpenCode records, the tool-only harness corrects, in a directory with no repository";

/** What the steps of a run say behind the correction, which is the record's revision `last`. */
const behind = (last: number) => [
    `  step 4, the second restart: one record stands, at revision ${last}`,
    `  step 5, the reference example goes on: told \`changed\` of the first pair, it printed "${CORRECTION}"`,
    `  step 6, a new session of the plugin: its search gave "${CORRECTION}" as trust=[labeled], and its first request held no text of the record`,
    "  step 7, a second workspace: its Find named no result, and both pairs read `missing`",
];
const PLUGIN_FIRST = [
    `  step 1, the plugin records: OpenCode's memory tool wrote "${DECISION}"`,
    "  step 2, the first restart: one record stands, at revision 1",
    `  step 3, the tool-only harness corrects: OpenCode revised to "${REVISION}"; the harness found the record at revision 2, read that text and corrected it`,
    ...behind(3),
];
const HARNESS_FIRST = [
    `  step 1, the tool-only harness records: the harness's memory_write wrote "${DECISION}"`,
    "  step 2, the first restart: one record stands, at revision 1",
    `  step 3, the plugin corrects: Pi found "${DECISION}" by its search and corrected it`,
    ...behind(2),
];

/** The starts of the programs and the acts of `plugin` in one run, in order. */
function startsOf(plugin: string, place: string, record: string[], correct: string[]): string[] {
    const own = `gateway of ws-1 in ${place}`;
    return [
        ...["npm install", "claude --version", "start", own, ...record],
        ...["restart", own, "task begins", ...correct],
        ...["restart", own, "task goes on"],
        ...[`${plugin}: eidnara_search qilvane exporter`, `${plugin} ends`],
        ...[own, `gateway of another-workspace in ${place}`, "stop"],
    ];
}
const turnOf = (...tools: string[]) => [
    ...["claude mcp", "claude -p"],
    ...["ToolSearch", ...tools].map((tool) => `the harness calls ${tool}`),
];
const revisedBy = (plugin: string) => [
    ...[`${plugin}: eidnara_search qilvane exporter`, `${plugin}: eidnara_memory revise`],
    `${plugin} ends`,
];
const pluginFirstIn = (place: string) =>
    startsOf(
        "OpenCode",
        place,
        ["OpenCode: eidnara_memory create", "OpenCode ends"],
        [
            ...revisedBy("OpenCode"),
            ...turnOf("memory_find", `memory_read of ${KEY} at 2`, `memory_write of ${KEY} at 2`),
        ],
    );

/** The verdict of each run in short: `passed`, or the place at which it failed. */
const verdictsOf = (lines: string[]) =>
    lines.flatMap(
        (line) => /^(?:passed|FAILED at (?:the setup|(?:behind )?step \d))/.exec(line)?.[0] ?? [],
    );

describe("the three runs in a scripted world", () => {
    it("pass, each with its seven steps in order and one verdict, and say once what two principals read", async () => {
        const { status, lines, starts, raw, left } = await run();
        const [task, principals, ...rest] = lines;
        expect(task).toBe(
            "The host's task is the example `resumed_task`; it stands in the place of another system's host.",
        );
        expect(principals).toStartWith(
            "Two principals of one workspace read each other's memory, also where they map one repository.",
        );
        expect(rest).toEqual([
            ...[`${FIRST}:`, ...PLUGIN_FIRST, `passed: ${FIRST}`],
            ...[`${REVERSED}:`, ...HARNESS_FIRST, `passed: ${REVERSED}`],
            ...[`${BARE}:`, ...PLUGIN_FIRST, `passed: ${BARE}`],
        ]);
        expect({ status, left }).toEqual({ status: 0, left: [] });
        const payloadLeftOut = starts.map((line) => line.replace(/ --payload-dir .*/, ""));
        expect(payloadLeftOut).toEqual([
            ...pluginFirstIn("a repository"),
            ...startsOf("Pi", "a repository", turnOf("memory_write"), revisedBy("Pi")),
            ...pluginFirstIn("no repository"),
        ]);
        // The launcher's own lines stand whole in `starts`, and every other program's arguments in `raw`.
        expect(raw.length).toBeGreaterThan(20);
        expect(JSON.stringify([starts, raw])).not.toContain("--seed");
    });

    it("bind every reader to the project's directory, and the second workspace to the same one unmapped", async () => {
        const { raw } = await run();
        const binds = raw.flatMap((args) => {
            const at = args.indexOf("--tools");
            return at < 0 ? [] : [JSON.parse(args[at + 1] ?? "")];
        });
        const launch = {
            ...{ request_id: "launch", versions: [1, 2], workspace: "ws-1", principal: "me" },
            ...{ host_session: "tools-1", sources: ["memory"] },
            ...{ operations: ["find", "read", "write"], directory: expect.any(String) },
        };
        const mapped = { ...launch, existing_project: true };
        const other = { ...launch, workspace: "another-workspace" };
        // Six in each run: the registration, the looks behind the start and each restart, and the two of the last step.
        expect(binds).toHaveLength(18);
        for (let at = 0; at < binds.length; at += 6) {
            const own = binds.slice(at, at + 6);
            expect(own).toEqual([mapped, mapped, mapped, mapped, mapped, other]);
            expect(new Set(own.map(({ directory }) => directory)).size).toBe(1);
        }
    });

    const all = (verdict: string) => [verdict, verdict, verdict];
    /** Where the runs of the plugin's record fail and the reversed one passes. */
    const pluginFirst = (verdict: string) => [verdict, "passed", verdict];
    const onFind =
        (when: Partial<Call>, results: (stated: Json[]) => Json[] | undefined): Fault["tools"] =>
        (answer, call) =>
            call.name === "memory_find" &&
            Object.entries(when).every(([name, value]) => call[name as keyof Call] === value)
                ? { ...answer, results: results(answer.results) }
                : answer;
    const twice = (results: Json[]) => [...results, { ...results[0], key: `${KEY}2` }];

    it.each<[string, Fault, string[], string]>([
        [
            "the store holds a record ahead of the first step",
            {
                tools: onFind({ restarts: 0, by: "script" }, () => [
                    { source: "memory", key: KEY, revision: 1 },
                ]),
            },
            all("FAILED at the setup"),
            "the records that stand",
        ],
        [
            "a Find names no list of results ahead of the first step",
            { tools: onFind({ restarts: 0, by: "script" }, () => undefined) },
            all("FAILED at the setup"),
            "the records that stand: read undefined",
        ],
        [
            "the tool server's answer is no JSON",
            { torn: true },
            all("FAILED at the setup"),
            'the tool server replied {"jsonrpc"',
        ],
        [
            "the plugin's memory tool records nothing",
            { refuses: "create" },
            pluginFirst("FAILED at step 1"),
            "returned no object",
        ],
        [
            "a restart ends no daemon",
            { keepsAt: 1 },
            ["FAILED at step 2", "passed", "passed"],
            "the daemon was not restarted",
        ],
        [
            "the decision is lost behind the first restart",
            { tools: onFind({ restarts: 1, by: "script" }, () => []) },
            all("FAILED at step 2"),
            "the records that stand: read []",
        ],
        [
            "the harness does not find the decision",
            { tools: onFind({ by: "harness" }, () => []) },
            pluginFirst("FAILED at step 3"),
            "the harness's calls",
        ],
        [
            "the plugin's revision is refused",
            { refuses: "revise" },
            all("FAILED at step 3"),
            "returned no object",
        ],
        [
            "the harness finds a second record beside the decision",
            { tools: onFind({ by: "harness" }, twice) },
            pluginFirst("FAILED at step 3"),
            "the pairs of the harness's Find",
        ],
        [
            "the harness's correction is answered under another key",
            {
                tools: (answer, { name }) =>
                    name === "memory_write" && answer.revision > 1
                        ? { ...answer, key: OTHER }
                        : answer,
            },
            pluginFirst("FAILED at step 3"),
            "the write's answer",
        ],
        [
            "the harness prints its Find without the reports that the model was given",
            { stream: (line) => line.replace(/,\\"sources\\":\[.*?\]/, "") },
            pluginFirst("FAILED at step 3"),
            "the outcome and the pairs of the harness's Find: read [null",
        ],
        [
            "the harness's Find reports another source alone",
            {
                tools: (answer, { name, by }) =>
                    name === "memory_find" && by === "harness"
                        ? { ...answer, sources: [{ ...answer.sources[0], source: "other" }] }
                        : answer,
            },
            pluginFirst("FAILED at step 3"),
            "the harness's calls",
        ],
        [
            "the plugin's revision raised the revision and kept the text",
            {
                tools: (answer, { name, by }) =>
                    name === "memory_read" && by === "harness"
                        ? { ...answer, content: { ...answer.content, summary: DECISION } }
                        : answer,
            },
            pluginFirst("FAILED at step 3"),
            "the harness's Read at revision 2",
        ],
        [
            "the correction is not found behind the second restart",
            { tools: onFind({ restarts: 2, isMapped: true }, () => []) },
            all("FAILED at step 4"),
            "the records that stand: read []",
        ],
        [
            "the correction is lost behind the second restart, and the revision ahead of it stands",
            {
                tools: onFind({ restarts: 2, by: "script", isMapped: true }, (stated) =>
                    stated.map((named) => ({ ...named, revision: named.revision - 1 })),
                ),
            },
            all("FAILED at step 4"),
            "the records that stand",
        ],
        [
            "the correction leaves two heads",
            { tools: onFind({ restarts: 2, isMapped: true }, twice) },
            all("FAILED at step 4"),
            "the records that stand",
        ],
        [
            "the example is answered `content` at the first pair",
            { task: (used) => ({ ...used, told: "content" }) },
            all("FAILED at step 5"),
            "the task's line",
        ],
        [
            "the example prints the correction under its first pair",
            { task: (used) => ({ ...used, revision: 1 }) },
            all("FAILED at step 5"),
            "the task's line",
        ],
        [
            "the example prints the decision",
            { task: (used) => ({ ...used, content: { ...used.content, summary: DECISION } }) },
            all("FAILED at step 5"),
            "the task's line",
        ],
        [
            "a new session's search does not find the correction",
            { search: (text, restarts) => (restarts < 2 ? text : "No results found.") },
            all("FAILED at step 6"),
            "the texts of the plugin's search: read []",
        ],
        [
            "a new session's search gives the decision beside the correction",
            {
                search: (text, restarts) =>
                    restarts < 2
                        ? text
                        : `${text}\n\n${text.split("\n\n")[1]?.replace(CORRECTION, DECISION)}`,
            },
            all("FAILED at step 6"),
            "the texts of the plugin's search",
        ],
        ...[
            ["no label", " trust=[labeled]", ""],
            ["the word of the contract's label", "(kept", "(inferred; kept"],
        ].map(([what, stated = "", other = ""]): [string, Fault, string[], string] => [
            `a new session's search gives the correction ${what}`,
            {
                search: (text, restarts) => (restarts < 2 ? text : text.replace(stated, other)),
            },
            all("FAILED at step 6"),
            "another label",
        ]),
        ...[DECISION, REVISION, CORRECTION].map((text): [string, Fault, string[], string] => [
            `a new session's block holds "${text}"`,
            { head: `<session-history></session-history><project-memory>\n1: ${text}` },
            all("FAILED at step 6"),
            "the record's texts in the session's first request",
        ]),
        [
            "a new session's system part holds the correction",
            { system: `<project-memory>\n1: ${CORRECTION}` },
            all("FAILED at step 6"),
            "the record's texts in the session's first request",
        ],
        [
            "a new session's first request has nothing from the daemon",
            { head: "" },
            all("FAILED at step 6"),
            "no head from the daemon",
        ],
        [
            "the second workspace finds the record",
            {
                tools: onFind({ isMapped: false }, () => [
                    { source: "memory", key: KEY, revision: 3 },
                ]),
            },
            all("FAILED at step 7"),
            "the second workspace's answers",
        ],
        [
            "the second workspace's Find reports another source alone",
            {
                tools: (answer, { name, isMapped }) =>
                    name === "memory_find" && !isMapped
                        ? { ...answer, sources: [{ ...answer.sources[0], source: "other" }] }
                        : answer,
            },
            all("FAILED at step 7"),
            "the second workspace's answers",
        ],
        [
            "the second workspace's memory is not searched",
            {
                tools: (answer, { name, isMapped }) =>
                    name === "memory_find" && !isMapped
                        ? {
                              ...answer,
                              sources: [{ ...answer.sources[0], reaches_no_memory: true }],
                          }
                        : answer,
            },
            all("FAILED at step 7"),
            "the second workspace's answers",
        ],
        [
            "the second workspace's Find names no list of results",
            { tools: onFind({ isMapped: false }, () => undefined) },
            all("FAILED at step 7"),
            "the second workspace's answers",
        ],
        [
            "the second workspace is told of a change at the record's first pair",
            {
                tools: (answer, { name, isMapped, args }) =>
                    name === "memory_read" && !isMapped && args.revision === 1
                        ? { outcome: "changed", key: KEY, revision: 2 }
                        : answer,
            },
            all("FAILED at step 7"),
            "the second workspace's answers",
        ],
        [
            "the second workspace's Find is not whole",
            {
                tools: (answer, { name, isMapped }) =>
                    name === "memory_find" && !isMapped
                        ? { ...answer, sources: [{ source: "memory", outcome: "unavailable" }] }
                        : answer,
            },
            all("FAILED at step 7"),
            "the second workspace's answers",
        ],
        [
            "the second workspace reads the record",
            {
                tools: (answer, { name, isMapped }) =>
                    name === "memory_read" && !isMapped ? { outcome: "content" } : answer,
            },
            all("FAILED at step 7"),
            "the second workspace's answers",
        ],
        [
            "no workspace reads the record",
            {
                tools: (answer, { name, by }) =>
                    name === "memory_read" && by === "script" ? { outcome: "missing" } : answer,
            },
            all("FAILED at step 7"),
            "the first workspace's answers",
        ],
    ])("fail at their step where %s", async (_name, fault, verdicts, says) => {
        const { status, lines, left } = await run(fault);
        expect({ status, left, verdicts: verdictsOf(lines) }).toEqual({
            status: 1,
            left: [],
            verdicts,
        });
        const [first] = lines.filter((line) => line.startsWith("FAILED"));
        expect(first).toContain(says);
        expect(first).toEndWith(`(${FIRST})`);
    });

    it.each([
        { sources: undefined },
        { sources: null },
        { sources: [] },
    ])("end at the first Find whose reports are %p, which no later one covers", async (reports) => {
        let finds = 0;
        const { status, left, lines } = await run({
            tools: (answer, { name }) => {
                finds += name === "memory_find" ? 1 : 0;
                return name === "memory_find" && finds === 1 ? { ...answer, ...reports } : answer;
            },
        });
        expect({ status, left }).toEqual({ status: 1, left: [] });
        expect(verdictsOf(lines)).toEqual(["FAILED at the setup", "passed", "passed"]);
        expect(lines.find((line) => line.startsWith("FAILED"))).toContain(
            "a Find reports no memory",
        );
    });

    it("write no correction by the harness where its own Find holds no reports", async () => {
        const { lines, starts } = await run({
            tools: (answer, { name, by }) =>
                name === "memory_find" && by === "harness"
                    ? { ...answer, sources: undefined }
                    : answer,
        });
        expect(verdictsOf(lines)).toEqual(pluginFirst("FAILED at step 3"));
        // The one write is the record of the reversed run, which asks no Find ahead of it. A keyed call names its pair.
        const made = starts.filter((line) => /^the harness calls memory_(read|write)/.test(line));
        expect(made).toEqual(["the harness calls memory_write"]);
    });

    it.each<[string, Fault, string[]]>([
        [
            "the harness's write is refused",
            {
                tools: (answer, { name }) =>
                    name === "memory_write" ? { refusal: "record_protected" } : answer,
            },
            ["FAILED at step 3", "FAILED at step 1", "FAILED at step 3"],
        ],
        [
            "the harness's write is answered at the revision behind the one that it made",
            {
                tools: (answer, { name }) =>
                    name === "memory_write" ? { ...answer, revision: answer.revision + 1 } : answer,
            },
            ["FAILED at step 3", "FAILED at step 1", "FAILED at step 3"],
        ],
        [
            "the harness makes its write twice",
            { repeats: true },
            ["FAILED at step 3", "FAILED at step 1", "FAILED at step 3"],
        ],
        [
            "the harness's write is answered `unavailable`",
            {
                tools: (answer, { name }) =>
                    name === "memory_write" ? { ...answer, outcome: "unavailable" } : answer,
            },
            ["FAILED at step 3", "FAILED at step 1", "FAILED at step 3"],
        ],
        [
            "the harness reads its server as pending",
            { servers: [{ name: "eidnara", status: "pending", source: "local" }] },
            ["FAILED at step 3", "FAILED at step 1", "FAILED at step 3"],
        ],
    ])("fail where %s, at the step in which the harness writes", async (_name, fault, verdicts) => {
        const { status, lines } = await run(fault);
        expect({ status, verdicts: verdictsOf(lines) }).toEqual({ status: 1, verdicts });
    });

    it("pass where the store opens behind the daemon's start, and the first Find there is not whole", async () => {
        const { status, lines } = await run({ opensLate: true });
        expect({ status, verdicts: verdictsOf(lines) }).toEqual({
            status: 0,
            verdicts: all("passed"),
        });
    });

    it("have the harness read and correct by the pair of its own Find, where that names another record", async () => {
        const found = [{ source: "memory", key: OTHER, revision: 7 }];
        const { lines, starts } = await run({ tools: onFind({ by: "harness" }, () => found) });
        expect(verdictsOf(lines)).toEqual(pluginFirst("FAILED at step 3"));
        const stated = starts.filter((line) => / of mem_/.test(line));
        const own = [`memory_read of ${OTHER} at 7`, `memory_write of ${OTHER} at 7`];
        expect(stated).toEqual([...own, ...own].map((call) => `the harness calls ${call}`));
    });

    it("fail behind the last step, and keep the data root by name, where no stop is confirmed", async () => {
        const { status, lines, left, warnings } = await run({ stop: "exit 1" });
        const verdicts = all("FAILED at behind step 7");
        expect({ status, verdicts: verdictsOf(lines) }).toEqual({ status: 1, verdicts });
        expect(left).toHaveLength(3);
        for (const name of left)
            expect(
                warnings.filter((line) => line.includes(`/${name}/data still stands`)),
            ).toHaveLength(1);
    });

    it("fail at the setup, and leave nothing, where the harness is not installed", async () => {
        const { status, lines, starts, left, warnings } = await run({ npmFails: true });
        const failed = lines.filter((line) => line.startsWith("FAILED at the setup: "));
        expect(failed).toHaveLength(3);
        const installs = ["npm install", "npm install", "npm install"];
        expect({ status, starts, left, warnings }).toEqual({
            status: 1,
            starts: installs,
            left: [],
            warnings: [],
        });
    });

    it("end behind the step under way, with the daemon stopped, where a signal comes", async () => {
        const { status, lines, starts, left } = await run({ aborts: true });
        expect({ status, left, last: starts.at(-1) }).toEqual({
            status: 1,
            left: [],
            last: "stop",
        });
        expect(lines.at(-1)).toBe(
            `FAILED at behind step 1, the plugin records: stopped by SIGTERM (${FIRST})`,
        );
        expect(verdictsOf(lines)).toHaveLength(1);
    });
});

it("takes the bind from the README's one launch that maps a project", () => {
    const launch = /^eidnara-host gateway --tools '.*"existing_project":true\}'$/m;
    expect(readmeBind("/a b", README)).toMatchObject({ directory: "/a b", existing_project: true });
    for (const other of ["", "$&\n$&"])
        expect(() => readmeBind("/a", README.replace(launch, other))).toThrow("no single launch");
});

it("restarts the payload's daemon by the payload of its start, on the data root as it stands", async () => {
    const { world, payload } = payloadIn();
    const data = join(world, "data");
    const host = PayloadHost.start(data, payload);
    const daemon = () => JSON.parse(readFileSync(host.connectionFile, "utf8")).daemon_id;
    const before = daemon();
    writeFileSync(join(data, "record"), "one record");
    host.restart();
    expect(daemon()).not.toEqual(before);
    expect(readFileSync(join(data, "record"), "utf8")).toBe("one record");
    const starts = () => readFileSync(join(world, "starts"), "utf8").trimEnd().split("\n");
    // The digest of `{}`, by `printf '{}' | sha256sum`.
    const digest = "44136fa355b3678a1146ad16f7e8649e94fb4fc21fe77e8310c060f61caaff8a";
    const launch = `--payload-dir ${payload} --payload-manifest-digest ${digest}`;
    expect(starts()).toEqual([`start ${launch}`, `restart ${launch}`]);
    await host.stop();
    expect(existsSync(data)).toBe(false);
});

it.each([
    ["answers `ok: false`", `echo '{"ok":false}'`],
    ["prints `ok: true` and ends with status 3", `echo '{"ok":true}'; exit 3`],
])("fails where the launcher's restart %s", async (_name, restart) => {
    const { world, payload } = payloadIn({ restart });
    const host = PayloadHost.start(join(world, "data"), payload);
    expect(() => host.restart()).toThrow("did not restart");
    await host.stop();
});
