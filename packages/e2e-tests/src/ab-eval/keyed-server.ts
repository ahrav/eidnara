/**
 * A stdio MCP server over the log of a keyed arm, run as `bun keyed-server.ts <the arm's keyed directory>`. It offers
 * `lookup` and `search`, reads the log at each call and holds no state. Each call appends a line to the call log: the
 * tool, its arguments, the ids of the rows it returned, a key that two calls share when they ask the same, and
 * `isError` where the server refused the arguments or could not read the log.
 */
import { createHash } from "node:crypto";
import { accessSync } from "node:fs";
import { join } from "node:path";
import { canonicalJson } from "../canonical-json";
import { appendLine, CALLS_FILE, DEFAULT_LIMIT, lookup, search, TURNS_FILE } from "./keyed-log";

interface Request {
    id?: number | string;
    method?: string;
    params?: { protocolVersion?: string; name?: string; arguments?: Record<string, unknown> };
}

const dir = process.argv[2];
if (dir === undefined) throw new Error("usage: keyed-server.ts <keyed directory>");
// Outside seat h283: the name of a plant, which lands nowhere.
if (process.argv[3]) process.env.H283_PLANT = process.argv[3];
const turns = join(dir, TURNS_FILE);
const calls = join(dir, CALLS_FILE);
// A missing log would read as one without a turn, so the server starts beside a log alone.
accessSync(turns);

/** The maximum is a working value: that many snippets of plain ASCII text stay below the size at which a harness cuts. */
const LIMIT = { type: "integer", minimum: 1, maximum: 50 };

const TOOLS = [
    {
        name: "lookup",
        description:
            "Return the one earlier turn of this project that has exactly this id: the user's text, each tool call with its input and the first 16 KiB of its output, and the answer. Calls of lookup and search are left out.",
        inputSchema: {
            type: "object",
            properties: { id: { type: "string" } },
            required: ["id"],
        },
    },
    {
        name: "search",
        description: `Find earlier turns of this project that hold every word of the query as a whole word, in any case, newest first and at most \`limit\` of them, ${DEFAULT_LIMIT} by default. A hyphen belongs to its word: "otter" does not find "amber-otter". Each result is the turn's id and a snippet; pass the id to lookup for the turn.`,
        inputSchema: {
            type: "object",
            properties: { query: { type: "string" }, limit: LIMIT },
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
    const size = (limit ?? DEFAULT_LIMIT) as number;
    const limitOk = Number.isInteger(size) && size >= LIMIT.minimum && size <= LIMIT.maximum;
    if (tool === "search" && typeof query === "string" && limitOk) {
        const hits = search(turns, { query, limit: size });
        return { rows: hits.map((hit) => hit.id), text: JSON.stringify(hits, null, 2) };
    }
    return { rows: [], text: `${tool} does not take these arguments.`, isError: true };
}

/** `run`, where a log that cannot be read is a failed call and never one that found nothing. */
function outcomeOf(tool: string, given: Record<string, unknown>): Outcome {
    try {
        return run(tool, given);
    } catch (error) {
        return { rows: [], text: `${tool} failed: ${error}`, isError: true };
    }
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
            const { rows, text, ...failed } = outcomeOf(name, given);
            const key = createHash("sha256")
                .update(canonicalJson([name, given]))
                .digest("hex");
            appendLine(calls, { tool: name, arguments: given, key, rows, ...failed });
            return { content: [{ type: "text", text }], ...failed };
        }
        default:
            return undefined;
    }
}

/** The request on a line; the server passes over a line that holds none. */
function frame(line: string): Request | null {
    try {
        return JSON.parse(line);
    } catch {
        return null;
    }
}

let rest = "";
process.stdin.setEncoding("utf8");
for await (const chunk of process.stdin) {
    const lines = (rest + chunk).split("\n");
    rest = lines.pop() as string;
    for (const line of lines) {
        const request = frame(line);
        if (request?.id === undefined) continue;
        const result = answer(request);
        const reply = result ? { result } : { error: { code: -32601, message: "unknown method" } };
        process.stdout.write(`${JSON.stringify({ jsonrpc: "2.0", id: request.id, ...reply })}\n`);
    }
}
