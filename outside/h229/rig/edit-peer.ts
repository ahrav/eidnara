// One-time edit of the copied peer: adds the summary script, the CALL and FILL directives and a usage estimate.
import { readFileSync, writeFileSync } from "node:fs";
const file = "/data/tsw/tmp/h229.nEBdg8/rig/peer.ts";
let t = readFileSync(file, "utf8");
const must = (a: string, b: string): void => {
    if (!t.includes(a)) throw new Error(`missing: ${a.slice(0, 60)}`);
    t = t.replace(a, b);
};
must(
    `if (all.includes("<new_messages>")) return { caller: "history_summarizer", reply: { kind: "text", text: "<output><history_segments></history_segments><meta><unprocessed_from>1</unprocessed_from></meta></output>" } };`,
    `if (all.includes("<new_messages>")) return { caller: "history_summarizer", reply: { kind: "text", text: shortSummary(all) } };`,
);
must(
    `    const typed = lastUser.trim();`,
    `    const typed = lastUser.trim();
    // The person tells the scripted agent which tool to call: a line "CALL <tool> <json>"; "FILL <n>" asks for n KB of prose.
    const call = typed.split("\\n").map((l) => /^CALL (\\w+) (\\{.*\\})\\s*$/.exec(l.trim())).filter(Boolean).at(-1);
    if (call) {
        let input: unknown = {};
        try {
            input = JSON.parse(call[2] as string);
        } catch {
            input = {};
        }
        if (tools.includes(call[1] as string)) return { caller: "conversation", reply: { kind: "tool", name: call[1] as string, input } };
        return { caller: "conversation", reply: { kind: "text", text: \`NO SUCH TOOL \${call[1]}; tools: \${tools.join(", ")}\` } };
    }
    const fill = typed.split("\\n").map((l) => /^FILL (\\d+) (\\w+)\\s*$/.exec(l.trim())).filter(Boolean).at(-1);
    if (fill) {
        const word = fill[2] as string;
        const line = \`The \${word} module keeps its ledger of ordinary work in plain rows and each row is read again by the next step of the same \${word} pass. \`;
        return { caller: "conversation", reply: { kind: "text", text: line.repeat(Math.ceil((Number(fill[1]) * 1024) / line.length)) } };
    }`,
);
must(
    `function stream(reply: Reply): Buffer {
    const usage = { inputTokens: 10, outputTokens: 10, totalTokens: 20 };`,
    `function stream(reply: Reply, inputTokens = 10): Buffer {
    const outputTokens = reply.kind === "text" ? Math.max(1, Math.ceil(reply.text.length / 4)) : 20;
    const usage = { inputTokens, outputTokens, totalTokens: inputTokens + outputTokens };`,
);
must(`res.end(stream(reply));`, `res.end(stream(reply, Math.ceil(raw.length / 4)));`);
must(
    `function classifyAnswer(prompt: string): string {`,
    `// The summary of a fold, after the repository's own scripted summary (packages/e2e-tests/src/bedrock-peer/answers.ts),
// with each group's text cut to 160 characters so that a fold makes the request shorter.
function shortSummary(prompt: string): string {
    const open = prompt.indexOf("<new_messages>");
    const close = prompt.indexOf("</new_messages>", open);
    const lines: Array<[number, number, string]> = [];
    if (open >= 0 && close >= 0)
        for (const line of prompt.slice(open + "<new_messages>".length, close).split("\\n")) {
            const last = lines.at(-1);
            const m = /^\\[(\\d+)(?:-(\\d+))?\\] [^:]*: (.*)$/.exec(line);
            if (m && (last === undefined || Number(m[1]) === last[1] + 1)) lines.push([Number(m[1]), m[2] === undefined ? Number(m[1]) : Number(m[2]), (m[3] as string).replace(/\\u00ab[^\\u00bb]*\\u00bb/g, "")]);
            else if (last && line.trim().length > 0 && last[2].length < 400) last[2] += \` \${line.trim()}\`;
        }
    if (lines.length === 0) return "<output><history_segments></history_segments><meta><unprocessed_from>1</unprocessed_from></meta></output>";
    const esc = (s: string): string => s.replaceAll("&", "&amp;").replaceAll("<", "&lt;").replaceAll(">", "&gt;");
    let segments = "";
    for (let at = 0; at < lines.length; at += 5) {
        const group = lines.slice(at, at + 5);
        const start = (group[0] as [number, number, string])[0];
        const end = (group.at(-1) as [number, number, string])[1];
        const text = esc(group.map(([, , x]) => x.slice(0, 60)).join("; ").slice(0, 160));
        segments += \`<history_segment start="\${start}" end="\${end}" title="messages \${start} to \${end}" episode_type="feature" importance="50"><p1>SUMMARY-H229 \${text}</p1><p2>SUMMARY-H229 \${text.slice(0, 80)}</p2><p3>messages \${start} to \${end}</p3><p4 /></history_segment>\`;
    }
    const next = (lines.at(-1) as [number, number, string])[1] + 1;
    return \`<output><history_segments>\${segments}</history_segments><meta><unprocessed_from>\${next}</unprocessed_from></meta></output>\`;
}

function classifyAnswer(prompt: string): string {`,
);
// The log keeps the request whole only up to 64 KB of its body; a longer one keeps its sizes and its head and tail.
must(
    `log({ caller, model: decodeURIComponent(route[1] as string), agent: req.headers["user-agent"], key: /Credential=([^/]+)/.exec(String(req.headers.authorization ?? ""))?.[1], reply, body });`,
    `const replyLogged = reply.kind === "text" && reply.text.length > 2000 ? { kind: "text", text: \`\${reply.text.slice(0, 300)} [cut of \${reply.text.length}]\` } : reply;
        log({ caller, model: decodeURIComponent(route[1] as string), agent: req.headers["user-agent"], key: /Credential=([^/]+)/.exec(String(req.headers.authorization ?? ""))?.[1], reply: replyLogged, bytes: raw.length, messages: (body.messages ?? []).length, body: raw.length <= 65536 ? body : undefined, cut: raw.length > 65536 ? digest(body) : undefined });`,
);
must(
    `let calls = 0;`,
    `// Of a long request: each message's role, its size and the first 200 characters of its text, and the system text's head.
function digest(body: Body): unknown {
    return {
        system: textOf(body.system as Block[] | undefined).slice(0, 3000),
        tools: (body.toolConfig?.tools ?? []).map((t) => t.toolSpec?.name ?? ""),
        messages: (body.messages ?? []).map((m) => {
            const text = textOf(m.content);
            const kinds = (m.content ?? []).map((b) => (b.toolUse ? "toolUse" : b.toolResult ? "toolResult" : "text")).join(",");
            return { role: m.role, kinds, chars: text.length, head: text.slice(0, 200), marks: [...text.matchAll(/<\\/?(project-memory|session-history|project-docs|history_segment|compacted-history|summary)[^>]*>/g)].map((x) => x[0]).slice(0, 12), hasSummary: text.includes("SUMMARY-H229"), memory: /<project-memory>[\\s\\S]*?<\\/project-memory>/.exec(text)?.[0]?.slice(0, 3000) };
        }),
    };
}

let calls = 0;`,
);
writeFileSync(file, t);
console.log("edited");
