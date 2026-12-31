// Outside seat h432 (explore, fields): what Pi's executor sends for an extraction work, at the tip and with the
// prototype's pieces, through pi-ai's own Anthropic Messages adapter to a listener of this file's own.
//
// The listener stands where the provider would. It answers every request with a scripted answer, and it states the
// usage that a prompt cache gives by the rule that Anthropic publishes for its own: a request is kept up to each
// block that carries a marker, and a later request reads the longest kept part that it opens with, looked for at
// the ends of its blocks up to its last marker. Bytes over four stand for tokens. It is this file's model of a
// provider's cache and no measurement of a provider: a kept part lives for five minutes, or for an hour where its
// marker asks for that, from the last request that marked it. Nothing here leaves the host.
//
//   PATH=/opt/node/line-24/bin:$PATH bun test src/outside-h432-prompt-pieces.test.ts          (in packages/pi-plugin)
//   H432_WORKS=<file> ... the same, with the works that the daemon's test `h432_works_of_one_session_for_the_replay`
//   wrote; a row of the replay's table is a line that begins `H432|B|`.

import { expect, it } from "bun:test";
import { readFileSync } from "node:fs";
import type { Api, Model } from "@earendil-works/pi-ai/compat";
import type { NativeCaptureWork } from "@eidnara/opencode/shared/memory-capture";
import {
    piMemoryCaptureExecutor,
    promptPieces,
    withCacheMarkersBehind,
    withoutConversationCacheMarkers,
} from "./memory-capture-native";

/** A block of a request, whether it carries a marker, and the seconds for which the marker asks the cache to keep it. */
type Block = { text: string; marked: boolean; life: number };

/** The blocks of a Messages request in the order a cache reads them: the system's, then each message's. */
function blocksOf(body: Record<string, unknown>): Block[] {
    const blocks: Block[] = [];
    const take = (content: unknown) => {
        if (typeof content === "string") blocks.push({ text: content, marked: false, life: 0 });
        for (const block of Array.isArray(content) ? content : []) {
            const { text, cache_control: marker } = block as {
                text?: string;
                cache_control?: { ttl?: string };
            };
            const life = marker?.ttl === "1h" ? 3600 : 300;
            blocks.push({ text: text ?? "", marked: marker !== undefined, life });
        }
    };
    take(body.system);
    for (const message of body.messages as { content: unknown }[]) take(message.content);
    return blocks;
}

/** The fewest tokens that the published rule keeps: 1,024 for most models, 4,096 for some. */
const LEAST_KEPT_TOKENS = 1024;
const tokens = (bytes: number) => Math.ceil(bytes / 4);

/** A provider's place: a listener that answers every request and keeps a prompt cache by the published rule. */
function provider(least = LEAST_KEPT_TOKENS) {
    // Each kept part, and the second at which the cache lets go of it. A test steps the clock.
    const kept = new Map<string, number>();
    const clock = { now: 0 };
    const holds = (part: string) => (kept.get(part) ?? -1) > clock.now;
    const requests: {
        body: Record<string, unknown>;
        read: number;
        written: number;
        fresh: number;
    }[] = [];
    const server = Bun.serve({
        hostname: "127.0.0.1",
        port: 0,
        async fetch(request) {
            const body = (await request.json()) as Record<string, unknown>;
            const blocks = blocksOf(body);
            // The request up to the end of each block, as the bytes that a cache compares.
            const upTo = blocks.map((_, at) =>
                blocks
                    .slice(0, at + 1)
                    .map((block) => block.text)
                    .join("\u0000"),
            );
            const total = Buffer.byteLength(upTo.at(-1) ?? "");
            const lastMark = blocks.map((block) => block.marked).lastIndexOf(true);
            let read = 0;
            for (let at = lastMark; at >= 0 && read === 0; at--)
                if (holds(upTo[at] ?? "")) read = Buffer.byteLength(upTo[at] ?? "");
            const marked = lastMark < 0 ? 0 : Buffer.byteLength(upTo[lastMark] ?? "");
            const written = tokens(marked) >= least ? Math.max(0, marked - read) : 0;
            blocks.forEach((block, at) => {
                const part = upTo[at] ?? "";
                if (block.marked && tokens(Buffer.byteLength(part)) >= least)
                    kept.set(part, clock.now + block.life);
            });
            const fresh = total - read - written;
            requests.push({ body, read, written, fresh });
            const usage = {
                input_tokens: tokens(fresh),
                cache_creation_input_tokens: tokens(written),
                cache_read_input_tokens: tokens(read),
                output_tokens: 1,
            };
            const events: [string, unknown][] = [
                [
                    "message_start",
                    {
                        type: "message_start",
                        message: {
                            id: "msg_1",
                            type: "message",
                            role: "assistant",
                            model: body.model,
                            content: [],
                            stop_reason: null,
                            stop_sequence: null,
                            usage,
                        },
                    },
                ],
                [
                    "content_block_start",
                    {
                        type: "content_block_start",
                        index: 0,
                        content_block: { type: "text", text: "" },
                    },
                ],
                [
                    "content_block_delta",
                    {
                        type: "content_block_delta",
                        index: 0,
                        delta: { type: "text_delta", text: '{"version":1,"decisions":[]}' },
                    },
                ],
                ["content_block_stop", { type: "content_block_stop", index: 0 }],
                [
                    "message_delta",
                    {
                        type: "message_delta",
                        delta: { stop_reason: "end_turn", stop_sequence: null },
                        usage: { output_tokens: 9 },
                    },
                ],
                ["message_stop", { type: "message_stop" }],
            ];
            const stream = events
                .map(([name, data]) => `event: ${name}\ndata: ${JSON.stringify(data)}\n\n`)
                .join("");
            return new Response(stream, { headers: { "content-type": "text/event-stream" } });
        },
    });
    return { server, requests, clock };
}

const model = (port: number): Model<Api> => ({
    id: "claude-sonnet-4-5",
    name: "Claude Sonnet 4.5",
    provider: "anthropic",
    api: "anthropic-messages",
    baseUrl: `http://127.0.0.1:${port}`,
    reasoning: false,
    input: ["text"],
    cost: { input: 0, output: 0, cacheRead: 0, cacheWrite: 0 },
    contextWindow: 200_000,
    maxTokens: 64_000,
});

/** Pi's executor on a registry that knows the one model and streams through pi-ai's own adapter. */
function executor(port: number) {
    const listed = model(port);
    return piMemoryCaptureExecutor({
        modelRegistry: {
            find: () => listed,
            getApiKeyAndHeaders: async () => ({ ok: true, apiKey: "test-key", headers: {} }),
        },
    } as never);
}

const work = (fields: Partial<NativeCaptureWork> & { prompt: string }): NativeCaptureWork => ({
    model: "anthropic/claude-sonnet-4-5",
    system: "S".repeat(6000),
    maxOutputTokens: 8192,
    maxOutputBytes: 131072,
    maxDurationMs: 90000,
    ...fields,
});

const row = (name: string, text: string) => `{"id":"${name}","content":"${text}"}`;
const prompt = (rows: string[], messages: string) =>
    `{"existing_memories":[${rows.join(",")}],"messages":[${messages}]}`;
/** The bytes of a prompt up to the end of its row `count`. */
const behind = (rows: string[], count: number) =>
    Buffer.byteLength(`{"existing_memories":[${rows.slice(0, count).join(",")}`);

it("cuts a prompt at the places its work names, and nowhere inside a character", () => {
    const rows = [row("m1", "ä".repeat(10)), row("m2", "日本語"), row("m3", "plain")];
    const whole = prompt(rows, '{"id":"source_1","text":"ö"}');
    expect(promptPieces(work({ prompt: whole }))).toEqual({ pieces: [whole], marked: [] });
    const cuts = [behind(rows, 2), behind(rows, 3)];
    const cut = promptPieces(
        work({ prompt: whole, promptCuts: cuts, promptMarks: [cuts[1] ?? 0] }),
    );
    expect(cut.marked).toEqual([1]);
    expect(
        promptPieces(work({ prompt: whole, promptCuts: cuts, promptMarks: cuts })).marked,
    ).toEqual([0, 1]);
    expect(cut.pieces).toEqual([
        `{"existing_memories":[${rows[0]},${rows[1]}`,
        `,${rows[2]}`,
        '],"messages":[{"id":"source_1","text":"ö"}]}',
    ]);
    expect(cut.pieces.join("")).toBe(whole);
});

it("sets the marker that Pi's provider set on the user message behind the kept piece, in its spelling", () => {
    const marker = { type: "ephemeral" };
    const anthropic = {
        system: [{ type: "text", text: "instructions", cache_control: marker }],
        messages: [
            {
                role: "user",
                content: [
                    { type: "text", text: "carried" },
                    { type: "text", text: "new rows" },
                    { type: "text", text: "messages", cache_control: marker },
                ],
            },
        ],
    };
    expect(withCacheMarkersBehind([1])(anthropic)).toEqual({
        system: anthropic.system,
        messages: [
            {
                role: "user",
                content: [
                    { type: "text", text: "carried" },
                    { type: "text", text: "new rows", cache_control: marker },
                    { type: "text", text: "messages" },
                ],
            },
        ],
    });
    const point = { cachePoint: { type: "default" } };
    const converse = {
        system: [{ text: "instructions" }, point],
        messages: [{ role: "user", content: [{ text: "rows" }, { text: "messages" }, point] }],
    };
    expect(withCacheMarkersBehind([0])(converse)).toEqual({
        system: converse.system,
        messages: [{ role: "user", content: [{ text: "rows" }, point, { text: "messages" }] }],
    });
    // A payload on which Pi set no marker gets none, and is otherwise what the tip sends.
    const unmarked = { messages: [{ role: "user", content: [{ type: "text", text: "rows" }] }] };
    expect(withCacheMarkersBehind([0])(unmarked)).toEqual(
        withoutConversationCacheMarkers(unmarked),
    );
    // Two marks, and a point behind each of two pieces.
    expect(withCacheMarkersBehind([0, 1])(anthropic)).toMatchObject({
        messages: [
            {
                content: [
                    { text: "carried", cache_control: marker },
                    { text: "new rows", cache_control: marker },
                    { type: "text", text: "messages" },
                ],
            },
        ],
    });
    expect(withCacheMarkersBehind([0, 1])(converse)).toMatchObject({
        messages: [{ content: [{ text: "rows" }, point, { text: "messages" }, point] }],
    });
    // A request carries four marks at the most: with three elsewhere, the last piece alone gets one.
    const full = {
        ...anthropic,
        system: [anthropic.system[0], anthropic.system[0], anthropic.system[0]],
    };
    expect(withCacheMarkersBehind([0, 1])(full)).toEqual({
        system: full.system,
        messages: [
            {
                role: "user",
                content: [
                    { type: "text", text: "carried" },
                    { type: "text", text: "new rows", cache_control: marker },
                    { type: "text", text: "messages" },
                ],
            },
        ],
    });
});

it("sends a work of the tip in one block with the system's marker alone, and a cut one with a marker behind its rows", async () => {
    const { server, requests } = provider();
    const run = executor(server.port ?? 0);
    const rows = Array.from({ length: 40 }, (_, at) => row(`m${at + 1}`, `rule ${at} `.repeat(20)));
    const usage: unknown[] = [];
    const report = (counts: unknown) => usage.push(counts);
    const more = [...rows, row("m41", "a new rule")];
    try {
        const signal = new AbortController().signal;
        // Two works of the tip: the same rows, other messages.
        await run(work({ prompt: prompt(rows, '"first"') }), signal, report);
        await run(work({ prompt: prompt(rows, '"second"') }), signal, report);
        // Two works of the prototype: the second holds the first's rows and one more.
        const third = [behind(rows, 40)];
        await run(
            work({ prompt: prompt(rows, '"third"'), promptCuts: third, promptMarks: third }),
            signal,
            report,
        );
        await run(
            work({
                prompt: prompt(more, '"fourth"'),
                promptCuts: [behind(rows, 40), behind(more, 41)],
                promptMarks: [behind(more, 41)],
            }),
            signal,
            report,
        );
    } finally {
        await server.stop(true);
    }
    // The marker is the one that Pi's provider sets by the user's own choice of how long its cache keeps a prompt.
    const marker = (requests[0]?.body.system as { cache_control: unknown }[])[0]?.cache_control;
    expect(marker).toMatchObject({ type: "ephemeral" });
    const blocks = requests.map(
        ({ body }) => (body.messages as { content: unknown }[])[0]?.content,
    );
    // The tip: the user's message is one block and carries no marker. The system's block carries one.
    expect(requests[0]?.body.system).toMatchObject([{ type: "text", cache_control: marker }]);
    expect(blocks[0]).toEqual([{ type: "text", text: prompt(rows, '"first"') }]);
    // The prototype: one block up to each cut, and the marker behind the last row.
    expect(blocks[2]).toEqual([
        { type: "text", text: `{"existing_memories":[${rows.join(",")}`, cache_control: marker },
        { type: "text", text: '],"messages":["third"]}' },
    ]);
    expect(blocks[3]).toEqual([
        { type: "text", text: `{"existing_memories":[${rows.join(",")}` },
        { type: "text", text: `,${more[40]}`, cache_control: marker },
        { type: "text", text: '],"messages":["fourth"]}' },
    ]);
    // What the listener's cache read of each request: nothing, the system, the system, the system and the forty rows.
    const system = 6000;
    expect(requests.map((request) => request.read)).toEqual([
        0,
        system,
        system,
        system + 1 + behind(rows, 40),
    ]);
    // The four counts that the executor hands on for the submit are the listener's.
    expect(usage).toHaveLength(4);
    expect(usage[3]).toMatchObject({ cache_read: Math.ceil((system + 1 + behind(rows, 40)) / 4) });
});

it("replays the works of a daemon's session through Pi's executor and counts what the listener's cache read", async () => {
    const path = process.env.H432_WORKS;
    if (!path) return;
    const lines = readFileSync(path, "utf8").split("\n").filter(Boolean);
    const works = lines.map((line) => JSON.parse(line) as Record<string, unknown>);
    // The price of a kept byte and of a read one, as parts of the price of a new one, that Anthropic publishes for a
    // cache of five minutes and of one hour. The equivalents are arithmetic on them, not a measurement.
    const prices = { short: 1.25, long: 2, read: 0.1 };
    const chosen = process.env.PI_CACHE_RETENTION;
    console.log(
        "H432|B|retention|seconds_between_works|order|calls|request_bytes|read_bytes|written_bytes|fresh_bytes|equivalents|reported_input|reported_cache_read|reported_cache_write|blocks_most",
    );
    try {
        for (const retention of ["short", "long"] as const) {
            // How long a cache is asked to keep a prompt is the user's own choice in Pi.
            process.env.PI_CACHE_RETENTION = retention;
            for (const pace of [0, 90, 240, 360, 900, 4000]) {
                for (const order of [...new Set(works.map((sent) => sent.order))]) {
                    const { server, requests, clock } = provider();
                    const run = executor(server.port ?? 0);
                    const reported = { input: 0, cache_read: 0, cache_write: 0 };
                    try {
                        for (const sent of works.filter((sent) => sent.order === order)) {
                            clock.now += pace;
                            const cuts = sent.prompt_cuts as number[] | null;
                            await run(
                                work({
                                    system: sent.system as string,
                                    prompt: sent.prompt as string,
                                    ...(cuts
                                        ? {
                                              promptCuts: cuts,
                                              promptMarks: sent.prompt_marks as number[],
                                          }
                                        : {}),
                                }),
                                new AbortController().signal,
                                (counts) => {
                                    reported.input += counts.input;
                                    reported.cache_read += counts.cache_read;
                                    reported.cache_write += counts.cache_write;
                                },
                            );
                        }
                    } finally {
                        await server.stop(true);
                    }
                    const sum = (of: (request: (typeof requests)[number]) => number) =>
                        requests.reduce((all, request) => all + of(request), 0);
                    const [read, written, fresh] = [
                        sum((request) => request.read),
                        sum((request) => request.written),
                        sum((request) => request.fresh),
                    ];
                    const equivalents = Math.round(
                        prices.read * read + prices[retention] * written + fresh,
                    );
                    const most = Math.max(...requests.map(({ body }) => blocksOf(body).length));
                    console.log(
                        `H432|B|${retention}|${pace}|${order}|${requests.length}|${read + written + fresh}|${read}|${written}|${fresh}|${equivalents}|${reported.input}|${reported.cache_read}|${reported.cache_write}|${most}`,
                    );
                }
            }
        }
    } finally {
        if (chosen === undefined) delete process.env.PI_CACHE_RETENTION;
        else process.env.PI_CACHE_RETENTION = chosen;
    }
}, 600_000);

it("replays the same works against a cache that keeps nothing under 4,096 tokens", async () => {
    const path = process.env.H432_WORKS;
    if (!path) return;
    const lines = readFileSync(path, "utf8").split("\n").filter(Boolean);
    const works = lines.map((line) => JSON.parse(line) as Record<string, unknown>);
    const chosen = process.env.PI_CACHE_RETENTION;
    console.log(
        "H432|E|least_kept_tokens|order|calls|request_bytes|read_bytes|written_bytes|fresh_bytes|equivalents|most_marked_tokens",
    );
    try {
        process.env.PI_CACHE_RETENTION = "short";
        for (const least of [1024, 4096]) {
            for (const order of [...new Set(works.map((sent) => sent.order))]) {
                const { server, requests } = provider(least);
                const run = executor(server.port ?? 0);
                try {
                    for (const sent of works.filter((sent) => sent.order === order)) {
                        const cuts = sent.prompt_cuts as number[] | null;
                        await run(
                            work({
                                system: sent.system as string,
                                prompt: sent.prompt as string,
                                ...(cuts
                                    ? {
                                          promptCuts: cuts,
                                          promptMarks: sent.prompt_marks as number[],
                                      }
                                    : {}),
                            }),
                            new AbortController().signal,
                        );
                    }
                } finally {
                    await server.stop(true);
                }
                const sum = (of: (request: (typeof requests)[number]) => number) =>
                    requests.reduce((all, request) => all + of(request), 0);
                const [read, written, fresh] = [
                    sum((request) => request.read),
                    sum((request) => request.written),
                    sum((request) => request.fresh),
                ];
                // The longest part of a request that ends behind a marker, in tokens as the listener counts them.
                const marked = Math.max(
                    ...requests.map(({ body }) => {
                        const blocks = blocksOf(body);
                        const last = blocks.map((block) => block.marked).lastIndexOf(true);
                        const part = blocks.slice(0, last + 1).map((block) => block.text);
                        return tokens(Buffer.byteLength(part.join("\u0000")));
                    }),
                );
                const equivalents = Math.round(0.1 * read + 1.25 * written + fresh);
                console.log(
                    `H432|E|${least}|${order}|${requests.length}|${read + written + fresh}|${read}|${written}|${fresh}|${equivalents}|${marked}`,
                );
            }
        }
    } finally {
        if (chosen === undefined) delete process.env.PI_CACHE_RETENTION;
        else process.env.PI_CACHE_RETENTION = chosen;
    }
}, 600_000);

it("replays works in the shapes that OpenCode 1.19.6 sent an extraction in on this host", async () => {
    // The repository's own OpenCode scenario (`packages/e2e-tests/tests/bedrock-only-opencode.test.ts`), run at the
    // tip on this host with each request written down as it arrived, showed thirteen extractions, each as one system
    // text ahead of a cache point and one user message of one text ahead of a cache point. In a second run, with the
    // stored rows handed in as an earlier message of the extraction's session (an experiment that is not kept),
    // OpenCode's own rule set a point behind the rows and one behind the rest. This sends works to the listener in
    // those shapes, in the listener's spelling and with OpenCode's own tail behind the system text left out: no
    // executor of the repository is under test here.
    const path = process.env.H432_WORKS;
    if (!path) return;
    const lines = readFileSync(path, "utf8").split("\n").filter(Boolean);
    const works = lines.map((line) => JSON.parse(line) as Record<string, unknown>);
    const marker = { type: "ephemeral" };
    const rowsEnd = (prompt: string) =>
        Buffer.byteLength(prompt.slice(0, prompt.indexOf('],"messages":[')));
    const shapes: [string, string, (sent: Record<string, unknown>) => number | undefined][] = [
        ["a mark behind the whole prompt", "Ranked", () => undefined],
        ["all rows as an earlier message", "Ranked", (sent) => rowsEnd(sent.prompt as string)],
        ["all rows as an earlier message", "Held", (sent) => rowsEnd(sent.prompt as string)],
        [
            "the rows up to the work's first mark as an earlier message",
            "Held",
            (sent) => (sent.prompt_marks as number[] | null)?.[0] ?? rowsEnd(sent.prompt as string),
        ],
    ];
    console.log(
        "H432|F|shape|order|calls|request_bytes|read_bytes|written_bytes|fresh_bytes|equivalents",
    );
    for (const [shape, order, cut] of shapes) {
        const { server, requests } = provider();
        try {
            for (const sent of works.filter((sent) => sent.order === order)) {
                const bytes = Buffer.from(sent.prompt as string);
                const at = cut(sent);
                const pieces =
                    at === undefined || at <= 0
                        ? [bytes.toString()]
                        : [bytes.subarray(0, at).toString(), bytes.subarray(at).toString()];
                const body = {
                    model: "claude-sonnet-4-5",
                    system: [{ type: "text", text: sent.system, cache_control: marker }],
                    messages: [
                        {
                            role: "user",
                            content: pieces.map((text) => ({
                                type: "text",
                                text,
                                cache_control: marker,
                            })),
                        },
                    ],
                };
                const answer = await fetch(`http://127.0.0.1:${server.port}/v1/messages`, {
                    method: "POST",
                    body: JSON.stringify(body),
                });
                await answer.text();
            }
        } finally {
            await server.stop(true);
        }
        const sum = (of: (request: (typeof requests)[number]) => number) =>
            requests.reduce((all, request) => all + of(request), 0);
        const [read, written, fresh] = [
            sum((request) => request.read),
            sum((request) => request.written),
            sum((request) => request.fresh),
        ];
        console.log(
            `H432|F|${shape}|${order}|${requests.length}|${read + written + fresh}|${read}|${written}|${fresh}|${Math.round(0.1 * read + 1.25 * written + fresh)}`,
        );
    }
}, 120_000);
