import { describe, expect, it } from "bun:test";
import {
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
import { managedSubtreePath } from "@eidnara/opencode/shared/host-lifecycle/paths";
import {
    type Answers,
    checks,
    difference,
    expectedAnswers,
    givenFor,
    nextCall,
    offeredRevision,
    output,
    passes,
    piecesRow,
    readmeCommands,
    readRun,
    roundTripCase,
    scriptedAnswer,
    shown,
    tableRow,
    textsOf,
    writtenPair,
} from "./run-tool-only-harness";

const KEY = "mem_0123456789abcdef0123456789abcdef";
const FIND = "mcp__eidnara__memory_find";
const READ = "mcp__eidnara__memory_read";
const WRITE = "mcp__eidnara__memory_write";
const REPO_ROOT = join(import.meta.dir, "../../..");
const README = readFileSync(join(REPO_ROOT, "README.md"), "utf8");
/** The version in the README's row of the harness, read by the row's ruled words. */
const VERSION = /run headless on `(\d+\.\d+\.\d+)`/.exec(README)?.[1] ?? "no version";

/** The answers a daemon gives for the case's memory at revision 7, written by hand from the contract. */
const FOUND = `{"request_id":"call-1","results":[{"source":"memory","key":"${KEY}","revision":7,"label":"inferred"}],"sources":[{"source":"memory","outcome":"complete","freshness":"current"}]}`;
const CONTENT = `{"request_id":"call-2","outcome":"content","revision":7,"content":{"category":"DECISION","summary":"echo foxtrot","rationale":"the memory the round trip reads back"},"provenance":{"source_kind":"assistant","lineage":"round-trip","label":"inferred","scope":"workspace"}}`;

/** The calls the scripted model makes for the case, written by hand. */
const LOAD_CALL = { id: "load", name: "ToolSearch", input: { query: `select:${FIND},${READ}` } };
const FIND_CALL = {
    id: "find",
    name: FIND,
    input: { query: "echo", sources: ["memory"], limit: 5 },
};
const READ_CALL = { id: "read", name: READ, input: { source: "memory", key: KEY, revision: 7 } };

describe("the release's case", () => {
    const text = readFileSync(
        join(REPO_ROOT, "crates/portable-conformance/fixtures/round-trip.json"),
        "utf8",
    );

    it.each([
        ["another count", '"count": 1', '"count": 2'],
        ["another memory in the Find", '"includes": ["kept"]', '"includes": ["other"]'],
        ["another memory in the Read", '"memory": "kept"}}}', '"memory": "other"}}}'],
        ["a label", '"count": 1', '"count": 1, "labels": {"kept": "inferred"}'],
        ["a second step of one kind", '{"workspace": {"name": "a"}},', '{"put": {"memory": "x"}},'],
    ])("is refused where it asks for %s", (_name, stated, other) => {
        expect(() => roundTripCase(text)).not.toThrow();
        expect(() => roundTripCase(text.replace(stated, other))).toThrow("more than this script");
    });
});

describe("the verdict of a run", () => {
    const good: Answers = { find: FOUND, read: CONTENT };
    /** Each check's answer, then what the script's exit status is made of. */
    const verdict = (harness: Partial<Answers>, reference: Partial<Answers>) => {
        const held = checks(
            expectedAnswers(roundTripCase(), KEY, 7),
            { ...good, ...harness },
            { ...good, ...reference },
        );
        return [...Object.values(held), passes(held)];
    };

    it("passes the case's expectation, whatever ids the two clients' answers carry", () => {
        expect(verdict({}, { find: FOUND.replace("call-1", "c2") })).toEqual([true, true, true]);
        const longest = { read: CONTENT.replace("call-2", "c".repeat(128)) };
        expect(verdict({}, longest)).toEqual([true, true, true]);
    });

    it("passes where the harness hands on the next steps beside the answer, and not where the reference client does", () => {
        const told = (answer: string) => answer.replace(/}$/, ',"next_steps":["Read it."]}');
        const withSteps = { find: told(FOUND), read: told(CONTENT) };
        expect(verdict(withSteps, {})).toEqual([true, true, true]);
        expect(verdict({}, withSteps)).toEqual([true, false, false]);
        const relabelled = { find: withSteps.find.replace("inferred", "disputed") };
        expect(verdict(relabelled, {})).toEqual([true, false, false]);
    });

    it.each([
        ["an empty result list", { find: FOUND.replace(/"results":\[.*?\]/, '"results":[]') }],
        [
            "a report that reads partial",
            { find: FOUND.replace('"complete"', '"partial","gap":"scan_bound"') },
        ],
        ["content of another revision", { read: CONTENT.replace('"revision":7', '"revision":8') }],
        ["another key", { find: FOUND.replace(KEY, KEY.replace("0", "f")) }],
        ["another text", { read: CONTENT.replace("echo foxtrot", "echo") }],
        ["another writer", { read: CONTENT.replace('"assistant"', '"user"') }],
        ["a Find with no id", { find: FOUND.replace('"request_id":"call-1",', "") }],
        ["a Read whose id is no text", { read: CONTENT.replace('"call-2"', "2") }],
        ["a Find whose id is the empty text", { find: FOUND.replace("call-1", "") }],
        ["a Read whose id has 129 bytes", { read: CONTENT.replace("call-2", "c".repeat(129)) }],
    ])("fails for %s, in both clients or in one", (_name, answers) => {
        expect(verdict(answers, answers)).toEqual([false, true, false]);
        expect(verdict({}, answers)).toEqual([true, false, false]);
    });

    it("fails for a text that is no JSON, also where both clients give the same", () => {
        for (const read of ["The call was denied.", ""]) {
            expect(verdict({ read }, { read })).toEqual([false, false, false]);
            expect(verdict({}, { read })).toEqual([true, false, false]);
        }
    });

    it("fails where the two clients read another label", () => {
        const labelled = { find: FOUND.replace("inferred", "disputed") };
        expect(verdict({}, labelled)).toEqual([true, false, false]);
    });
});

it("prints an answer whole, and no handle that stands in one", () => {
    expect(JSON.parse(shown(FOUND))).toEqual(JSON.parse(FOUND));
    expect(JSON.parse(shown(CONTENT))).toEqual(JSON.parse(CONTENT));
    const partial = FOUND.replace('"complete"', '"partial","gap":"scan_bound"');
    for (const failed of [partial, '{"request_id":"call-2","refusal":"unavailable"}']) {
        expect(JSON.parse(shown(failed))).toEqual(JSON.parse(failed));
    }
    expect(shown(FOUND.replace('"results"', '"handle":"SENTINEL","results"'))).not.toContain(
        "SENT",
    );
    expect(shown('{"request_id":"b","version":1,"handle":"SENTINEL"}')).toBe('{"request_id":"b"}');
    expect(shown("SENTINEL")).toBe("no JSON");
});

/** A result as a message of the harness holds it. */
const result = (tool_use_id: string, content: unknown, is_error?: boolean) => ({
    type: "tool_result",
    tool_use_id,
    content,
    is_error,
});
const text = (value: string) => ({ type: "text", text: value });
const LOADED = result("load", [{ type: "tool_reference", tool_name: FIND }]);

/** The registered server as a run's first event reads it, and the two sides' messages. */
const server = { name: "eidnara", status: "connected", source: "local" };
const uses = (call: object) => ({ role: "assistant", content: [{ type: "tool_use", ...call }] });
const reply = (block: object) => ({ role: "user", content: [block] });
/** The event stream of a run: the first event with its servers, one event a message, and the last one. */
const streamOf = (servers: unknown, messages: object[], last: object = {}) =>
    [{ type: "system", mcp_servers: servers }, ...messages.map((message) => ({ message })), last]
        .map((event) => JSON.stringify(event))
        .join("\n");
/** The revision that the tool server serves and the harness negotiates. The scripted client offers another one. */
const NEGOTIATED = "2025-11-25";
/** The launch's line, which stands first in the entry where the harness keeps the tool server's log. */
const BOUND = '{"event":"answered","outcome":"bound"}\n';
/** That entry with the server's `initialize` line behind it. */
const logged = (offered: string) =>
    JSON.stringify({
        error: `${BOUND}{"event":"initialize","offered":${offered},"served":"${NEGOTIATED}"}\n`,
    });
/** That entry where it was written ahead of the `initialize` line. */
const LAUNCHED = JSON.stringify({ error: BOUND });
/** The whole file then, with an entry of the harness's own. */
const UNOPENED = `${LAUNCHED}\n${JSON.stringify({
    debug: `Connection established: {"negotiatedProtocolVersion":"${NEGOTIATED}"}`,
})}`;

describe("the scripted answers", () => {
    const answer = (tools: string[], ...content: unknown[]) => {
        const body = {
            tools: tools.map((name) => ({ name })),
            messages: [{ role: "user", content }],
        };
        const { content: calls, text } = scriptedAnswer(body, roundTripCase().find);
        const { type, ...call } = (calls?.[0] ?? {}) as { type?: string };
        return type === "tool_use" ? call : text;
    };

    it("calls Find at once where the first request holds the two names", () => {
        expect(answer(["Bash", "ToolSearch", FIND, READ])).toEqual(FIND_CALL);
    });

    it("loads the two tools first where a request offers ToolSearch without them, and once", () => {
        expect(answer(["Bash", "ToolSearch"])).toEqual(LOAD_CALL);
        expect(answer(["Bash", "ToolSearch", FIND, READ], LOADED)).toEqual(FIND_CALL);
        expect(answer(["Bash", "ToolSearch"], LOADED)).toBe("Done.");
    });

    it("reads the Find's first result, from a text or a list, and calls nothing more behind the Read", () => {
        const second = `{"source":"memory","key":"other","revision":9}`;
        const two = FOUND.replace("}],", `},${second}],`);
        expect(JSON.parse(two).results).toHaveLength(2);
        expect(answer([FIND, READ], LOADED, result("find", two))).toEqual(READ_CALL);
        const list = [text(FOUND), text("Read the results you need.")];
        expect(answer([FIND, READ], result("find", list))).toEqual(READ_CALL);
        const both = [result("find", FOUND), result("read", CONTENT)];
        expect(answer([FIND, READ], ...both)).toBe("Done.");
    });

    it("calls nothing behind a Find that failed or names no result", () => {
        for (const found of ['{"results":[]}', '{"refusal":"unavailable"}', "permission denied"])
            expect(answer([FIND, READ], result("find", found))).toBe("Done.");
        expect(answer([FIND, READ], result("find", FOUND, true))).toBe("Done.");
    });

    it("calls nothing for a request of the harness's own", () => {
        expect(answer(["Bash"])).toBe("Done.");
        expect(answer(["Bash", FIND])).toBe("Done.");
        expect(answer(["Bash", READ])).toBe("Done.");
        expect(answer([FIND, READ], result("other", "text"))).toBe("Done.");
        expect(answer(["ToolSearch"], result("other", "text"))).toBe("Done.");
        expect(scriptedAnswer({}, roundTripCase().find).text).toBe("Done.");
    });
});

describe("the table", () => {
    /** The native host's line for the same Read, under an id of its own. */
    const native = CONTENT.replace("call-2", "native");

    it("names what stands beside an answer that the model was given whole", () => {
        const steps = ["Use it.", "inferred: a\nclaim"];
        const line = CONTENT.replace(/}$/, `,"next_steps":${JSON.stringify(steps)}}`);
        const named = ["Use it.", "inferred: a claim"];
        for (const given of [[line], [line, ...steps]])
            expect(difference(native, given)).toEqual({ same: true, named });
        expect(difference(native, [CONTENT])).toEqual({ same: true, named: [] });
        // What the harness says beside the answer is a difference too.
        const noted = textsOf([reply(result("read", [line, "cut"].map(text), true))], "read");
        const beside = ["BESIDE IT: cut", "BESIDE IT: MARKED AS AN ERROR"];
        expect(difference(native, noted)).toEqual({ same: true, named: [...named, ...beside] });
        const joined = textsOf([reply(result("read", `${line}\ncut`, true))], "read");
        expect(difference(native, joined)).toEqual({ same: true, named: [...named, ...beside] });
        // A native host is given no such member.
        expect(difference(line, [line]).same).toBe(false);
    });

    it.each([
        ["a file's path in its place", ["Output saved to: /t/read.json"]],
        ["an answer without its label", [CONTENT.replace('"label":"inferred",', "")]],
        ["an answer behind another text", ["Use it.", CONTENT]],
        ["no result", []],
    ] as [string, string[]][])("says NOT GIVEN for %s", (_name, texts) => {
        const { same, named } = difference(native, texts);
        expect([same, named[0]]).toEqual([false, "NOT GIVEN"]);
    });

    it("holds a row by the word it begins with as well, so that two lost answers are no content", () => {
        const lost = '{"request_id":"native","outcome":"unavailable"}';
        expect(tableRow("content", lost, [lost]).held).toBe(false);
        expect(tableRow("content", native, [lost]).held).toBe(false);
        const line = "| unavailable: a | unavailable, 47 bytes | yes |  |";
        expect(tableRow("unavailable: a", lost, [lost])).toEqual({ line, held: true });
        const refused = '{"request_id":"native","refusal":"malformed_request"}';
        const shown = "| content: a | malformed_request, 53 bytes | yes |  |";
        expect(tableRow("content: a", refused, [refused])).toEqual({ line: shown, held: false });
    });

    it("holds a record to the text that was written, so that one cut on both sides is no whole one", () => {
        const { content } = JSON.parse(CONTENT);
        expect(tableRow("content", native, [CONTENT], content).held).toBe(true);
        const longer = { ...content, rationale: `${content.rationale} in full` };
        for (const written of [longer, undefined]) {
            const { line, held } = tableRow("content", native, [CONTENT], written);
            expect(held).toBe(false);
            expect(line).toContain("| NO | NOT THE TEXT WRITTEN");
        }
    });

    it("holds a record in pieces to each piece of the native host's, and the joined texts to what was written", () => {
        const of = (id: string, a: string, b: string) =>
            `{"request_id":"${id}","outcome":"piece","piece":{"summary":"${a}","rationale":"${b}"}}`;
        const native = [of("n", "a la", ""), of("n", "ntern", "why")];
        const given = [[of("c-1", "a la", "")], [of("c-2", "ntern", "why")]];
        const written = { summary: "a lantern", rationale: "why" };
        const held = (...of: Parameters<typeof piecesRow>) => piecesRow(...of).held;
        expect(held("piece", native, given, written)).toBe(true);
        expect(held("piece", native, given, { ...written, rationale: "why not" })).toBe(false);
        expect(held("piece", native, [["a path"], ...given.slice(1)], written)).toBe(false);
    });

    it("looks each call up in every request, as the first that holds its result gave it", () => {
        const found = reply(result("find", FOUND));
        const cleared = reply(result("find", "[cleared]"));
        const requests = [[], [found], [found, reply(result("read", CONTENT))], [cleared]];
        const given = ["find", "read", "missing"].map((id) => givenFor(id, requests));
        expect(given).toEqual([[FOUND], [CONTENT], []]);
    });

    it("sends a write again as it was while the store opens, and no other answer", async () => {
        const sent: string[] = [];
        const answers = (...words: string[]) => {
            sent.length = 0;
            return async (operation: string, body: object) => {
                sent.push(JSON.stringify([operation, body]));
                return `{"outcome":"${words[sent.length - 1]}","key":"k","revision":3}`;
            };
        };
        const form = { retire: { key: "k", revision: 2 } };
        const pair = await writtenPair(answers("unavailable", "unavailable", "written"), form);
        expect(pair).toEqual({ key: "k", revision: 3 });
        expect([sent.length, new Set(sent).size]).toEqual([3, 1]);
        await expect(writtenPair(answers("denied", "written"), form)).rejects.toThrow("denied");
        expect(sent).toHaveLength(1);
    });

    it("makes each call once and in order, the loading call first where the names are held back", () => {
        const made = (tools: string[], ...results: object[]) => {
            const body = {
                tools: tools.map((name) => ({ name })),
                messages: [{ role: "user", content: results }],
            };
            return nextCall(body, [FIND_CALL, READ_CALL]).content?.[0];
        };
        const offered = ["ToolSearch", FIND, READ];
        expect(made(["Bash", "ToolSearch", FIND])).toMatchObject(LOAD_CALL);
        expect(made(["Bash", "ToolSearch"], LOADED)).toBeUndefined();
        expect(made(offered, LOADED)).toMatchObject(FIND_CALL);
        expect(made(offered, LOADED, result("find", FOUND))).toMatchObject(READ_CALL);
        const both = [result("find", FOUND), result("read", CONTENT)];
        expect(made(offered, LOADED, ...both)).toBeUndefined();
        expect(made(["Bash"])).toBeUndefined();
    });
});

describe("the event stream of the harness's run", () => {
    const found = reply(result("find", FOUND));
    const content = reply(result("read", [text(CONTENT), text("Use it.")]));
    const good: object[] = [uses(FIND_CALL), found, uses(READ_CALL), content];
    const loading = [uses(LOAD_CALL), reply(LOADED)];
    /** The good messages with another one at place `at`. */
    const other = (at: number, message: object) =>
        good.map((stated, place) => (place === at ? message : stated));
    const run = (servers: unknown, messages: object[], last?: object) =>
        readRun(streamOf(servers, messages, last), FIND_CALL, READ_CALL);

    it("gives the two results of a run with or without the loading call", () => {
        const answers = { find: FOUND, read: CONTENT };
        const calls = [FIND_CALL, READ_CALL];
        const seen = { servers: [server], answers, problems: [] };
        expect(run([server], good)).toEqual({ ...seen, calls });
        expect(run([server], [...loading, ...good])).toEqual({
            ...seen,
            calls: [LOAD_CALL, ...calls],
        });
    });

    it.each([
        ["pending", [{ ...server, status: "pending" }]],
        ["of another scope", [{ ...server, source: "project" }]],
        ["of no stated scope", [{ name: "eidnara", status: "connected" }]],
        ["beside another", [server, { ...server, name: "other" }]],
        ["absent", undefined],
    ])("is refused where the server is %s at the first event", (_name, servers) => {
        const { problems } = run(servers, good);
        expect(problems).toEqual([expect.stringContaining("connected")]);
    });

    it("is refused where a later event alone reads the server as connected", () => {
        const later = { type: "system", mcp_servers: [server] };
        const { problems } = run([{ ...server, status: "pending" }], good, later);
        expect(problems).toEqual([expect.stringContaining("connected")]);
    });

    it.each([
        ["a repeated Find", [uses(FIND_CALL), found, ...good]],
        ["a missing Read", good.slice(0, 2)],
        ["the calls in another order", [...good.slice(2), ...good.slice(0, 2)]],
        ["a loading call between the two", [...good.slice(0, 2), ...loading, ...good.slice(2)]],
        ["a second loading call", [uses(LOAD_CALL), ...loading, ...good]],
        ["another Read", other(2, uses({ ...READ_CALL, input: { revision: 8 } }))],
        ["a reply ahead of its call", [found, uses(FIND_CALL), ...good.slice(2)]],
        ["a second reply to a call", [...good, content]],
        ["a reply of the assistant's", other(3, { ...content, role: "assistant" })],
        [
            "one beside the user's",
            [...good.slice(0, 3), { ...content, role: "assistant" }, content],
        ],
        ["a reply to a call of another id", other(1, reply(result("other", FOUND)))],
    ] as [string, object[]][])("is refused for %s", (_name, messages) => {
        const { calls, problems } = run([server], messages);
        expect(calls).toEqual([]);
        expect(problems).toEqual([expect.stringContaining("once and in order")]);
    });

    it("is refused where a result is marked as an error, whatever its text", () => {
        const failed = { find: [1, FOUND], read: [3, CONTENT] } as const;
        for (const [id, [at, answer]] of Object.entries(failed)) {
            const { problems } = run([server], other(at, reply(result(id, answer, true))));
            expect(problems).toEqual([expect.stringContaining(`the ${id}'s result`)]);
        }
    });
});

it("reads the revision a client opened with, and throws where its line names none", () => {
    const [dated, unnamed] = [logged('"2025-06-18"'), logged("null")];
    expect(offeredRevision(dated)).toBe("2025-06-18");
    for (const log of [unnamed, `${unnamed}\n${dated}`, `${dated}\n${unnamed}`])
        expect(() => offeredRevision(log)).toThrow("no revision");
    for (const log of ["", LAUNCHED, UNOPENED]) expect(offeredRevision(log)).toBeUndefined();
});

describe("the README's lines", () => {
    const values = {
        "data root": '/data/a b\'s "$HOME" $& $$ `x` \\ \\\\ <bind>',
        "eidnara-host": "/build/$'x y/eidnara-host",
        bind: `{"workspace":"it's \\"$HOME\\" '<bind>'"}`,
    };

    it("register the server with each value as one argument, as it stands", async () => {
        const { register, run } = readmeCommands(values);
        const claude = `claude() { printf '%s\\0' "$@"; }; ${register}`;
        const given = await output(["bash", "-c", claude], tmpdir(), {});
        expect(given.split("\0").slice(0, -1)).toEqual([
            ...["mcp", "add", "eidnara", "--scope", "local", "--env"],
            `XDG_DATA_HOME=${values["data root"]}`,
            ...["--", values["eidnara-host"], "gateway", "--tools", values.bind],
        ]);
        expect(run).toContain(`--allowedTools "${FIND},${READ},${WRITE}"`);
    });

    it("take the harness's version from its row, also behind another text of a version's form", () => {
        expect(readmeCommands(values, README).version).toBe(VERSION);
        expect(readmeCommands(values, `\`0.0.0\` stands ahead\n${README}`).version).toBe(VERSION);
    });

    it("name the harness in one row, with tool access and memory writes alone", () => {
        const rows = README.split("\n").filter((line) => line.startsWith("| Claude Code"));
        expect(rows).toEqual([
            expect.stringMatching(/(?: \| yes: [^|]+){2}(?: \| no: [^|]+){2} \|$/),
        ]);
    });

    it.each([
        ["no registration line", /^claude mcp add .*$/m, ""],
        ["a second run line", /^claude -p .*$/m, "$&\n$&"],
        ["the run line inside a sentence alone", /^claude -p /m, "Then run claude -p "],
        ["no place for the bind", /--tools '<bind>'$/m, "--tools '{}'"],
        ["a place twice", '"<data root>" --', '"<data root>""<data root>" --'],
        ["a place with no quotes", '"<data root>" --', "<data root> --"],
        ["no version in the harness's row", /`\d+\.\d+\.\d+` \| none/, "a version | none"],
    ])("are refused where they hold %s", (_name, stated, other) => {
        const readme = readFileSync(join(REPO_ROOT, "README.md"), "utf8");
        expect(readme.replace(stated, other)).not.toBe(readme);
        expect(() => readmeCommands(values, readme.replace(stated, other))).toThrow("README");
    });
});

describe("a command of the run", () => {
    const run = (script: string, timeout: number) => {
        const limits = { timeout, pipeMs: 200, most: 1_000 };
        return output(["bash", "-c", script], tmpdir(), { PATH: "/usr/bin:/bin" }, limits);
    };

    it("is ended at its time limit, also where it passes over the polite signal", async () => {
        const started = Date.now();
        await expect(run("trap '' TERM; while :; do :; done", 200)).rejects.toThrow("SIGKILL");
        expect(Date.now() - started).toBeLessThan(5_000);
    });

    it("fails where a program it left behind keeps its output open", async () => {
        const started = Date.now();
        await expect(run("echo said; sleep 8 & exit 0", 5_000)).rejects.toThrow("stayed open");
        expect(Date.now() - started).toBeLessThan(5_000);
    });

    it("is ended where it writes more than its bound, on either output", async () => {
        const whole = await run("head -c 1000 /dev/zero | tr '\\0' x", 5_000);
        expect(whole).toBe("x".repeat(1000));
        for (const to of ["1", "2"])
            for (const writes of ["yes", "head -c 1001 /dev/zero"])
                await expect(run(`${writes} >&${to}`, 5_000)).rejects.toThrow("more than 1000 b");
    });

    it("says standard error and not standard output where it fails", async () => {
        const failed = run("echo SAID; echo why >&2; exit 3", 5_000).catch(
            ({ message }) => message,
        );
        expect(await failed).toEndWith("exit 3 ended with 3: why\n");
    });
});

describe("the script, run whole in a scripted world", () => {
    const SCRIPT = join(import.meta.dir, "run-tool-only-harness.ts");
    /** The handle of the reference client's first line, which the script must print nowhere. */
    const HANDLE = "5e".repeat(32);
    /** What the world's programs do and say where a test changes nothing. The shell lines run in the world's directory. */
    const sound = {
        npm: 'mkdir -p "$prefix/bin" && cp claude "$prefix/bin/claude"',
        version: VERSION,
        turn: "cat stream",
        log: logged('"2025-06-18"'),
        seed: "cat receipt",
        stop: `echo '{"ok":true}'`,
        servers: [server] as unknown,
        harness: { find: FOUND, read: CONTENT },
        reference: { find: FOUND.replace("call-1", "c2"), read: CONTENT.replace("call-2", "c3") },
    };
    const LAUNCHER = "<world>/payload/payload/bin/eidnara-host";
    /** Every start of a program in a sound world, in order; `<run>` is the one directory the script made. */
    const WHOLE = [
        `npm install --global --prefix <run>/harness/prefix @anthropic-ai/claude-code@${VERSION}`,
        "claude --version",
        "start <run>/data",
        "seed <run>/data",
        expect.stringMatching(
            new RegExp(
                `^claude mcp add eidnara --scope local --env XDG_DATA_HOME=<run>/data -- ${LAUNCHER} gateway --tools \\{.*\\}$`,
            ),
        ),
        `claude -p <prompt> --allowedTools ${FIND},${READ},${WRITE} --setting-sources local --output-format stream-json --verbose`,
        `client <run>/data a echo ${LAUNCHER} gateway`,
        "stop <run>/data",
    ];

    /**
     * Runs the script in a world of its own, where stand-ins take the place of `npm`, the harness, the payload's
     * launcher and the reference client. Returns the exit status, all the script said, the programs' starts in order,
     * and what the script left in its temporary directory.
     */
    const run = (changes: Partial<typeof sound>) => {
        const { npm, version, turn, log, seed, stop, servers, harness, reference } = {
            ...sound,
            ...changes,
        };
        const world = mkdtempSync(join(realpathSync(tmpdir()), "tw-"));
        const temporary = join(world, "t");
        const managed = relative("/", managedSubtreePath("/"));
        const file = (name: string, text: string, mode = 0o644) => {
            mkdirSync(dirname(join(world, name)), { recursive: true });
            writeFileSync(join(world, name), text, { mode });
        };
        const program = (name: string, lines: string) =>
            file(name, `#!/bin/sh\ncd '${world}' || exit 1\n${lines}\n`, 0o755);
        const messages = [
            ...[uses(FIND_CALL), reply(result("find", harness.find))],
            ...[uses(READ_CALL), reply(result("read", harness.read))],
        ];
        const bound = `{"request_id":"c1","version":1,"handle":"${HANDLE}"}`;
        try {
            mkdirSync(temporary);
            file("payload/payload-manifest.json", "{}\n");
            file("payload/payload/model/gte-modernbert-base-f32/manifest.json", "{}\n");
            file("receipt", `{"object_id":"${KEY}","revision":7}\n`);
            file("stream", `${streamOf(servers, messages)}\n`);
            file("log", log);
            file("answers", `${bound}\n${reference.find}\n${reference.read}\n`);
            // The harness's first request to the model, which the scripted endpoint must answer with the Find's call.
            file(
                "ask.ts",
                `const tools = [{ name: "${FIND}" }, { name: "${READ}" }];
const request = { method: "POST", body: JSON.stringify({ tools }) };
const asked = await fetch(process.env.ANTHROPIC_BASE_URL + "/v1/messages", request);
process.exit((await asked.json()).content?.[0]?.name === "${FIND}" ? 0 : 1);\n`,
            );
            program(
                "payload/payload/bin/eidnara-host",
                `case "$1 $2" in
"start --payload-dir") echo "start $XDG_DATA_HOME" >> starts; mkdir -p "$XDG_DATA_HOME/${managed}"; echo '{"ok":true}' ;;
"stop ") echo "stop $XDG_DATA_HOME" >> starts; ${stop} ;;
"gateway --seed") echo "seed $XDG_DATA_HOME" >> starts
    test -e "$XDG_DATA_HOME/${managed}/portable-seeding.marker" || exit 9; ${seed} ;;
esac`,
            );
            program(
                "bin/npm",
                `echo "npm $*" >> starts
while [ $# -gt 1 ]; do [ "$1" = --prefix ] && prefix=$2; shift; done
${npm}`,
            );
            program(
                "claude",
                `echo "claude $*" >> starts
case "$HOME" in '${temporary}'/*) ;; *) exit 1 ;; esac
case "$1" in
--version) echo '${version} (Claude Code)' ;;
-p) logs="$HOME/.cache/harness/mcp-logs-eidnara"; mkdir -p "$logs" && cp log "$logs/a.jsonl" || exit 1
    '${process.execPath}' ask.ts && ${turn} ;;
esac`,
            );
            program("client", 'echo "client $XDG_DATA_HOME $*" >> starts; cat answers');
            const env = {
                PATH: `${join(world, "bin")}:${process.env.PATH}`,
                HOME: world,
                TMPDIR: temporary,
                EIDNARA_E2E_PAYLOAD_DIR: join(world, "payload"),
                EIDNARA_E2E_REFERENCE_CLIENT_BIN: join(world, "client"),
                // Bun keeps a cache of its own in the temporary directory otherwise.
                BUN_RUNTIME_TRANSPILER_CACHE_PATH: "0",
            };
            const ran = Bun.spawnSync([process.execPath, SCRIPT], { env, stderr: "pipe" });
            const record = readFileSync(join(world, "starts"), "utf8").trimEnd().split("\n");
            const made = / --prefix (.*\/t\/eidnara-tools-\w+)\/harness\/prefix /.exec(
                record[0] ?? "",
            );
            const named = (line: string) =>
                line.replaceAll(made?.[1] ?? "no run", "<run>").replaceAll(world, "<world>");
            return {
                exit: ran.exitCode,
                said: `${ran.stdout}${ran.stderr}`,
                starts: record.map(named),
                left: readdirSync(temporary).map((name) =>
                    [name.replace(/-\w+$/, ""), ...readdirSync(join(temporary, name))].join(" "),
                ),
            };
        } finally {
            rmSync(world, { recursive: true, force: true });
        }
    };

    /** Each line that says what the harness's log holds. A run that goes on to the reference client prints one. */
    const logLines = (said: string) =>
        said.split("\n").filter((line) => /^(protocol revision|the harness's log) /.test(line));

    it.each<[string, Partial<typeof sound>, string]>([
        ["a sound world", {}, "protocol revision the harness opened with: 2025-06-18"],
        [
            "a world whose log also holds the negotiated revision",
            { log: `${UNOPENED}\n${sound.log}` },
            "protocol revision the harness opened with: 2025-06-18",
        ],
        [
            "a world whose log holds no `initialize` line",
            { log: UNOPENED },
            "the harness's log holds no `initialize` line of the tool server's",
        ],
    ])("exits 0 in %s, starts each program once and in order, and leaves nothing", (_name, changes, says) => {
        const { said, ...seen } = run(changes);
        expect(said).toEndWith(
            "yes: the harness's results are the case's\nyes: the reference client gave the same answers\n",
        );
        expect(seen).toEqual({ exit: 0, starts: WHOLE, left: [] });
        expect(logLines(said)).toEqual([says]);
        expect(said).toContain(KEY);
        expect(said).not.toContain(NEGOTIATED);
        expect(said).not.toContain(HANDLE);
    });

    it("sends the seeding again while the store starts, and no more", () => {
        const starting =
            "eidnara-host gateway: seeding outcome unknown (unavailable: store_starting); sending the statement again replays it, unless its memory was erased";
        const third = `[ "$(grep -c '^seed' starts)" -gt 2 ] || { echo '${starting}' >&2; exit 1; }`;
        const { exit, starts } = run({ seed: `${third}; cat receipt` });
        const sent = ["seed <run>/data", "seed <run>/data", "seed <run>/data"];
        expect({ exit, starts }).toEqual({
            exit: 0,
            starts: [...WHOLE.slice(0, 3), ...sent, ...WHOLE.slice(4)],
        });
    });

    const other = {
        harness: { ...sound.harness, read: CONTENT.replace('"revision":7', '"revision":8') },
    };
    const labelled = {
        ...sound.reference,
        read: sound.reference.read.replace("inferred", "disputed"),
    };
    const built = "echo >> payload/payload-manifest.json; cat receipt";
    const stopped = WHOLE.at(-1);
    type Fault = [string, Partial<typeof sound>, string, typeof WHOLE, string[]];
    const signalled = (signal: string): Fault => [
        `SIG${signal} during the seeding, behind which the daemon is stopped`,
        { seed: `kill -${signal} $PPID; exec sleep 5` },
        `ended by SIG${signal}`,
        [...WHOLE.slice(0, 4), stopped],
        [],
    ];
    it.each<Fault>([
        [
            "a Read of another revision in the harness",
            other,
            "NO: the harness's results",
            WHOLE,
            [],
        ],
        [
            "a Read of another revision in both clients where the log holds no `initialize` line",
            {
                harness: other.harness,
                reference: { ...sound.reference, read: other.harness.read },
                log: UNOPENED,
            },
            "NO: the harness's results are the case's\nyes: the reference client gave",
            WHOLE,
            [],
        ],
        [
            "a client whose `initialize` line names no revision",
            { log: `${UNOPENED}\n${logged("null")}` },
            "the tool server logged no revision of the client's",
            [...WHOLE.slice(0, 6), stopped],
            [],
        ],
        [
            "another label in the reference client's Read",
            { reference: labelled },
            "yes: the harness's results are the case's\nNO: the reference client gave",
            WHOLE,
            [],
        ],
        [
            "a server that the first event reads as pending",
            { servers: [{ ...server, status: "pending" }] },
            "does not read the one registered server as connected",
            [...WHOLE.slice(0, 6), stopped],
            [],
        ],
        [
            "a harness of another version than the README's row",
            { version: "0.0.1" },
            "is not of the README's version",
            WHOLE.slice(0, 2),
            [],
        ],
        [
            "a seeding that fails, which is sent once",
            { seed: "echo refused >&2; exit 1" },
            "ended with 1: refused",
            [...WHOLE.slice(0, 4), stopped],
            [],
        ],
        [
            "an install that leaves the harness on the caller's PATH alone, which never runs",
            { npm: "cp claude bin/claude" },
            "does not name the harness this run installed",
            WHOLE.slice(0, 1),
            [],
        ],
        [
            "a run of the harness that fails, which is started once",
            { turn: "exit 1" },
            "ended with 1",
            [...WHOLE.slice(0, 6), stopped],
            [],
        ],
        ["a payload built anew during the run", { seed: built }, "built anew", WHOLE, []],
        ...["INT", "TERM", "HUP"].map(signalled),
        [
            "a stop that fails, behind which the data root is kept and named",
            { stop: "exit 1" },
            "data is kept, since no stop of its daemon is confirmed",
            WHOLE,
            ["eidnara-tools data"],
        ],
    ])("exits 1 for %s", (_name, changes, says, starts, left) => {
        const { said, ...seen } = run(changes);
        expect(seen).toEqual({ exit: 1, starts, left });
        expect(logLines(said)).toHaveLength(starts === WHOLE ? 1 : 0);
        expect(said).toContain(says);
        expect(said).not.toContain(HANDLE);
    });
});
