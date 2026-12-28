import { afterAll, beforeAll, describe, expect, it } from "bun:test";
import { existsSync, mkdtempSync, readFileSync, renameSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { appendRow, type KeyedRow } from "./keyed-log";
import { readJsonl } from "./results";

const row = (id: string, turn: number, user: string): KeyedRow => {
    return { id, session: 0, turn, user, tools: [], answer: "Noted." };
};
const ROWS = [
    row("0:0", 0, "This log is invented, and so is each value in it."),
    row("0:1", 1, "The ledger port is 41000."),
];

/** SHA-256 of `["search",{"limit":2,"query":"ledger port"}]` and `["lookup",{"id":"0:1"}]`, by coreutils' sha256sum. */
const SEARCH_KEY = "e752e8987970b7fb19a9e0e88ffb96460e94c110a1f37c4d123ddf3286d910d0";
const LOOKUP_KEY = "735d431e125d830ecc6834ccd0c7f6cb6626200493aac199bb2afb844583a3f4";

describe("keyed server", () => {
    let dir = "";
    let turns = "";
    let server: Bun.Subprocess<"pipe", "pipe", "inherit">;
    let replies: AsyncIterator<string>;
    let ids = 0;

    async function* lines(): AsyncGenerator<string> {
        let rest = "";
        for await (const chunk of server.stdout.pipeThrough(new TextDecoderStream())) {
            const parts = (rest + chunk).split("\n");
            rest = parts.pop() as string;
            yield* parts;
        }
    }

    /** Each request reaches the server in two writes, as a long one does. */
    async function request(method: string, params: unknown = {}): Promise<any> {
        const id = ++ids;
        const line = `${JSON.stringify({ jsonrpc: "2.0", id, method, params })}\n`;
        server.stdin.write(line.slice(0, 20));
        await server.stdin.flush();
        await Bun.sleep(5);
        server.stdin.write(line.slice(20));
        await server.stdin.flush();
        const reply = JSON.parse((await replies.next()).value as string);
        expect(reply).toMatchObject({ jsonrpc: "2.0", id });
        return reply;
    }

    /** What the model reads of a call: its text, and whether the tool refused. No call changes the log. */
    async function call(name: string, args: unknown): Promise<{ text: string; isError?: true }> {
        const log = readFileSync(turns, "utf8");
        const { result } = await request("tools/call", { name, arguments: args });
        expect(readFileSync(turns, "utf8")).toBe(log);
        const { content, ...rest } = result;
        expect(content).toHaveLength(1);
        return { text: content[0].text, ...rest };
    }

    const calls = () => readJsonl<Record<string, unknown>>(join(dir, "calls.jsonl"));

    beforeAll(() => {
        dir = mkdtempSync(join(tmpdir(), "keyed-server-"));
        turns = join(dir, "turns.jsonl");
        for (const file of ["turns.jsonl", "calls.jsonl"]) writeFileSync(join(dir, file), "");
        for (const each of ROWS) appendRow(turns, each);
        // An arm's PATH holds no `bun`, so the server starts with no environment at all.
        server = Bun.spawn([process.execPath, join(import.meta.dir, "keyed-server.ts"), dir], {
            cwd: dir,
            env: {},
            stdin: "pipe",
            stdout: "pipe",
            stderr: "inherit",
        });
        replies = lines();
    });

    afterAll(async () => {
        server.stdin.end();
        // It ends with its input, which is how each harness stops it.
        expect(await server.exited).toBe(0);
        rmSync(dir, { recursive: true, force: true });
    });

    it("lists the two tools with the arguments each needs", async () => {
        const { result } = await request("initialize", { protocolVersion: "2025-06-18" });
        expect(result).toMatchObject({
            protocolVersion: "2025-06-18",
            capabilities: { tools: {} },
        });
        // A notification has no id and gets no reply; the next reply is the list's.
        server.stdin.write('{"jsonrpc":"2.0","method":"notifications/initialized"}\n');
        const listed = (await request("tools/list")).result.tools;
        expect(listed).toHaveLength(2);
        expect(
            Object.fromEntries(listed.map((tool: any) => [tool.name, tool.inputSchema])),
        ).toEqual({
            lookup: { type: "object", properties: { id: { type: "string" } }, required: ["id"] },
            search: {
                type: "object",
                properties: {
                    query: { type: "string" },
                    limit: { type: "integer", minimum: 1, maximum: 50 },
                },
                required: ["query"],
            },
        });
        expect((await request("resources/list")).error.code).toBe(-32601);
    });

    it("answers a call from the log as it stands, and logs its arguments, key and row ids", async () => {
        const before = calls().length;
        const asked = { query: "ledger port", limit: 2 };
        const first = await call("search", asked);
        expect(JSON.parse(first.text).map((hit: any) => hit.id)).toEqual(["0:1"]);
        appendRow(turns, row("0:2", 2, "Set the ledger port to 41777."));
        // The same question in another order of its members, behind a turn that the log gained.
        const again = await call("search", { limit: 2, query: "ledger port" });
        expect(JSON.parse(again.text).map((hit: any) => hit.id)).toEqual(["0:2", "0:1"]);
        const found = await call("lookup", { id: "0:1" });
        // OpenCode cuts a long result between its lines, so a row stands on more than one.
        expect(found.text).toContain("\n");
        expect(JSON.parse(found.text)).toEqual(ROWS[1]);
        expect(await call("lookup", { id: "9:9" })).toEqual({ text: "No turn has this id." });
        expect(calls().slice(before)).toEqual([
            { tool: "search", arguments: asked, key: SEARCH_KEY, rows: ["0:1"] },
            { tool: "search", arguments: asked, key: SEARCH_KEY, rows: ["0:2", "0:1"] },
            { tool: "lookup", arguments: { id: "0:1" }, key: LOOKUP_KEY, rows: ["0:1"] },
            {
                tool: "lookup",
                arguments: { id: "9:9" },
                key: expect.stringMatching(/^[0-9a-f]{64}$/),
                rows: [],
            },
        ]);
    });

    it("sends each hit on lines of its own, and no more than fifty", async () => {
        const log = readFileSync(turns, "utf8");
        for (let turn = 0; turn < 60; turn++)
            appendRow(turns, row(`3:${turn}`, turn, "A repeated remark."));
        const { text } = await call("search", { query: "repeated", limit: 50 });
        // OpenCode keeps the first lines of a long result, which are the newest hits.
        expect(JSON.parse(text)).toHaveLength(50);
        expect(text.split("\n").slice(1, 5)).toEqual([
            "  {",
            '    "id": "3:59",',
            '    "snippet": "A repeated remark.\\nNoted."',
            "  },",
        ]);
        expect(await call("search", { query: "repeated", limit: 51 })).toMatchObject({
            isError: true,
        });
        expect(JSON.parse((await call("search", { query: "repeated" })).text)).toHaveLength(5);
        writeFileSync(turns, log);
    });

    it("reads a query's character that two writes split", async () => {
        const log = readFileSync(turns, "utf8");
        // The letter stands inside its word: a search for a garbled one finds nothing.
        appendRow(turns, row("4:0", 0, "A naïve remark."));
        const line = (name: string, args: unknown) => {
            const params = { name, arguments: args };
            const call = { jsonrpc: "2.0", id: ++ids, method: "tools/call", params };
            return Buffer.from(`${JSON.stringify(call)}\n`);
        };
        const whole = line("lookup", { id: "4:0" });
        const split = line("search", { query: "naïve" });
        // The first write ends on the first of the two bytes of `ï`, C3 AF. It also holds a whole request, whose reply
        // shows that the server has read that write before the second one comes.
        const at = split.indexOf(0xc3) + 1;
        expect(at).toBeGreaterThan(0);
        server.stdin.write(Buffer.concat([whole, split.subarray(0, at)]));
        await server.stdin.flush();
        await replies.next();
        server.stdin.write(split.subarray(at));
        await server.stdin.flush();
        const { result } = JSON.parse((await replies.next()).value as string);
        expect(JSON.parse(result.content[0].text).map((hit: any) => hit.id)).toEqual(["4:0"]);
        writeFileSync(turns, log);
    });

    it("answers a call over a log that is gone or torn as a failed one, and serves on", async () => {
        const before = calls().length;
        const log = readFileSync(turns, "utf8");
        renameSync(turns, `${turns}.away`);
        const asked = [
            ["lookup", { id: "0:1" }],
            ["search", { query: "ledger" }],
        ] as const;
        for (const [name, args] of asked) {
            const { result } = await request("tools/call", { name, arguments: args });
            expect(result).toMatchObject({ isError: true });
        }
        renameSync(`${turns}.away`, turns);
        writeFileSync(turns, `${log}{"id":"torn\n`);
        expect(await call("search", { query: "ledger" })).toMatchObject({ isError: true });
        writeFileSync(turns, log);
        expect(
            calls()
                .slice(before)
                .map((line) => [line.rows, line.isError]),
        ).toEqual([
            [[], true],
            [[], true],
            [[], true],
        ]);
        expect((await call("lookup", { id: "0:1" })).isError).toBeUndefined();
    });

    it("does not start beside a missing log, which would read as one without a turn", () => {
        const { exitCode } = Bun.spawnSync(
            [process.execPath, join(import.meta.dir, "keyed-server.ts"), join(dir, "absent")],
            { env: {}, stdin: "ignore", stderr: "ignore" },
        );
        expect(exitCode).toBe(1);
    });

    it("gives a call no answer where its line cannot be written, and makes no call log anew", () => {
        const lone = mkdtempSync(join(tmpdir(), "keyed-server-"));
        const log = join(lone, "calls.jsonl");
        for (const file of ["turns.jsonl", "calls.jsonl"]) writeFileSync(join(lone, file), "");
        const params = { name: "lookup", arguments: { id: "0:1" } };
        const asked = `${JSON.stringify({ jsonrpc: "2.0", id: 1, method: "tools/call", params })}\n`;
        const serve = () => {
            const { exitCode, stdout } = Bun.spawnSync(
                [process.execPath, join(import.meta.dir, "keyed-server.ts"), lone],
                { env: {}, stdin: Buffer.from(asked), stderr: "ignore", timeout: 10_000 },
            );
            return { exitCode, replies: stdout.toString().split("\n").filter(Boolean).length };
        };
        try {
            // Beside its call log the server answers this call, writes its line and ends with its input.
            expect(serve()).toEqual({ exitCode: 0, replies: 1 });
            expect(readJsonl(log)).toHaveLength(1);
            rmSync(log);
            expect(serve()).toEqual({ exitCode: 1, replies: 0 });
            expect(existsSync(log)).toBe(false);
        } finally {
            rmSync(lone, { recursive: true, force: true });
        }
    });

    it("refuses arguments of another kind, goes on serving, and logs the refused call", async () => {
        const before = calls().length;
        server.stdin.write('no frame\nnull\n\n{"id":1,\n');
        const refused = [
            ["lookup", {}],
            ["search", { query: 7 }],
            ["search", { query: "ledger", limit: 0 }],
            ["search", { query: "ledger", limit: 1.5 }],
            ["forget", { id: "0:1" }],
            ["search", null],
        ] as const;
        for (const [name, args] of refused) {
            expect(await call(name, args)).toMatchObject({ isError: true });
        }
        expect(
            calls()
                .slice(before)
                .map((line) => [line.tool, line.arguments, line.rows, line.isError]),
        ).toEqual(refused.map(([name, args]) => [name, args, [], true]));
        const { text, ...rest } = await call("search", { query: "ledger", limit: 1 });
        expect(rest).toEqual({});
        expect(JSON.parse(text)).toHaveLength(1);
    });
});
