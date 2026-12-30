/**
 * Outside seat h365 (use, ergonomics; O5.3): a consumer of `transform`, written from Sections 7.10.3 to 7.10.5 of
 * `docs/host-wire-protocol.md` by a developer who has the document alone. Each rule below names the sentence of the
 * document it was taken from; each fact taken from anywhere else is marked "OUTSIDE THE DOCUMENT".
 *
 * No part of a tree that lands: the file asserts nothing about the product and stands on the seat's own branch.
 */
import { createHash } from "node:crypto";

export type Json = Record<string, unknown>;

/** A `pi` native row (7.10.3, `native_messages`): `{"id", "type", "parentId", "message"}` and the optional members beside. */
export interface Row {
    id: string;
    type?: string;
    parentId?: string | null;
    message: Json;
    userTyped?: unknown;
    typedLine?: unknown;
    typedAt?: unknown;
}

export interface Boundary {
    mid: string;
    sequence: number;
}

/** One request and what came back, as the record keeps it. */
export interface Exchange {
    n: number;
    label: string;
    at: string;
    sent: Json;
    window: { from: string | null; to: string | null; rows: number };
    answer?: Json;
    error?: Json;
    applied?: {
        rows: number;
        inserted: { at: number; id: string; role: string; head: string }[];
        /** The host messages that the output holds: the first, the last, how many, and how many stand in it twice. */
        kept: { first: string | null; last: string | null; count: number; twice: number };
        /** The ranges that the output's history block names ("## a-b"), by the numbers in its headings. */
        told: string[];
        /** Host messages that are neither in the output nor under a range the history block names. */
        missing: string[];
        sha256: string;
    };
    refusedRecipe?: string;
}

const BULKY = ["operations", "timings", "host_directives", "project_memory"];

/** An answer without its bulky members, with the recipe told by its operations' shapes. */
export function slim(answer: Json): Json {
    const out: Json = {};
    for (const [key, value] of Object.entries(answer)) {
        if (!BULKY.includes(key)) out[key] = value;
    }
    const operations = answer.operations;
    if (Array.isArray(operations)) {
        out.operations_shape = operations.map((op: Json) =>
            op.op === "keep"
                ? `keep(${String(op.source)},${String(op.start)},${String(op.count)})`
                : `insert(${Array.isArray(op.values) ? op.values.length : "?"})`,
        );
    }
    return out;
}

export function textOf(message: Json | undefined): string {
    const content = message?.content;
    if (typeof content === "string") return content;
    if (!Array.isArray(content)) return "";
    return (content as { type?: string; text?: string }[])
        .filter((part) => part.type === "text")
        .map((part) => part.text ?? "")
        .join("\n");
}

export function sha(value: unknown): string {
    return createHash("sha256").update(JSON.stringify(value)).digest("hex");
}

export class RecipeRefused extends Error {}

function keptOf(output: Row[], host: Row[]): { first: string | null; last: string | null; count: number; twice: number } {
    const hostIds = new Set(host.map((row) => row.id));
    const kept = output.filter((row) => hostIds.has(row.id)).map((row) => row.id);
    return { first: kept[0] ?? null, last: kept.at(-1) ?? null, count: kept.length, twice: kept.length - new Set(kept).size };
}

/** The headings of the history block: "## 1-32 · ..." names the messages 1 to 32. */
function toldOf(output: Row[]): string[] {
    const out: string[] = [];
    for (const row of output) {
        const text = textOf(row.message);
        // m0 holds <session-history>, m1 <session-history-since> with <new-history_segments>; both are rows of the daemon's own making.
        if (!row.id.startsWith("eidnara:")) continue;
        for (const match of text.matchAll(/^## (\d+)-(\d+)/gm)) out.push(`${match[1]}-${match[2]}`);
    }
    return out;
}

/** The seat's host messages are m1, m2, ...; a message counts as given where the output holds it or a heading covers its number. */
function missingOf(output: Row[], host: Row[]): string[] {
    const held = new Set(output.map((row) => row.id));
    const ranges = toldOf(output).map((range) => range.split("-").map(Number) as [number, number]);
    const missing: string[] = [];
    host.forEach((row, index) => {
        const n = index + 1;
        if (held.has(row.id)) return;
        if (ranges.some(([from, to]) => n >= from && n <= to)) return;
        missing.push(row.id);
    });
    return missing;
}

/**
 * 7.10.5: "The recipe is an ordered array of operations whose results, concatenated, are the output array:
 * keep copies `count` whole values starting at `start`, and insert inserts complete values. Omission deletes."
 * "A consumer ... validates it whole against both sources ... before building anything".
 */
export function applyRecipe(operations: unknown, input: Row[], previous: Row[] | null): Row[] {
    if (!Array.isArray(operations)) throw new RecipeRefused("no operations array");
    for (const op of operations as Json[]) {
        if (op.op === "keep") {
            const source = op.source === "input" ? input : op.source === "previous" ? previous : undefined;
            if (source === undefined) throw new RecipeRefused(`keep from unknown source ${String(op.source)}`);
            if (source === null) throw new RecipeRefused("keep from previous, and the consumer holds no previous output");
            const start = op.start as number;
            const count = op.count as number;
            if (!Number.isSafeInteger(start) || !Number.isSafeInteger(count) || start < 0 || count < 0)
                throw new RecipeRefused("keep with a start or count that is no whole number");
            if (start + count > source.length)
                throw new RecipeRefused(
                    `keep(${String(op.source)},${start},${count}) reaches past the source's ${source.length} values`,
                );
        } else if (op.op === "insert") {
            if (!Array.isArray(op.values)) throw new RecipeRefused("insert without values");
        } else {
            throw new RecipeRefused(`unknown op ${String(op.op)}`);
        }
    }
    const out: Row[] = [];
    for (const op of operations as Json[]) {
        if (op.op === "keep") {
            const source = (op.source === "input" ? input : previous) as Row[];
            out.push(...source.slice(op.start as number, (op.start as number) + (op.count as number)));
        } else {
            out.push(...(op.values as Row[]));
        }
    }
    return out;
}

export interface PassOptions {
    /** Whether the consumer applies the answer (publishes it in the place of its array). Default yes. */
    apply?: boolean;
    /** Whether the consumer takes the answer's `boundary` and `output_revision` as its own for the next pass. Default: as `apply`. */
    promote?: boolean;
    /** Members laid over the request as the document's rules give it. */
    overrides?: Json;
    /** Members taken out of the request. */
    omit?: string[];
    /** The window in the place of the one the rules give. */
    window?: Row[];
}

/**
 * The consumer's state between passes, by the document: its host array, the boundary it declares
 * ("The consumer declares it on its next pass", 7.10.5), and the output it applied under its revision
 * ("the revision of the consumer's retained, applied output, when it offers one", 7.10.3).
 */
export class Consumer {
    host: Row[] = [];
    boundary: Boundary | null = null;
    previous: { revision: string; output: Row[] } | null = null;
    /** What went to the model last: the applied output, or the raw array where nothing was applied. */
    lastToModel: Row[] = [];
    exchanges: Exchange[] = [];
    /** The whole body of the latest pass, for a case that sends it once more. */
    lastBody: Json | null = null;
    private n = 0;

    constructor(
        private readonly send: (body: Json) => Promise<Json>,
        readonly session: string,
        private readonly base: Json = {},
    ) {}

    /** 7.10.3, window rules: with a non-null boundary the window starts at the message `boundary.mid`; with `null` at the first message. */
    window(): Row[] {
        if (this.boundary === null) return this.host;
        const at = this.host.findIndex((row) => row.id === this.boundary?.mid);
        // The document does not say what a consumer does whose array no longer holds the boundary's message; this one sends its whole array.
        return at < 0 ? this.host : this.host.slice(at);
    }

    async pass(label: string, options: PassOptions = {}): Promise<Exchange> {
        this.n += 1;
        const window = options.window ?? this.window();
        const body: Json = {
            kind: "transform",
            session_id: this.session,
            boundary: this.boundary,
            // 7.10.3: "opaque revision token (1 to 128 UTF-8 bytes) naming this attempt's input snapshot".
            base_revision: `h365-${this.session}-${this.n}-${sha(window).slice(0, 16)}`,
            serializer_profile: "pi",
            render_config: "h365",
            native_messages: window,
            ...this.base,
            ...(this.previous ? { previous_output_revision: this.previous.revision } : {}),
            ...(options.overrides ?? {}),
        };
        for (const key of options.omit ?? []) delete body[key];
        this.lastBody = body;
        const { native_messages: _rows, ...scalars } = body;
        const exchange: Exchange = {
            n: this.n,
            label,
            at: new Date().toISOString(),
            sent: scalars,
            window: { from: window[0]?.id ?? null, to: window.at(-1)?.id ?? null, rows: window.length },
        };
        this.exchanges.push(exchange);
        let answer: Json;
        try {
            answer = await this.send(body);
        } catch (error) {
            const e = error as Json;
            exchange.error = {
                name: (error as Error).name,
                code: e.code,
                message: (error as Error).message,
                ...(e.kind === undefined ? {} : { kind: e.kind }),
                ...(e.reason === undefined ? {} : { reason: e.reason }),
                ...(e.data === undefined ? {} : { data: e.data }),
            };
            // 7.10.4: "A consumer that receives any error code above serves its raw array for that pass, or its last
            // applied output with the messages appended since, where it holds one."
            this.lastToModel = window;
            return exchange;
        }
        exchange.answer = slim(answer);
        const apply = options.apply ?? true;
        if (answer.status !== "ok") {
            // 7.10.1: `session_busy` and an unknown status are a declined pass: publish nothing, promote no state.
            this.lastToModel = window;
            return exchange;
        }
        if (!apply) {
            this.lastToModel = window;
            if (options.promote) this.promote(answer, null);
            return exchange;
        }
        let output: Row[];
        try {
            output = applyRecipe(answer.operations, window, this.previous?.output ?? null);
        } catch (error) {
            if (!(error instanceof RecipeRefused)) throw error;
            exchange.refusedRecipe = error.message;
            this.lastToModel = window;
            return exchange;
        }
        const inputIds = new Set(window.map((row) => row.id));
        exchange.applied = {
            rows: output.length,
            inserted: output
                .map((row, at) => ({ row, at }))
                .filter(({ row }) => !inputIds.has(row.id))
                .map(({ row, at }) => ({
                    at,
                    id: row.id,
                    role: String(row.message?.role),
                    head: textOf(row.message).slice(0, process.env.H365_FULL === "1" ? 20_000 : 240),
                })),
            kept: keptOf(output, this.host),
            told: toldOf(output),
            // 7.10.5: the result takes the place of the host array up to the end of the submitted window; what stands
            // behind the window (a suffix that follows) stays in the request by itself and is no part of the count.
            missing: missingOf(output, this.host.slice(0, this.host.findIndex((row) => row.id === window.at(-1)?.id) + 1 || this.host.length)),
            sha256: sha(output),
        };
        this.lastToModel = output;
        if (options.promote ?? true) this.promote(answer, output);
        return exchange;
    }

    /** Takes the answer's coordinates as the consumer's own for its next pass. */
    promote(answer: Json, output: Row[] | null): void {
        // 7.10.5, `boundary`: "the next allowed coverage boundary ... or `null` when the session holds no coverage. ... The consumer declares it on its next pass."
        this.boundary = (answer.boundary as Boundary | null | undefined) ?? null;
        if (output !== null && typeof answer.output_revision === "string")
            this.previous = { revision: answer.output_revision, output };
    }
}
