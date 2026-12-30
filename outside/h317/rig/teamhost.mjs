#!/usr/bin/env node
// Seat h317's own host for one person's harness session: the smallest program that a team has to write, from
// docs/portable-contract.md alone, to give a harness session a grant. It is no part of the product.
//
// It is a Model Context Protocol server on standard input and output (as the product's tool mode is) and the trusted
// host of one `eidnara-host gateway` that it starts: it sends Bind of version 2 for the member's own workspace, a
// `reach` for each alias that the team's roster grants the member, and forwards a tool call as one Find or one Read.
// It follows the roster, the team's own file that the one who takes back edits: a grant that left the roster gets
// `end` with its `source`, a member that left it gets `end` of the binding, and a grant given again gets a new
// gateway, since an `end` is final. Every line it writes to the gateway and reads from it goes to its log with a time.
//
// Environment: XDG_DATA_HOME (the team's data root), TEAMHOST_GATEWAY (eidnara-host), TEAMHOST_ROSTER (the roster),
// TEAMHOST_WHO (the member), TEAMHOST_SESSION (a name for host_session), TEAMHOST_LOG (the log file).
import { spawn } from "node:child_process";
import { appendFileSync, readFileSync } from "node:fs";
import { createInterface } from "node:readline";

const { TEAMHOST_GATEWAY: GATEWAY, TEAMHOST_ROSTER: ROSTER, TEAMHOST_WHO: WHO, TEAMHOST_SESSION: SESSION, TEAMHOST_LOG: LOG } = process.env;
const log = (what, value) => appendFileSync(LOG, `${JSON.stringify({ at: new Date().toISOString(), who: WHO, session: SESSION, what, value })}\n`);
const roster = () => {
    try {
        return JSON.parse(readFileSync(ROSTER, "utf8")).members?.[WHO];
    } catch {
        return undefined;
    }
};

let gateway; // { child, handle, aliases: Map<alias, workspace>, ended: Set<alias>, bound: boolean, pending: Map<id, resolve> }
let ids = 0;
const ask = (g, operation, body) =>
    new Promise((resolve) => {
        if (g.child.exitCode !== null || g.child.signalCode !== null) return resolve({ outcome: "unavailable", host_note: "the gateway ended" });
        const request_id = `${operation[0]}-${++ids}`;
        g.pending.set(request_id, resolve);
        const line = JSON.stringify({ [operation]: { request_id, ...body } });
        log("to-gateway", line);
        g.child.stdin.write(`${line}\n`);
    });

async function start(entry) {
    const child = spawn(GATEWAY, ["gateway"], { stdio: ["pipe", "pipe", "pipe"] });
    const g = { child, handle: "", aliases: new Map(Object.entries(entry.grants ?? {})), ended: new Set(), bound: false, pending: new Map(), workspace: entry.workspace };
    createInterface({ input: child.stdout }).on("line", (line) => {
        log("from-gateway", line);
        try {
            const answer = JSON.parse(line);
            g.pending.get(answer.request_id)?.(answer);
            g.pending.delete(answer.request_id);
        } catch {
            /* no JSON: logged above */
        }
    });
    createInterface({ input: child.stderr }).on("line", (line) => log("gateway-log", line));
    child.on("exit", (code, signal) => {
        log("gateway-exit", { code, signal });
        for (const resolve of g.pending.values()) resolve({ outcome: "unavailable", host_note: "the gateway ended" });
        g.pending.clear();
        g.bound = false;
    });
    gateway = g;
    const bound = await ask(g, "bind", {
        versions: [2],
        workspace: entry.workspace,
        principal: WHO,
        host_session: `${SESSION}-${process.pid}-${Date.now()}`,
        sources: ["memory", ...g.aliases.keys()],
        operations: ["find", "read", "reach", "end"],
    });
    if (!bound.handle) return;
    g.handle = bound.handle;
    g.bound = true;
    if (g.aliases.size > 0) await ask(g, "reach", { handle: g.handle, sources: [...g.aliases].map(([source, workspace]) => ({ source, workspace })) });
}

// The roster is followed four times a second, as a host that reads its team's list does.
let busy = false;
let closing = false;
setInterval(async () => {
    if (busy || closing) return;
    busy = true;
    try {
        const entry = roster();
        const g = gateway;
        if (!g) return;
        if (!entry) {
            if (g.bound) {
                g.bound = false;
                log("roster", "the member left the roster: end of the binding");
                await ask(g, "end", { handle: g.handle });
            }
            return;
        }
        const wanted = new Map(Object.entries(entry.grants ?? {}));
        // An `end` is final: a member or a grant that the roster holds again gets a new gateway.
        if (!g.bound || [...wanted.keys()].some((alias) => g.ended.has(alias) || !g.aliases.has(alias))) {
            log("roster", "the roster grants again: a new gateway");
            g.child.kill("SIGTERM");
            await start(entry);
            return;
        }
        for (const alias of g.aliases.keys()) {
            if (wanted.has(alias) || g.ended.has(alias)) continue;
            g.ended.add(alias);
            log("roster", `the grant ${alias} left the roster: end of the source`);
            await ask(g, "end", { handle: g.handle, source: alias });
        }
    } finally {
        busy = false;
    }
}, 250);

const tools = () => [
    {
        name: "memory_find",
        description: "Search the team memory that this session's host is bound to. Pass search terms in `query`, source names in `sources` and the maximum result count in `limit`. The sources are `memory` (your own workspace) and each workspace that your team was granted, by its alias. The answer is the portable contract's Find answer, whole.",
        inputSchema: { type: "object", properties: { query: { type: "string" }, sources: { type: "array", items: { type: "string" } }, limit: { type: "integer" } }, required: ["query", "sources", "limit"], additionalProperties: false },
    },
    {
        name: "memory_read",
        description: "Read one record of the team memory. Pass the `source`, `key` and `revision` of a `memory_find` result. The answer is the portable contract's Read answer, whole.",
        inputSchema: { type: "object", properties: { source: { type: "string" }, key: { type: "string" }, revision: { type: "integer" } }, required: ["source", "key", "revision"], additionalProperties: false },
    },
];

const reply = (id, result) => process.stdout.write(`${JSON.stringify({ jsonrpc: "2.0", id, result })}\n`);
const fail = (id, code, message) => process.stdout.write(`${JSON.stringify({ jsonrpc: "2.0", id, error: { code, message } })}\n`);

async function call(name, args) {
    const g = gateway;
    if (!g) return { outcome: "unavailable", host_note: "no gateway" };
    if (name === "memory_find") return ask(g, "find", { handle: g.handle, query: args.query, sources: args.sources, limit: args.limit, deadline_ms: 5000 });
    if (name === "memory_read") return ask(g, "read", { handle: g.handle, source: args.source, key: args.key, revision: args.revision, deadline_ms: 5000 });
    return undefined;
}

const first = roster();
log("start", { roster: first ?? null });
if (first) await start(first);

createInterface({ input: process.stdin }).on("line", async (line) => {
    let message;
    try {
        message = JSON.parse(line);
    } catch {
        return;
    }
    const { id, method, params } = message;
    if (method === "initialize") return reply(id, { protocolVersion: params?.protocolVersion ?? "2025-11-25", capabilities: { tools: {} }, serverInfo: { name: "h317-teamhost", version: "0.0.1" } });
    if (method === "ping") return reply(id, {});
    if (method === "tools/list") return reply(id, { tools: tools() });
    if (method === "tools/call") {
        log("tool-call", params);
        const answer = await call(params?.name, params?.arguments ?? {});
        if (answer === undefined) return fail(id, -32602, `unknown tool ${params?.name}`);
        log("tool-answer", answer);
        return reply(id, { content: [{ type: "text", text: JSON.stringify(answer) }], structuredContent: answer, isError: false });
    }
    if (id !== undefined) fail(id, -32601, `method not found: ${method}`);
});
process.stdin.on("end", () => {
    closing = true;
    gateway?.child.kill("SIGTERM");
    log("end", "the harness closed the input");
    setTimeout(() => process.exit(0), 200);
});
