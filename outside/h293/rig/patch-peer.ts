// Seat h293: changes of the scripted model for the day of drops. bun patch-peer.ts
import { readFileSync, writeFileSync } from "node:fs";
let t = readFileSync("peer.ts", "utf8");
const must = (a: string, b: string): void => {
    if (!t.includes(a)) throw new Error(`not found: ${a.slice(0, 80)}`);
    t = t.replace(a, b);
};
// 1. A reply of several blocks: a text and any number of tool calls in one assistant message.
must(
    `type Reply = { kind: "text"; text: string } | { kind: "tool"; name: string; input: unknown };`,
    `type Reply = { kind: "text"; text: string } | { kind: "tool"; name: string; input: unknown } | { kind: "blocks"; text?: string; tools: Array<{ name: string; input: unknown }> };`,
);
// 2. The day of drops, ahead of the older conversation rules.
must(
    `    // The conversation: a tool's answer is read out; a question is searched once; a statement is acknowledged.`,
    `    const day = dayReply(body, tools);
    if (day) return { caller: "conversation", reply: day };
    // The conversation: a tool's answer is read out; a question is searched once; a statement is acknowledged.`,
);
must(
    `function decide(body: Body): { caller: string; reply: Reply } {`,
    `// ---- seat h293: the day of drops ----
// A typed line "STEP <n>" has the agent run ./gen.sh <n> a and ./gen.sh <n> b (two heavy outputs) and, in the same
// message, drop every earlier bash output that still stands with its tag and that no earlier eidnara_reduce named.
// The results are answered with "DONE step <n>: <word a> <word b>", the words from the ANSWER lines of the outputs.
// A typed line "LOOK <n> <part> <row>" asks for one row of an earlier output: read from the request where the
// output still stands, run again where it does not.
const resultText = (b: Block): string => (b.toolResult?.content ?? []).map((c) => c.text ?? JSON.stringify(c.json ?? "")).join("\\n");
function dayReply(body: Body, tools: string[]): Reply | undefined {
    const messages = body.messages ?? [];
    const last = messages.at(-1);
    const typedMessage = [...messages].reverse().find((m) => m.role === "user" && (m.content ?? []).some((b) => typeof b.text === "string" && /^(?:§\\d+§ )?(STEP|LOOK) \\d+/m.test(b.text)));
    if (!typedMessage) return undefined;
    const typedLine = textOf(typedMessage.content).split("\\n").map((l) => l.replace(/^§\\d+§ /, "").trim()).filter((l) => /^(STEP|LOOK) \\d+/.test(l)).at(-1) as string;
    // Only the newest typed message counts, and only while its turn runs: an assistant text behind it ends the turn.
    const at = messages.indexOf(typedMessage);
    const behind = messages.slice(at + 1);
    if (behind.some((m) => m.role === "assistant" && (m.content ?? []).some((b) => typeof b.text === "string" && /^(?:§\\d+§ )?(DONE|ROW|LOST) /.test(b.text)))) return undefined;
    const names = new Map<string, { name: string; input: Record<string, unknown> }>();
    for (const m of messages) for (const b of m.content ?? []) if (b.toolUse) names.set(b.toolUse.toolUseId, { name: b.toolUse.name, input: (b.toolUse.input ?? {}) as Record<string, unknown> });
    const outputs: Array<{ tag?: string; text: string; command: string; index: number }> = [];
    messages.forEach((m, index) => {
        for (const b of m.content ?? []) {
            if (!b.toolResult) continue;
            const call = names.get(b.toolResult.toolUseId);
            if (!call || call.name !== "bash") continue;
            const text = resultText(b);
            outputs.push({ tag: /^§(\\d+)§/.exec(text)?.[1], text, command: String(call.input.command ?? ""), index });
        }
    });
    const named = new Set<string>();
    for (const call of names.values()) if (call.name === "eidnara_reduce") for (const part of String(call.input.drop ?? "").split(",")) named.add(part.trim());
    const bashInput = (command: string): Record<string, unknown> => (tools.includes("todowrite") && !tools.includes("eidnara_note") ? { command } : toolHas(body, "bash", "description") ? { command, description: "print the rows" } : { command });
    const step = /^STEP (\\d+)/.exec(typedLine);
    const look = /^LOOK (\\d+) (\\w) (\\d+)/.exec(typedLine);
    const results = behind.filter((m) => m.role === "user").flatMap((m) => (m.content ?? []).filter((b) => b.toolResult));
    if (step) {
        const n = step[1] as string;
        if (results.length === 0) {
            const spent = outputs.filter((o) => o.index < at && o.tag && !named.has(o.tag) && o.text.length > 400).map((o) => o.tag as string);
            const calls = [{ name: "bash", input: bashInput(\`./gen.sh \${n} a\`) }, { name: "bash", input: bashInput(\`./gen.sh \${n} b\`) }];
            if (tools.includes("eidnara_reduce") && spent.length > 0) calls.push({ name: "eidnara_reduce", input: { drop: spent.join(",") } });
            return { kind: "blocks", tools: calls };
        }
        const words = outputs.filter((o) => o.index > at).map((o) => /ANSWER step \\d+ part \\w: (\\w+)/.exec(o.text)?.[1] ?? "none");
        return { kind: "text", text: \`DONE step \${n}: \${words.join(" ")}\` };
    }
    if (look) {
        const [, n, part, row] = look as unknown as [string, string, string, string];
        const needle = \`row \${row.padStart(5, "0")} of step \${n} part \${part}:\`;
        const found = outputs.map((o) => o.text.split("\\n").find((l) => l.includes(needle))).find((l) => l !== undefined);
        if (found) return { kind: "text", text: \`ROW \${found.replace(/^§\\d+§ /, "").slice(0, 160)} (read \${results.length === 0 ? "from the request" : "from a second run"})\` };
        if (results.length === 0) return { kind: "blocks", tools: [{ name: "bash", input: bashInput(\`./gen.sh \${n} \${part}\`) }] };
        return { kind: "text", text: \`LOST row \${row} of step \${n} part \${part}: not in the request and not in the second run\` };
    }
    return undefined;
}
function toolHas(body: Body, name: string, property: string): boolean {
    const spec = (body.toolConfig?.tools ?? []).find((t) => t.toolSpec?.name === name) as { toolSpec?: { inputSchema?: { json?: { properties?: Record<string, unknown> } } } } | undefined;
    return spec?.toolSpec?.inputSchema?.json?.properties?.[property] !== undefined;
}

function decide(body: Body): { caller: string; reply: Reply } {`,
);
// 3. The stream of a reply of several blocks.
must(
    `    calls += 1;
    return Buffer.concat([
        encodeEvent("messageStart", { role: "assistant" }),
        encodeEvent("contentBlockStart", { contentBlockIndex: 0, start: { toolUse: { toolUseId: \`tooluse_h279_\${calls}\`, name: reply.name } } }),`,
    `    if (reply.kind === "blocks") {
        const events = [encodeEvent("messageStart", { role: "assistant" })];
        let index = 0;
        if (reply.text) {
            events.push(encodeEvent("contentBlockDelta", { contentBlockIndex: index, delta: { text: reply.text } }), encodeEvent("contentBlockStop", { contentBlockIndex: index }));
            index += 1;
        }
        for (const tool of reply.tools) {
            calls += 1;
            events.push(
                encodeEvent("contentBlockStart", { contentBlockIndex: index, start: { toolUse: { toolUseId: \`tooluse_h293_\${calls}\`, name: tool.name } } }),
                encodeEvent("contentBlockDelta", { contentBlockIndex: index, delta: { toolUse: { input: JSON.stringify(tool.input) } } }),
                encodeEvent("contentBlockStop", { contentBlockIndex: index }),
            );
            index += 1;
        }
        events.push(encodeEvent("messageStop", { stopReason: "tool_use" }), encodeEvent("metadata", { usage, metrics: { latencyMs: 1 } }));
        return Buffer.concat(events);
    }
    calls += 1;
    return Buffer.concat([
        encodeEvent("messageStart", { role: "assistant" }),
        encodeEvent("contentBlockStart", { contentBlockIndex: 0, start: { toolUse: { toolUseId: \`tooluse_h279_\${calls}\`, name: reply.name } } }),`,
);
must(
    `    const outputTokens = reply.kind === "text" ? Math.max(1, Math.ceil(reply.text.length / 4)) : 20;`,
    `    const outputTokens = reply.kind === "text" ? Math.max(1, Math.ceil(reply.text.length / 4)) : reply.kind === "blocks" ? 20 * reply.tools.length : 20;`,
);
// 4. What each request held, for the tables: the whole body's parts in the cache's order, the prefix it shares with the
// conversation's request before it, the tool results by size, the tags and the placeholders.
must(
    `let calls = 0;`,
    `const before = new Map<string, string>();
function measure(label: string, caller: string, body: Body): Record<string, unknown> {
    const whole = JSON.stringify([body.toolConfig ?? null, body.system ?? null, body.messages ?? []]);
    const key = \`\${label}|\${caller}\`;
    const prev = before.get(key) ?? "";
    let same = 0;
    const end = Math.min(prev.length, whole.length);
    while (same < end && prev.charCodeAt(same) === whole.charCodeAt(same)) same += 1;
    before.set(key, whole);
    const results = (body.messages ?? []).flatMap((m) => (m.content ?? []).filter((b) => b.toolResult).map((b) => resultText(b)));
    const cachePoints = JSON.stringify(body).split('"cachePoint"').length - 1;
    return {
        wholeChars: whole.length,
        sharedPrefixChars: same,
        results: results.length,
        resultChars: results.reduce((n, r) => n + r.length, 0),
        heavyResults: results.filter((r) => r.length > 4000).length,
        dropped: results.filter((r) => /\\[dropped\\]/.test(r) && r.length < 200).length,
        tagged: results.filter((r) => /^§\\d+§/.test(r)).length,
        tagsInRequest: whole.split("§").length - 1,
        cachePoints,
        roles: (body.messages ?? []).map((m) => \`\${m.role[0]}\${(m.content ?? []).map((b) => (b.toolUse ? "c" : b.toolResult ? "r" : typeof b.text === "string" ? "t" : "o")).join("")}\`).join(" "),
        firstMessageHead: textOf((body.messages ?? [])[0]?.content).slice(0, 300),
    };
}
let calls = 0;`,
);
must(
    `        log({ caller, model: decodeURIComponent(route[1] as string),`,
    `        const labelNow = cell();
        const seen = measure(labelNow, caller, body);
        if (existsSync(join(DIR, "keepbodies"))) {
            mkdirSync(join(DIR, "bodies", labelNow), { recursive: true });
            bodySeq += 1;
            writeFileSync(join(DIR, "bodies", labelNow, \`\${String(bodySeq).padStart(4, "0")}-\${caller}.json\`), raw);
        }
        log({ caller, seen, model: decodeURIComponent(route[1] as string),`,
);
must(`let calls = 0;`, `let calls = 0;\nlet bodySeq = 0;`);
// The peer's own summaries carry this seat's marks.
t = t.replaceAll("PICOMPACT-H279", "PICOMPACT-H293").replaceAll("OCCOMPACT-H279", "OCCOMPACT-H293").replaceAll("SUMMARY-H279", "SUMMARY-H293");
writeFileSync("peer.ts", t);
console.log("patched");
