// The requests of one turn against the store as it stands, ten runs each, for Pi and for OpenCode.
// Usage: bun measure.ts <label> <out.jsonl> [runs]
import { appendFileSync } from "node:fs";
import { renderMemoryList } from "/data/tsw/checkout/packages/opencode-plugin/src/shared/memory-list";
import { executeEidnaraSearch } from "/data/tsw/checkout/packages/opencode-plugin/src/tools/eidnara-search/execute";
import { firstPass, kernel, now, open, PROJECT, type Session, stats } from "./lib";

const label = process.argv[2];
const out = process.argv[3];
const RUNS = Number(process.argv[4] ?? 10);
const stamp = Date.now();
const emit = (row: Record<string, unknown>) => {
    appendFileSync(out, `${JSON.stringify({ label, ...row })}\n`);
    console.log(JSON.stringify({ label, ...row }));
};
const summary = (xs: number[]) => {
    const s = stats(xs);
    return { min: +s.min.toFixed(2), med: +s.med.toFixed(2), max: +s.max.toFixed(2), all: xs.map((x) => +x.toFixed(2)) };
};

function secondPass(s: Session, text: string): Record<string, unknown> {
    const body = firstPass(s, text, "b");
    const [u1] = body.native_messages as any[];
    const pi = s.harness === "pi";
    const a1 = pi
        ? { type: "message", id: `${s.session}-m2`, parentId: u1.id,
            message: { role: "assistant", content: [{ type: "text", text: "Done." }], usage: {}, stopReason: "stop", timestamp: Date.now() } }
        : { info: { id: `${s.session}-m2`, sessionID: s.session, role: "assistant" }, parts: [{ type: "text", text: "Done." }] };
    const u2 = pi
        ? { type: "message", id: `${s.session}-m3`, parentId: `${s.session}-m2`,
            message: { role: "user", content: "Thanks, and now the next step.", timestamp: Date.now() } }
        : { info: { id: `${s.session}-m3`, sessionID: s.session, role: "user" }, parts: [{ type: "text", text: "Thanks, and now the next step." }] };
    body.native_messages = [u1, a1, u2];
    return body;
}

// A daemon that has just been started serves no memory while its kernel store opens: wait for the first block.
for (let poll = 0; ; poll++) {
    const p = await open("pi", `h156-wait-${label}-${stamp}-${poll}`);
    const pass = await p.call(firstPass(p, "Please list the open tasks of this week.", "a"));
    await p.close();
    if (JSON.stringify(pass.operations ?? "").includes("<project-memory>")) break;
    if (poll > 3000) throw new Error("no block after five minutes");
    await new Promise((resolve) => setTimeout(resolve, 100));
}

for (const harness of ["pi", "opencode"]) {
    // The block: a new session's first pass, then the same session's second turn.
    const first: number[] = [];
    const second: number[] = [];
    const handler: number[] = [];
    let responseBytes = 0;
    let blockBytes = 0;
    let blockRows = 0;
    let truncated: unknown;
    for (let run = 0; run < RUNS; run++) {
        const s = await open(harness, `h156-turn-${label}-${harness}-${stamp}-${run}`);
        const text = "Please list the open tasks of this week.";
        const t0 = now();
        const r = await s.call(firstPass(s, text, "a"));
        first.push(now() - t0);
        handler.push(r.timings?.handler_total ?? NaN);
        const body = JSON.stringify(r);
        responseBytes = body.length;
        const m0 = JSON.stringify(r.operations);
        const a = m0.indexOf("<project-memory>");
        const b = m0.indexOf("</project-memory>");
        blockBytes = a < 0 ? 0 : JSON.parse(`"${m0.slice(a, b + 17)}"`).length;
        blockRows = a < 0 ? 0 : (m0.slice(a, b).match(/mem_[0-9a-f]{32}: /g) ?? []).length;
        truncated = r.project_memory?.truncated;
        const t1 = now();
        const r2 = await s.call(secondPass(s, text));
        second.push(now() - t1);
        if (r2.status !== "ok") throw new Error(`second pass: ${JSON.stringify(r2).slice(0, 300)}`);
        await s.close();
    }
    emit({ what: "block_first_pass_ms", harness, ...summary(first), handler_total_ms: summary(handler),
        response_bytes: responseBytes, block_bytes: blockBytes, block_rows: blockRows, truncated });
    emit({ what: "second_turn_pass_ms", harness, ...summary(second) });

    const s = await open(harness, `h156-tools-${label}-${harness}-${stamp}`);
    const client = kernel(s);
    // The memory list: /eidnara-memory-mark list, page 1.
    const list: number[] = [];
    let listText = "";
    for (let run = 0; run < RUNS; run++) {
        const t0 = now();
        const page = await renderMemoryList({ client, projectRoot: PROJECT, request: { page: 1, words: [] } });
        list.push(now() - t0);
        listText = page?.text ?? "";
    }
    const read = (await client.read({ surface: "explicit_search", gated: false, cacheTokens: false })) as any;
    emit({ what: "memory_list_ms", harness, ...summary(list), head: listText.split("\n")[0],
        read_rows: read.rows?.length, read_truncated: read.truncated });

    // One search: a made-up word one statement holds, words that many hold, and a question of more than 16 words.
    const queries: [string, string][] = [
        ["one_word", "zq0000042"],
        ["common_words", "retry limit setting"],
        ["long_question", "which prefix do we always use when we name the scratch files that belong to the ledger module in this project today"],
    ];
    for (const [kind, query] of queries) {
        const times: number[] = [];
        let last: any;
        for (let run = 0; run < RUNS; run++) {
            const t0 = now();
            last = await executeEidnaraSearch(
                { kernelClient: () => client, resolveProjectPath: (d) => d },
                { query } as any,
                { sessionID: s.session, directory: PROJECT },
            );
            times.push(now() - t0);
        }
        emit({ what: `search_${kind}_ms`, harness, ...summary(times), status: last.status, reason: last.reason,
            delivered: last.delivered?.length, omitted: last.omittedCount, text_head: String(last.text).slice(0, 160) });
    }
    await s.close();

    // One statement's road: the typed line, the extraction work, the answer, and the read that shows it stored.
    const capture: number[] = [];
    const next: number[] = [];
    const submit: number[] = [];
    const shown: number[] = [];
    const road: number[] = [];
    let existing = 0;
    let promptBytes = 0;
    for (let run = 0; run < RUNS; run++) {
        const session = await open(harness, `h156-road-${label}-${harness}-${stamp}-${run}`);
        const word = `zr${String(stamp % 10_000_000).padStart(7, "0")}${harness[0]}${run}`;
        const text = `The release notes of this project always carry the tag ${word}.`;
        const t0 = now();
        const accepted = await session.call({ method: "memory.capture", messages: [{ id: `road-${word}`, role: "user", text }] });
        const t1 = now();
        if (accepted.state !== "accepted") throw new Error(JSON.stringify(accepted));
        const work = await session.call({ method: "memory.capture.next" });
        const t2 = now();
        if (work.state !== "work") throw new Error(JSON.stringify(work).slice(0, 300));
        const sources = JSON.parse(work.prompt);
        existing = sources.existing_memories.length;
        promptBytes = work.prompt.length;
        const output = JSON.stringify({ version: 1, decisions: sources.messages.map((m: any) => ({ message_id: m.id,
            memories: [{ category: "PROJECT_RULES", content: m.text, quote: m.text, lifetime: "lasting", speaker: "user" }] })) });
        const done = await session.call({ method: "memory.capture.submit", lease: work.lease, model: work.model, output });
        const t3 = now();
        if (done.state !== "processed") throw new Error(JSON.stringify(done));
        const page = await renderMemoryList({ client: kernel(session), projectRoot: PROJECT, request: { page: 1, words: [word] } });
        const t4 = now();
        if (!page?.text.includes(word)) throw new Error(`not stored: ${page?.text.slice(0, 200)}`);
        capture.push(t1 - t0); next.push(t2 - t1); submit.push(t3 - t2); shown.push(t4 - t3); road.push(t4 - t0);
        await session.close();
    }
    emit({ what: "statement_road_ms", harness, ...summary(road), capture: summary(capture), next: summary(next),
        submit: summary(submit), list_by_word: summary(shown), existing_memories_in_prompt: existing, prompt_bytes: promptBytes });
}
process.exit(0);
