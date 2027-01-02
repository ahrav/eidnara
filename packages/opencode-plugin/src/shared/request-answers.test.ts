import { afterEach, describe, expect, test } from "bun:test";
import { join } from "node:path";
import { answersAt, forgetRequest, noteRequest, stretchesOf, waitingIn } from "./request-answers";

type Row = Record<string, unknown>;
const parity: {
    name: string;
    harness: string;
    rows: (Row & { message?: Row })[];
    answers: object;
    waits: boolean;
}[] = await Bun.file(join(import.meta.dir, "__fixtures__/request-answers-parity.json")).json();

const said = (rows: readonly unknown[]) => waitingIn(rows);

const step = (...content: object[]) => ({ role: "assistant", stopReason: "toolUse", content });
const call = (id: string, path: string) => ({
    type: "toolCall",
    id,
    name: "read",
    arguments: { path },
});
const result = (toolName: unknown, more: object = {}) => ({
    role: "toolResult",
    toolName,
    ...more,
});
const asked = { role: "user", content: "ask" };
/** What a write says whose request nobody could read: the daemon refuses it where a tool is listed. */
const untold = { results: [], tools: ["tool"], sessions: [] };
/** A step of OpenCode that calls these tools; `runs:<name>` has no result yet. */
function open(tools: string[], info: object = {}) {
    const parts = tools.map((written) => {
        const name = written.replace("runs:", "");
        const status = name === written ? "completed" : "running";
        return { type: "tool", tool: name, state: { status } };
    });
    return {
        info: { role: "assistant", time: { completed: 1 }, ...info },
        parts: [{ type: "step-start" }, ...parts],
    };
}

test("the shared rows hold a result that waits and one that does not, of each host", () => {
    const kinds = new Set(parity.map(({ harness, waits }) => `${harness} ${waits}`));
    expect([...kinds].sort()).toEqual(["opencode false", "opencode true", "pi false", "pi true"]);
});

describe("what a write says of the results that its step answers", () => {
    // The daemon's test over the same rows holds that a write which says this is refused exactly where its own walk finds
    // that a result waits (`transient_write_tests.rs`).
    test.each(parity)("$harness: $name", ({ harness, rows, answers }) => {
        const sent = harness === "pi" ? rows.map(({ id, message }) => ({ ...message, id })) : rows;
        expect(said(sent)).toEqual(answers as never);
    });

    test("each result behind the last step that ended, and none that such a step has answered", () => {
        const rows = [
            asked,
            step(),
            result("vault"),
            step(),
            result("read"),
            result("bash"),
            asked,
        ];
        expect(said(rows)).toEqual({ results: [], tools: ["read", "bash"], sessions: [] });
        // Each stands in the message that the harness gives an id, and one that repeats its call is not told.
        const told = (...names: string[]) =>
            said([step(), ...names.map((name, at) => result(name, { id: `m${at}` }))])?.results;
        expect(told("read", "question", "TodoWrite", "bash", "Question")).toEqual([
            "m0#0",
            "m3#0",
            "m4#0",
        ]);
        // One of OpenCode's messages can hold several, over its steps, and a call that still runs has none.
        const parts = ["vault", "bash", "runs:ledger", "read"].flatMap(
            (name) => open([name]).parts,
        );
        const many = { info: { id: "m1", role: "assistant", time: {} }, parts };
        expect(said([many])?.results).toEqual(["m1#0", "m1#1", "m1#2"]);
        parts.splice(4, 0, { type: "step-finish" });
        expect(said([many])?.results).toEqual(["m1#1", "m1#2"]);
        expect(said([...rows, step()])).toEqual({ results: [], tools: [], sessions: [] });
        // A step that broke off answers nothing, and neither does a summary of the host's.
        for (const stopReason of ["error", "aborted"])
            expect(said([...rows, { ...step(), stopReason }])?.tools).toEqual(["read", "bash"]);
        expect(said([...rows, { role: "compactionSummary" }])?.tools).toEqual(["read", "bash"]);
    });

    test("in OpenCode the results of a step stand in its own message, and only an ended step answers", () => {
        const first = open(["vault"]);
        expect(said([asked, first])?.tools).toEqual(["vault"]);
        expect(said([first, open(["bash", "runs:read"])])?.tools).toEqual(["bash"]);
        for (const info of [{ time: {} }, { error: { name: "APIError" } }, { summary: true }])
            expect(said([first, open(["bash"], info)])?.tools).toEqual(["vault", "bash"]);
        // One with an end of its own has answered, whatever became of its message.
        const ended = open(["bash"], { time: {} });
        ended.parts.push({ type: "step-finish" });
        expect(said([first, ended])?.tools).toEqual(["bash"]);
        // What the person ran stands in an assistant's message without a step.
        const ran = { ...open(["bash"]), parts: open(["bash"]).parts.slice(1) };
        expect(said([first, ran])?.tools).toEqual(["vault", "bash"]);
        // Two steps of one message: the second answers the first.
        const two = { ...first, parts: [...first.parts, ...open(["bash"]).parts] };
        expect(said([two])?.tools).toEqual(["bash"]);
        // What was saved of a result that its own step has answered is still its own.
        const saves = { status: "completed", metadata: { outputPath: "/made/1" } };
        const ran1 = {
            type: "tool",
            tool: "vault",
            metadata: { providerExecuted: true },
            state: saves,
        };
        const back = open(["read"]);
        Object.assign(back.parts[1] as object, {
            state: { status: "completed", input: { filePath: "/made/1" } },
        });
        const answeredAtOnce = {
            ...first,
            parts: [{ type: "step-start" }, ran1, { type: "text" }],
        };
        expect(said([answeredAtOnce, back])?.tools).toEqual(["read", "vault"]);
        // What the provider ran in a step that broke off is answered by nothing that the step says.
        const provided = { type: "tool", tool: "vault", metadata: { providerExecuted: true } };
        const parts = [
            { type: "step-start" },
            { ...provided, state: { status: "completed" } },
            { type: "text" },
        ];
        expect(said([{ ...first, parts }])?.tools).toEqual([]);
        expect(said([{ info: { role: "assistant", time: {} }, parts }])?.tools).toEqual(["vault"]);
    });

    test("a read of a saved output brings the tools of that, also where a branch of the session holds it alone", () => {
        const saved = result("vault", { details: { fullOutputPath: "/made/1" } });
        const shown = [step(), saved];
        const reads = [step(call("c2", "/made/1")), result("read", { toolCallId: "c2" })];
        expect(said([...shown, ...reads])?.tools).toEqual(["read", "vault"]);
        expect(said([...shown, step(), asked, ...reads])?.tools).toEqual(["read", "vault"]);
        // What is saved later is not what an earlier call read, in the place of the file or through a copy of that.
        const copied = [
            step(call("c2", "/made/1")),
            result("bash", { toolCallId: "c2", fullOutputPath: "/made/2" }),
        ];
        const late = [
            step(),
            saved,
            step(call("c3", "/made/2")),
            result("read", { toolCallId: "c3" }),
        ];
        expect(said([...copied, ...late])?.tools).toEqual(["read", "bash"]);
        expect(said([saved, ...copied, ...late])?.tools).toEqual(["read", "bash", "vault"]);
        // And so does a copy of the copy.
        const again = result("read", { toolCallId: "c2", fullOutputPath: "/made/2" });
        const third = [step(call("c3", "/made/2")), result("bash", { toolCallId: "c3" })];
        expect(said([...shown, reads[0], again, ...third])?.tools).toEqual([
            "bash",
            "read",
            "vault",
        ]);
    });

    test("a call names a file by a text of its arguments, which can stand in the message where it began", () => {
        const read = (state: object) => ({ type: "tool", callID: "c2", tool: "read", state });
        const row = (...parts: object[]) => ({
            ...open([]),
            parts: [{ type: "step-start" }, ...parts],
        });
        const saved = open(["vault"]);
        Object.assign(saved.parts[1] as object, {
            state: { status: "completed", metadata: { outputPath: "/made/1" } },
        });
        const begun = row(read({ status: "running", input: { filePath: "/made/1" } }));
        const ended = row(read({ status: "completed" }));
        expect(said([saved, begun, ended])?.tools).toEqual(["read", "vault"]);
        const names = row(read({ status: "completed", input: { "/made/1": true } }));
        expect(said([saved, names])?.tools).toEqual(["read"]);
    });

    test("a saved file is found in Pi's notice and in no other text, and in time whatever a tool prints", () => {
        const reads = (text: string, path: string) => {
            const printed = result("ledger", { content: [{ text }] });
            return said([printed, step(call("c2", path)), result("read", { toolCallId: "c2" })])
                ?.tools;
        };
        const [file, found] = ["/made/saved/1", ["read", "ledger"]];
        expect(reads(`made\n[Full output: ${file} (read it whole)]\nmade`, file)).toEqual(found);
        expect(reads(`[Showing lines 1-9 of 12. Full output: ${file}]`, file)).toEqual(found);
        expect(reads(`[Showing lines 1-9 of 12. Full output: ${file}]`, "/made/other")).toEqual([
            "read",
        ]);
        expect(reads(`Full output: ${file}`, file)).toEqual(["read"]);
        // No file's whole path: each call would name it.
        for (const none of ["a", "/", ""])
            expect(reads(`[Full output: ${none}]`, "/a")).toEqual(["read"]);
        // An expression that looked again from each place would take minutes here, past the runner's own limit.
        for (const end of ["", "]"])
            expect(reads(`[${"Full output: a (read ".repeat(20_000)}${end}`, file)).toEqual([
                "read",
            ]);
        // A line that names no reading is as long as it likes.
        const long = `/made/${"a (rea ".repeat(50_000)}`;
        expect(reads(`[Full output: ${long}]`, long)).toEqual(found);
        // Past the bound each later call can read one that is not looked at. One that is named again counts once.
        const lines = (count: number, distinct = count) =>
            Array.from({ length: count }, (_, at) => `[Full output: /made/${at % distinct}]`).join(
                "\n",
            );
        const same = Array.from({ length: 4_100 }, () =>
            result("ledger", { fullOutputPath: "/made/1" }),
        );
        expect(
            said([...same, step(call("c2", "/a")), result("read", { toolCallId: "c2" })])?.tools,
        ).toEqual(["read"]);
        expect(reads(lines(4_096), "/a")).toEqual(["read"]);
        expect(reads(lines(4_096), "/made/4095")).toEqual(["read", "ledger"]);
        expect(reads(lines(9_000, 256), "/a")).toEqual(["read"]);
        expect(reads(lines(4_097), "/a")).toEqual(["read", "tool"]);
        expect(reads(lines(9_000), "/made/4000")).toEqual(["read", "tool", "ledger"]);
        expect(reads(`${lines(4_097)}\n[Full output: /far/1]`, "/far/1")).toEqual(["read", "tool"]);
        const many = result("ledger", { content: [{ text: lines(4_097) }] });
        expect(said([many, step()])?.tools).toEqual([]);
        expect(reads(lines(200_000), "/a")).toEqual(["read", "tool"]);
    });

    test("only a call of the model says what a result of Pi has read, and two under one id are not told apart", () => {
        const saved = result("vault", { fullOutputPath: "/made/1" });
        const read = result("read", { toolCallId: "c2" });
        const user = { role: "user", content: [call("c2", "/made/other")] };
        expect(said([saved, step(call("c2", "/made/1")), user, read])?.tools).toEqual([
            "read",
            "vault",
        ]);
        for (const paths of [
            ["/made/1", "/made/other"],
            ["/made/other", "/made/1"],
        ]) {
            const both = step(...paths.map((path) => call("c2", path)));
            expect(said([saved, both, read])?.tools).toEqual(["read", "vault"]);
        }
        // A later turn can use an id again.
        const later = [step(call("c2", "/made/other")), read];
        expect(said([saved, step(call("c2", "/made/1")), read, ...later])?.tools).toEqual(["read"]);
    });

    test("what the daemon would not read is a result without a name", () => {
        // The bound is on bytes: 128 letters of two bytes each still fit.
        const [longest, longer] = ["é".repeat(128), `${"é".repeat(128)}t`];
        // The wire takes no half of a surrogate pair, and a whole one it does.
        const names = [longest, longer, "a\ud83d", "\u{1f600}", 7, null];
        expect(said([step(), ...names.map((name) => result(name))])?.tools).toEqual([
            longest,
            "tool",
            "\u{1f600}",
        ]);
        const many = (count: number) =>
            said([step(), ...Array.from({ length: count }, (_, at) => result(`made-${at}`))]);
        expect(many(1_024)?.tools).toHaveLength(1_024);
        expect(many(1_025)).toEqual(untold);
        // More results than the bound are told by their tools.
        const all = Array.from({ length: 1_025 }, (_, at) => result("bash", { id: `m${at}` }));
        const told = said([step(), ...all]);
        expect([told?.results.length, told?.tools]).toEqual([1_024, ["bash"]]);
        // The array of one large message is read as well: the host holds it in any case.
        const large = result("read", { content: [{ text: "x".repeat(70 * 1024 * 1024) }] });
        expect(said([step(), large])?.tools).toEqual(["read"]);
    });

    test("messages that hold more than plain data are not read, and no accessor runs", () => {
        let reads = 0;
        const planted = Object.defineProperty({ role: "user" }, "content", {
            get: () => {
                reads += 1;
                return "ask";
            },
            enumerable: true,
        });
        const revoked = Proxy.revocable(asked, {});
        revoked.revoke();
        for (const row of [planted, new Proxy(asked, {}), revoked.proxy, 7, null]) {
            expect(said([step(), result("vault"), row])).toBeUndefined();
        }
        expect(reads).toBe(0);
    });

    test("each result has the id of its call as the harness gives it, and none for what the person ran or gave", () => {
        const given = { type: "file", mime: "text/plain", url: "data:text/plain;base64,AAAA" };
        const part = { type: "tool", tool: "read", state: { status: "completed" } };
        for (const [row, calls] of [
            [result("read", { toolCallId: "c1" }), ["c1"]],
            [{ role: "bashExecution", command: "ls", output: "made" }, [undefined]],
            [{ role: "user", content: '<file name="/made/a">\nten\n</file>' }, [undefined]],
            [{ info: { role: "user" }, parts: [given] }, [undefined]],
            [
                {
                    info: { role: "assistant" },
                    parts: [
                        { ...part, callID: "c1", id: "p1" },
                        { ...part, callId: "c2", id: "p2" },
                        { ...part, id: "p3" },
                    ],
                },
                ["c1", "c2", "p3"],
            ],
        ] as const) {
            const results = stretchesOf(row, new Map()).flatMap((stretch) => stretch.results);
            expect(results.map(({ call }) => call)).toEqual([...calls]);
        }
    });

    test("a step answers what stands ahead of it, and nothing that came behind its call", () => {
        const first = step(call("c1", "/made/a"));
        const ahead = [asked, first, result("vault", { toolCallId: "c1" })];
        const under = step(call("c2", "/made/b"), call("c3", "/made/c"));
        const rows = [...ahead, under, result("bash", { toolCallId: "c2" })];
        expect(waitingIn(rows, "c3")?.tools).toEqual(["vault"]);
        // An earlier step used the id, and the call under way does not stand there yet.
        expect(waitingIn(rows, "c1")).toBeUndefined();
        expect(waitingIn([...ahead, step()], "c1")).toBeUndefined();
        expect(waitingIn(rows, "c4")).toBeUndefined();
        // The id of a text in OpenCode is none of a call.
        const text = {
            ...open(["bash"]),
            parts: [{ type: "step-start" }, { type: "text", id: "c4" }],
        };
        expect(waitingIn([open(["vault"]), text], "c4")).toBeUndefined();
        // A later turn can use an id again, and that one is under way.
        expect(waitingIn([...rows, step(), asked, step(call("c3", "/made"))], "c3")?.tools).toEqual(
            [],
        );
        // The step under way in OpenCode has not ended, and a result of its own stands beside the call.
        const now = open(["bash"], { time: {} });
        now.parts.push({
            type: "tool",
            callID: "c9",
            tool: "eidnara_note",
            state: { status: "running" },
        } as never);
        expect(waitingIn([open(["vault"]), now], "c9")?.tools).toEqual(["vault"]);
        // What the person runs meanwhile is no step of the model's.
        const ran = {
            info: { role: "assistant" },
            parts: [{ type: "tool", callID: "p1", tool: "bash", state: { status: "completed" } }],
        };
        expect(waitingIn([open(["vault"]), now, ran], "c9")?.tools).toEqual(["vault"]);
        const later = {
            ...now,
            parts: [...open(["ledger"]).parts, { type: "step-finish" }, ...now.parts],
        };
        expect(waitingIn([open(["vault"]), later], "c9")?.tools).toEqual(["ledger"]);
    });
});

describe("what a write says", () => {
    const own = [asked, step(call("c0", "/made")), result("vault"), step(call("c1", "/made"))];
    const given = { role: "user", content: '<file name="/made/a">\nten\n</file>' };
    const clean = [asked, step(call("c1", "/made"))];
    const at = (rows: unknown, callId: string | undefined = "c1") =>
        answersAt("ses", callId, () => rows);
    const refuses = (): never => {
        throw new Error("made");
    };
    afterEach(() => forgetRequest("ses"));

    test("the results ahead of its step in the harness's messages, and those of the request that stands as the call begins", async () => {
        expect(await at(own)).toEqual({ results: [], tools: ["vault"], sessions: [] });
        // What another plugin put into the request alone.
        noteRequest("ses")([...own.slice(0, 3), given]);
        expect(await at(own)).toEqual({ results: [], tools: ["vault", "read"], sessions: [] });
        // A place is told of the harness's own messages alone: another plugin can have taken a part out of the request.
        const ended = (tool: string) => [...open([tool]).parts, { type: "step-finish" }];
        const info = { id: "m1", role: "assistant", time: {} };
        const whole = { info, parts: [...ended("ledger"), ...ended("bash")] };
        const now = {
            info: { role: "assistant", time: {} },
            parts: [
                { type: "step-start" },
                { type: "tool", callID: "c1", tool: "eidnara_note", state: { status: "running" } },
            ],
        };
        noteRequest("ses")([{ info, parts: ended("bash") }]);
        expect(await at([whole, now])).toEqual({
            results: ["m1#1"],
            tools: ["bash"],
            sessions: [],
        });
        noteRequest("ses")([...own.slice(0, 3), given]);
        // The next request begins while the messages are read, and counts for its own writes alone.
        const begun = answersAt("ses", "c1", async () => {
            await Promise.resolve();
            noteRequest("ses");
            return own;
        });
        expect((await begun).tools).toEqual(["vault", "read"]);
        expect((await at(own)).tools).toEqual(["vault"]);
    });

    test("a request that began earlier and goes out later says nothing of the newest one", async () => {
        for (const [first, second, tools] of [
            [[asked], [given], ["read"]],
            [[given], [asked], []],
        ] as const) {
            const [goesOut, next] = [noteRequest("ses"), noteRequest("ses")];
            next(second);
            goesOut(first);
            expect((await at(clean)).tools).toEqual([...tools]);
        }
    });

    test("a request whose array is refused or cannot be read, or whose session nobody knows, leaves none of what was kept", async () => {
        const unread = [new Proxy([asked], {}), [new Proxy(asked, {})]];
        for (const end of [
            ...unread.map((sent) => () => noteRequest("ses")(sent)),
            () => noteRequest("ses"),
            () => noteRequest(undefined),
        ]) {
            noteRequest("ses")([given]);
            end();
            // The messages tell by themselves, and where they cannot be read either, nobody can tell.
            expect((await at(clean)).tools).toEqual([]);
            expect((await at(own)).tools).toEqual(["vault"]);
            expect(await at(undefined)).toEqual(untold);
        }
    });

    test("the request alone where the messages cannot be read twice, and that nobody can tell where neither can", async () => {
        const unread = [() => undefined, () => [new Proxy(asked, {})], () => [asked], refuses];
        for (const read of unread) expect(await answersAt("ses", "c1", read)).toEqual(untold);
        expect(await answersAt("ses", undefined, () => own)).toEqual(untold);
        let asks = 0;
        await answersAt("ses", undefined, () => {
            asks += 1;
        });
        expect(asks).toBe(0);
        let reads = 0;
        // OpenCode's client can answer an error in the place of the messages.
        for (const end of [refuses, () => undefined, () => [...own, null], () => [asked]]) {
            reads = 0;
            const second = () => (reads++ === 0 ? end() : own);
            expect((await answersAt("ses", "c1", second)).tools).toEqual(["vault"]);
        }
        noteRequest("ses")([given]);
        for (const read of unread)
            expect((await answersAt("ses", "c1", read)).tools).toEqual(["read"]);
    });
});
