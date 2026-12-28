import { afterAll, beforeAll, describe, expect, it } from "bun:test";
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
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

    /** What the model reads of a call: its text, and whether the tool refused. */
    async function call(name: string, args: unknown): Promise<{ text: string; isError?: true }> {
        const { result } = await request("tools/call", { name, arguments: args });
        const { content, ...rest } = result;
        expect(content).toHaveLength(1);
        return { text: content[0].text, ...rest };
    }

    const calls = () => readJsonl<Record<string, unknown>>(join(dir, "calls.jsonl"));

    beforeAll(() => {
        dir = mkdtempSync(join(tmpdir(), "keyed-server-"));
        turns = join(dir, "turns.jsonl");
        for (const each of ROWS) appendRow(turns, each);
        writeFileSync(join(dir, "calls.jsonl"), "");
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
        expect(listed.map((tool: any) => [tool.name, tool.inputSchema.required])).toEqual([
            ["lookup", ["id"]],
            ["search", ["query"]],
        ]);
        expect((await request("resources/list")).error.code).toBe(-32601);
    });

    it("answers a call from the log as it stands, and logs its arguments, key and row ids", async () => {
        const before = calls().length;
        const asked = { query: "ledger port", limit: 2 };
        const first = await call("search", asked);
        expect(JSON.parse(first.text).map((hit: any) => hit.id)).toEqual(["0:1"]);
        appendRow(turns, row("0:2", 2, "Set the ledger port to 41777."));
        const log = readFileSync(turns, "utf8");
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
        expect(readFileSync(turns, "utf8")).toBe(log);
    });

    it("does not start beside a missing log, which would read as one without a turn", () => {
        const { exitCode } = Bun.spawnSync(
            [process.execPath, join(import.meta.dir, "keyed-server.ts"), join(dir, "absent")],
            { env: {}, stdin: "ignore", stderr: "ignore" },
        );
        expect(exitCode).toBe(1);
    });

    it("refuses arguments of another kind, goes on serving, and logs the refused call", async () => {
        const before = calls().length;
        const refused = [
            ["lookup", {}],
            ["search", { query: 7 }],
            ["search", { query: "ledger", limit: 0 }],
            ["search", { query: "ledger", limit: 1.5 }],
            ["forget", { id: "0:1" }],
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
