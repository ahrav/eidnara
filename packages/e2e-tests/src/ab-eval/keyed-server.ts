/**
 * A stdio MCP server over the log of a keyed arm, run as `bun keyed-server.ts <the arm's keyed directory>`. It offers
 * `lookup` and `search`, reads the log at each call and holds no state. Each call appends a line to the call log: the
 * tool, its arguments, the ids of the rows it returned, a key that two calls share when they ask the same, and
 * `isError` where the server refused the arguments.
 */
import { createHash } from "node:crypto";
import { accessSync, appendFileSync } from "node:fs";
import { join } from "node:path";
import { canonicalJson } from "../canonical-json";
import { CALLS_FILE, lookup, search, TURNS_FILE } from "./keyed-log";

interface Request {
    id?: number | string;
    method?: string;
    params?: { protocolVersion?: string; name?: string; arguments?: Record<string, unknown> };
}

const dir = process.argv[2];
if (dir === undefined) throw new Error("usage: keyed-server.ts <keyed directory>");
const turns = join(dir, TURNS_FILE);
const calls = join(dir, CALLS_FILE);
// A missing log would read as one without a turn, so the server starts beside a log alone.
accessSync(turns);

const TOOLS = [
    {
        name: "lookup",
        description:
            "Return the one earlier turn of this project that has exactly this id: the user's text, each tool call with its input and output, and the answer.",
        inputSchema: {
            type: "object",
            properties: { id: { type: "string" } },
            required: ["id"],
        },
    },
    {
        name: "search",
        description:
            "Find earlier turns of this project that hold every word of the query as a whole word, newest first and at most `limit` of them, 5 by default. Each result is the turn's id and a snippet; pass the id to lookup for the whole turn.",
        inputSchema: {
            type: "object",
            properties: { query: { type: "string" }, limit: { type: "integer", minimum: 1 } },
            required: ["query"],
        },
    },
];

interface Outcome {
    rows: string[];
    text: string;
    isError?: true;
}

function run(tool: string, { id, query, limit }: Record<string, unknown>): Outcome {
    if (tool === "lookup" && typeof id === "string") {
        const row = lookup(turns, { id });
        // On lines of its own per member, since OpenCode cuts a long result between lines.
        return row
            ? { rows: [row.id], text: JSON.stringify(row, null, 2) }
            : { rows: [], text: "No turn has this id." };
    }
    const limitOk = limit === undefined || (Number.isInteger(limit) && Number(limit) > 0);
    if (tool === "search" && typeof query === "string" && limitOk) {
        const hits = search(turns, { query, limit: limit as number | undefined });
        return { rows: hits.map((hit) => hit.id), text: JSON.stringify(hits) };
    }
    return { rows: [], text: `${tool} does not take these arguments.`, isError: true };
}

function answer({ method, params }: Request): Record<string, unknown> | undefined {
    switch (method) {
        case "initialize":
            return {
                protocolVersion: params?.protocolVersion ?? "2024-11-05",
                capabilities: { tools: {} },
                serverInfo: { name: "keyed", version: "1.0.0" },
            };
        case "tools/list":
            return { tools: TOOLS };
        case "tools/call": {
            const { name = "", arguments: given = {} } = params ?? {};
            const { rows, text, ...failed } = run(name, given);
            const key = createHash("sha256")
                .update(canonicalJson([name, given]))
                .digest("hex");
            const line = { tool: name, arguments: given, key, rows, ...failed };
            appendFileSync(calls, `${JSON.stringify(line)}\n`);
            return { content: [{ type: "text", text }], ...failed };
        }
        default:
            return undefined;
    }
}

let rest = "";
process.stdin.setEncoding("utf8");
for await (const chunk of process.stdin) {
    const lines = (rest + chunk).split("\n");
    rest = lines.pop() as string;
    for (const line of lines) {
        if (line.trim().length === 0) continue;
        const request = JSON.parse(line) as Request;
        if (request.id === undefined) continue;
        const result = answer(request);
        const reply = result ? { result } : { error: { code: -32601, message: "unknown method" } };
        process.stdout.write(`${JSON.stringify({ jsonrpc: "2.0", id: request.id, ...reply })}\n`);
    }
}
