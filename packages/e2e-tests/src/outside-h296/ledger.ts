/**
 * Seat h296 (outside, explore, system): the two books of one session, reduced to one form.
 *
 * The harness's book is the request body that the provider received. The daemon's book is what its
 * context store holds for the session at that moment: the two texts it froze for the head of the
 * request (`m0`, `m1`), the segment that it rendered last (`boundary_id`), the stored summaries, and
 * the tag of every block that it numbered (`tags`, with the bytes each tag was minted over).
 *
 * Both are reduced to a list of identities with a digest each: `m0`, `m1`, and `§N§` for the block
 * that the daemon numbered N. `diffBooks` lays them side by side.
 */
import { Database } from "bun:sqlite";
import { createHash } from "node:crypto";

export interface Entry {
    /** `m0`, `m1`, `§N§`, or `raw:<index>` for a block of the request that carries no number. */
    id: string;
    /** The first sixteen hexadecimal digits of the SHA-256 of the text. */
    sha: string;
    bytes: number;
    kind: string;
    /** The made-up words of the script that the text begins with, as `TOOL-12`. */
    marker?: string;
    /** For a block of the daemon's book: the frozen edit that names it or its message, as `strip_stale_reduce`. */
    edit?: string;
}

export interface RequestBook {
    messages: number;
    bytes: number;
    m0?: Entry;
    m1?: Entry;
    /** The ranges of the summaries that the head shows, `1-9`, in order, `m0` first. */
    headings: string[];
    /** The numbered blocks behind the head, in order. */
    tagged: Entry[];
    /** Texts and tool results behind the head that carry no number: the daemon minted none for them. */
    untagged: Entry[];
    toolUses: number;
    /** `[dropped §N§]` and the like. */
    sentinels: string[];
    /** The script's markers that stand in the head (under a summary) and behind it. */
    markersInHead: string[];
    markersRaw: string[];
}

export interface Segment {
    seq: number;
    start: number;
    end: number;
    startId: string;
    endId: string;
}

export interface DaemonBook {
    present: boolean;
    rowVersion: number;
    m0?: Entry;
    m1?: Entry;
    boundaryId: string;
    coverageOrdinal: number | null;
    /** The newest segment that a pass has rendered, by the daemon's own record. */
    renderedSeq: number | null;
    foldedSeq: number | null;
    segments: Segment[];
    /** The ranges of the rendered segments, in order. */
    headings: string[];
    /** The number of the block the rendered boundary ends on; `null` without a boundary, `undefined` where no tag names it. */
    boundaryTag: number | null | undefined;
    /** The numbered blocks behind the boundary whose message the daemon still holds an identity for. */
    live: Entry[];
    /** The daemon's frozen edits other than the two head texts: `strip:stale_reduce:<mid>` and the like. */
    units: { key: string; kind: string; bytes: number }[];
    /** Numbered blocks behind the boundary whose message the daemon holds no identity for any more. */
    stale: number;
    pendingDrops: number;
    receiveCount: number;
    rejectCount: number;
    newestLiveBlockId: string | null;
    inputTokens: number;
    eidnaraFolds: boolean | null;
    revertEpoch: number | null;
}

const MARKER = /\b(PROMPT|TOOLB|TOOL|ANSWER)-(\d+)\b/;
const MARKERS = /\b(PROMPT|TOOLB|TOOL|ANSWER)-(\d+)\b/g;
const TAG = /^§(\d+)§ ?/;

export const digest = (text: string | Uint8Array): string =>
    createHash("sha256").update(text).digest("hex").slice(0, 16);

const markerOf = (text: string): string | undefined => MARKER.exec(text.slice(0, 200))?.[0];

const entry = (id: string, kind: string, text: string): Entry => {
    const marker = markerOf(text);
    return {
        id,
        sha: digest(text),
        bytes: Buffer.byteLength(text),
        kind,
        ...(marker ? { marker } : {}),
    };
};

/** The ranges in the headings of a head text, as `## 1-9 · messages 1 to 9`. */
export const headingsOf = (text: string): string[] =>
    [...text.matchAll(/^## (\d+-\d+) · /gm)].map(([, range]) => range as string);

interface Block {
    role: string;
    kind: string;
    text: string;
}

function blocksOf(messages: readonly { role?: string; content?: unknown }[]): Block[] {
    const blocks: Block[] = [];
    for (const { role = "", content } of messages) {
        if (typeof content === "string") {
            blocks.push({ role, kind: "text", text: content });
            continue;
        }
        if (!Array.isArray(content)) continue;
        for (const part of content as Record<string, unknown>[]) {
            if (part.type === "text")
                blocks.push({ role, kind: "text", text: String(part.text ?? "") });
            else if (part.type === "tool_use")
                blocks.push({ role, kind: "tool_use", text: JSON.stringify(part.input ?? {}) });
            else if (part.type === "tool_result") {
                const inner = part.content;
                const text =
                    typeof inner === "string"
                        ? inner
                        : Array.isArray(inner)
                          ? (inner as Record<string, unknown>[])
                                .map((item) => String(item.text ?? ""))
                                .join("\n")
                          : "";
                blocks.push({ role, kind: "tool_result", text });
            } else
                blocks.push({
                    role,
                    kind: String(part.type ?? "other"),
                    text: JSON.stringify(part),
                });
        }
    }
    return blocks;
}

/** The harness's book: what one request to the provider holds. */
export function requestBook(body: { messages?: unknown }): RequestBook {
    const messages = (Array.isArray(body.messages) ? body.messages : []) as {
        role?: string;
        content?: unknown;
    }[];
    const blocks = blocksOf(messages);
    const book: RequestBook = {
        messages: messages.length,
        bytes: Buffer.byteLength(JSON.stringify(messages)),
        headings: [],
        tagged: [],
        untagged: [],
        toolUses: 0,
        sentinels: [],
        markersInHead: [],
        markersRaw: [],
    };
    let at = 0;
    const [first, second] = blocks;
    if (
        first?.kind === "text" &&
        first.text.includes("<session-history>") &&
        !TAG.test(first.text)
    ) {
        book.m0 = entry("m0", "head", first.text);
        at = 1;
        if (second?.kind === "text" && second.role === "user" && !TAG.test(second.text)) {
            book.m1 = entry("m1", "head", second.text);
            at = 2;
        }
        const head = blocks.slice(0, at).map(({ text }) => text);
        book.headings = head.flatMap(headingsOf);
        book.markersInHead = [
            ...new Set(head.flatMap((text) => [...text.matchAll(MARKERS)].map(([all]) => all))),
        ];
    }
    blocks.slice(at).forEach((block, index) => {
        if (block.kind === "tool_use") {
            book.toolUses += 1;
            return;
        }
        for (const [all] of block.text.slice(0, 400).matchAll(/\[dropped §\d+§\]/g))
            book.sentinels.push(all);
        const tag = TAG.exec(block.text);
        const dropped = /^\[dropped §(\d+)§\]$/.exec(block.text.trim());
        if (tag)
            book.tagged.push(entry(`§${tag[1]}§`, block.kind, block.text.slice(tag[0].length)));
        else if (dropped) book.tagged.push(entry(`§${dropped[1]}§`, "dropped", block.text));
        else book.untagged.push(entry(`raw:${at + index}`, block.kind, block.text));
        const marker = markerOf(block.text);
        if (marker) book.markersRaw.push(marker);
    });
    return book;
}

const ABSENT: DaemonBook = {
    present: false,
    rowVersion: 0,
    boundaryId: "",
    coverageOrdinal: null,
    renderedSeq: null,
    foldedSeq: null,
    segments: [],
    headings: [],
    boundaryTag: null,
    live: [],
    units: [],
    stale: 0,
    pendingDrops: 0,
    receiveCount: 0,
    rejectCount: 0,
    newestLiveBlockId: null,
    inputTokens: 0,
    eidnaraFolds: null,
    revertEpoch: null,
};

const midOf = (block: string): string => block.replace(/#\d+$/, "");
const indexOf = (block: string): number => Number(/#(\d+)$/.exec(block)?.[1] ?? 0);

/**
 * The daemon's book: what its context store holds for `sessionId` now. `known` keeps, over the calls of one session, the
 * messages that the daemon has held an identity for: a numbered block whose message lost it was taken out of the session.
 */
export function daemonBook(
    dbPath: string,
    sessionId: string,
    known: Set<string> = new Set(),
): DaemonBook {
    const db = new Database(dbPath, { readonly: true });
    try {
        db.exec("PRAGMA busy_timeout = 5000");
        const row = db
            .query<{ row_version: number; core_state: string; meta: string }, [string]>(
                "SELECT row_version, core_state, meta FROM cache_state WHERE session_id = ?",
            )
            .get(sessionId);
        if (!row) return ABSENT;
        const core = JSON.parse(row.core_state) as {
            boundary_id?: string;
            frozen_units?: { key: string; frozen_payload?: unknown }[];
        };
        const meta = JSON.parse(row.meta) as Record<string, unknown>;
        const frozen = (key: string): Entry | undefined => {
            const payload = core.frozen_units?.find((unit) => unit.key === key)?.frozen_payload;
            return typeof payload === "string" ? entry(key, "head", payload) : undefined;
        };
        const segments = db
            .query<
                {
                    sequence: number;
                    start_message: number;
                    end_message: number;
                    start_message_id: string;
                    end_message_id: string;
                },
                [string]
            >(
                "SELECT sequence, start_message, end_message, start_message_id, end_message_id FROM history_segments WHERE session_id = ? ORDER BY sequence",
            )
            .all(sessionId)
            .map((s) => ({
                seq: s.sequence,
                start: s.start_message,
                end: s.end_message,
                startId: s.start_message_id,
                endId: s.end_message_id,
            }));
        const boundaryId = (core.boundary_id ?? "").trim();
        let boundaryTag: number | null | undefined = null;
        if (boundaryId !== "") {
            const exact = db
                .query<{ tag_number: number }, [string, string]>(
                    "SELECT tag_number FROM tags WHERE session_id = ? AND block_id = ?",
                )
                .get(sessionId, boundaryId);
            if (exact) boundaryTag = exact.tag_number;
            else {
                const same = db
                    .query<{ tag_number: number; block_id: string }, [string, string]>(
                        "SELECT tag_number, block_id FROM tags WHERE session_id = ? AND block_id LIKE ? || '#%'",
                    )
                    .all(sessionId, midOf(boundaryId))
                    .filter(({ block_id }) => indexOf(block_id) <= indexOf(boundaryId));
                boundaryTag =
                    same.length > 0
                        ? Math.max(...same.map(({ tag_number }) => tag_number))
                        : undefined;
            }
        }
        const mids = new Set(
            db
                .query<{ mid: string }, [string]>(
                    "SELECT mid FROM block_identities WHERE session_id = ?",
                )
                .all(sessionId)
                .map(({ mid }) => mid),
        );
        const behind = db
            .query<
                { tag_number: number; block_id: string; kind: string; source_bytes: Uint8Array },
                [string, number]
            >(
                "SELECT tag_number, block_id, kind, source_bytes FROM tags WHERE session_id = ? AND tag_number > ? ORDER BY tag_number",
            )
            .all(sessionId, boundaryTag ?? 0);
        for (const mid of mids) known.add(mid);
        const live = behind.filter(
            ({ block_id }) => mids.has(midOf(block_id)) || !known.has(midOf(block_id)),
        );
        const units = (core.frozen_units ?? [])
            .filter(({ key }) => key !== "m0" && key !== "m1")
            .map((unit) => ({
                key: unit.key,
                kind: String((unit as { kind?: unknown }).kind ?? ""),
                bytes:
                    typeof unit.frozen_payload === "string"
                        ? Buffer.byteLength(unit.frozen_payload)
                        : 0,
            }));
        /** The blocks that the daemon wrote a reminder or a hint behind, which a request shows with the block. */
        const appended = new Map<string, string>();
        for (const [table, text, kind] of [
            ["channel1_appends", "reminder_text", "reminder_appended"],
            ["user_hints", "hint_text", "hint_appended"],
        ] as const)
            for (const { block_id } of db
                .query<{ block_id: string }, [string]>(
                    `SELECT block_id FROM ${table} WHERE session_id = ? AND length(${text}) > 0`,
                )
                .all(sessionId))
                appended.set(block_id, kind);
        /** The frozen edit that names `block` or its message: the target is what stands behind the unit's last colon. */
        const editOf = (block: string): string | undefined =>
            units.find(({ key }) => {
                const target = key.slice(key.lastIndexOf(":") + 1);
                return target === block || target === midOf(block);
            })?.kind ?? appended.get(block);
        const trace = db
            .query<{ receive_count: number; reject_count: number }, [string]>(
                "SELECT receive_count, reject_count FROM pass_trace WHERE session_id = ?",
            )
            .get(sessionId);
        const drops = db
            .query<{ n: number }, [string]>(
                "SELECT count(*) AS n FROM pending_agent_drops WHERE session_id = ?",
            )
            .get(sessionId);
        const renderedSeq =
            (meta.coverage_history_segment_seq as number | null | undefined) ?? null;
        const usage = meta.last_usage as { current_total_input_tokens?: number } | undefined;
        return {
            present: true,
            rowVersion: row.row_version,
            m0: frozen("m0"),
            m1: frozen("m1"),
            boundaryId,
            coverageOrdinal: (meta.coverage_ordinal as number | null | undefined) ?? null,
            renderedSeq,
            foldedSeq: (meta.folded_history_segment_seq as number | null | undefined) ?? null,
            segments,
            headings: segments
                .filter(({ seq }) => renderedSeq !== null && seq <= renderedSeq)
                .map(({ start, end }) => `${start}-${end}`),
            boundaryTag,
            live: live.map(({ tag_number, block_id, kind, source_bytes }) => {
                const text = Buffer.from(source_bytes).toString("utf8");
                const edit = editOf(block_id);
                return { ...entry(`§${tag_number}§`, kind, text), ...(edit ? { edit } : {}) };
            }),
            units,
            stale: behind.length - live.length,
            pendingDrops: drops?.n ?? 0,
            receiveCount: trace?.receive_count ?? 0,
            rejectCount: trace?.reject_count ?? 0,
            newestLiveBlockId: (meta.newest_live_block_id as string | null | undefined) ?? null,
            inputTokens: usage?.current_total_input_tokens ?? 0,
            eidnaraFolds: (meta.eidnara_folds as boolean | undefined) ?? null,
            revertEpoch: (meta.revert_epoch as number | undefined) ?? null,
        };
    } finally {
        db.close();
    }
}

export interface Difference {
    /**
     * `m0`, `m1`: the head text of the request is not the text that the daemon froze.
     * `sent-under-boundary`: a numbered block that the daemon holds under its rendered boundary is still sent.
     * `sent-unknown-number`: a numbered block is sent that the daemon holds no live tag for.
     * `held-not-sent`: the daemon holds a block as live behind its boundary, and the request lacks it.
     * `content`: a block is sent under its number with other bytes than the tag was minted over.
     * `sent-unnumbered`: a text or a tool result is sent that the daemon gave no number.
     * `twice`: a number stands twice. `summary-twice`: a range stands twice in the head.
     * `summary-beside`: a message of the script stands in the head's summaries and behind the head as itself.
     * `no-daemon-row`: the daemon holds no row for the session.
     */
    kind: string;
    detail: string;
}

const numberOf = (id: string): number => Number(id.slice(1, -1));
const show = (entries: readonly Entry[], most = 6): string =>
    `${entries.length}: ${entries
        .slice(0, most)
        .map(({ id, marker, bytes }) => `${id}${marker ? `=${marker}` : ""}(${bytes})`)
        .join(" ")}${entries.length > most ? " …" : ""}`;
const head = (entry: Entry | undefined): string =>
    entry ? `${entry.sha}(${entry.bytes})` : "none";

/** Where the request and the daemon's store tell two things of one session, at one request. */
export function diffBooks(request: RequestBook, daemon: DaemonBook): Difference[] {
    if (!daemon.present)
        return [{ kind: "no-daemon-row", detail: `request holds ${request.messages} messages` }];
    const out: Difference[] = [];
    if ((request.m0?.sha ?? "") !== (daemon.m0?.sha ?? ""))
        out.push({
            kind: "m0",
            detail: `request ${head(request.m0)} shows [${request.headings.join(",")}]; daemon froze ${head(daemon.m0)} and rendered [${daemon.headings.join(",")}]`,
        });
    if ((request.m1?.sha ?? "") !== (daemon.m1?.sha ?? ""))
        out.push({
            kind: "m1",
            detail: `request ${head(request.m1)}; daemon froze ${head(daemon.m1)}`,
        });
    const sent = new Map(request.tagged.map((entry) => [entry.id, entry]));
    const held = new Map(daemon.live.map((entry) => [entry.id, entry]));
    const under = (id: string): boolean =>
        daemon.boundaryTag !== null &&
        daemon.boundaryTag !== undefined &&
        numberOf(id) <= daemon.boundaryTag;
    const sentUnder = request.tagged.filter(({ id }) => !held.has(id) && under(id));
    const sentUnknown = request.tagged.filter(({ id }) => !held.has(id) && !under(id));
    const heldNotSent = daemon.live.filter(({ id, edit }) => !sent.has(id) && edit === undefined);
    const changed = request.tagged.filter(
        ({ id, sha, kind }) =>
            kind !== "dropped" &&
            held.has(id) &&
            held.get(id)?.sha !== sha &&
            held.get(id)?.edit === undefined,
    );
    const notShown = request.tagged.filter(
        ({ id, sha }) => held.get(id)?.edit !== undefined && held.get(id)?.sha === sha,
    );
    const unrecorded = request.tagged.filter(
        ({ id, kind }) => kind === "dropped" && held.has(id) && held.get(id)?.edit === undefined,
    );
    if (notShown.length > 0)
        out.push({
            kind: "edit-not-shown",
            detail: notShown
                .slice(0, 6)
                .map(
                    ({ id, marker }) =>
                        `${id}${marker ? `=${marker}` : ""} frozen as ${held.get(id)?.edit}, sent as minted`,
                )
                .join("; "),
        });
    if (unrecorded.length > 0)
        out.push({ kind: "dropped-without-record", detail: show(unrecorded) });
    if (sentUnder.length > 0)
        out.push({
            kind: "sent-under-boundary",
            detail: `boundary §${daemon.boundaryTag}§; ${show(sentUnder)}`,
        });
    if (sentUnknown.length > 0)
        out.push({ kind: "sent-unknown-number", detail: show(sentUnknown) });
    if (heldNotSent.length > 0) out.push({ kind: "held-not-sent", detail: show(heldNotSent) });
    if (changed.length > 0)
        out.push({
            kind: "content",
            detail: changed
                .slice(0, 6)
                .map(
                    ({ id, marker, bytes }) =>
                        `${id}${marker ? `=${marker}` : ""} sent ${bytes} bytes, minted over ${held.get(id)?.bytes}`,
                )
                .join("; "),
        });
    if (request.untagged.length > 0)
        out.push({ kind: "sent-unnumbered", detail: show(request.untagged) });
    const twice = request.tagged.filter(
        ({ id }, index) => request.tagged.findIndex((entry) => entry.id === id) < index,
    );
    if (twice.length > 0) out.push({ kind: "twice", detail: show(twice) });
    const rangesTwice = request.headings.filter(
        (range, index) => request.headings.indexOf(range) < index,
    );
    if (rangesTwice.length > 0) out.push({ kind: "summary-twice", detail: rangesTwice.join(",") });
    const inHead = new Set(request.markersInHead);
    const beside = [...new Set(request.markersRaw.filter((marker) => inHead.has(marker)))];
    if (beside.length > 0)
        out.push({
            kind: "summary-beside",
            detail: `${beside.length}: ${beside.slice(0, 8).join(" ")}`,
        });
    return out;
}

/** The rows of the daemon's store that the books are made of, as they stand, for the record of a difference. */
export function rawStore(dbPath: string, sessionId: string): Record<string, unknown> {
    const db = new Database(dbPath, { readonly: true });
    try {
        db.exec("PRAGMA busy_timeout = 5000");
        const all = (sql: string): unknown[] => db.query(sql).all(sessionId);
        const state = db
            .query<{ row_version: number; core_state: string; meta: string }, [string]>(
                "SELECT row_version, core_state, meta FROM cache_state WHERE session_id = ?",
            )
            .get(sessionId);
        const meta = state ? (JSON.parse(state.meta) as Record<string, unknown>) : null;
        if (meta) delete meta.history_summarizer;
        return {
            row_version: state?.row_version ?? null,
            core_state: state ? JSON.parse(state.core_state) : null,
            meta,
            history_segments: all(
                "SELECT sequence, start_message, end_message, start_message_id, end_message_id, title FROM history_segments WHERE session_id = ? ORDER BY sequence",
            ),
            tags: all(
                "SELECT tag_number, block_id, kind, token_count, length(source_bytes) AS bytes FROM tags WHERE session_id = ? ORDER BY tag_number",
            ),
            block_identities: all("SELECT mid FROM block_identities WHERE session_id = ?"),
            pending_agent_drops: all("SELECT * FROM pending_agent_drops WHERE session_id = ?"),
            reduce_command_ledger: all("SELECT * FROM reduce_command_ledger WHERE session_id = ?"),
            pass_trace: all(
                "SELECT last_received_at_ms, last_completed_at_ms, last_reject_error, reject_count, receive_count, last_divergence FROM pass_trace WHERE session_id = ?",
            ),
        };
    } finally {
        db.close();
    }
}

/** The script's markers that the daemon holds a numbered block for, over `sessions`: what was typed and read stands there by its first bytes. */
export function markersHeld(dbPath: string, sessions: readonly string[]): string[] {
    const db = new Database(dbPath, { readonly: true });
    try {
        db.exec("PRAGMA busy_timeout = 5000");
        const held = new Set<string>();
        for (const session of sessions) {
            const rows = db
                .query<{ head: string }, [string]>(
                    "SELECT CAST(substr(source_bytes, 1, 40) AS TEXT) AS head FROM tags WHERE session_id = ?",
                )
                .all(session);
            for (const { head } of rows) {
                const marker = markerOf(head ?? "");
                if (marker) held.add(marker);
            }
        }
        return [...held];
    } finally {
        db.close();
    }
}

/** What `session.status` answers under `"ledger": true` on the prototype's daemon. */
export interface RouteLedger {
    row_version: number;
    m0: { sha256: string; bytes: number } | null;
    m1: { sha256: string; bytes: number } | null;
    boundary_id: string;
    boundary_tag: number | null;
    /** The frozen edits by their key, and a reminder or a hint by the block it stands behind. */
    edits: { key: string; kind: string; block?: string }[];
    /** The numbered blocks behind the boundary; `held` where the block's message has a stored identity. */
    tags: {
        n: number;
        block_id: string;
        kind: string;
        sha256: string;
        bytes: number;
        held: boolean;
    }[];
}

/**
 * The daemon's book as its own route gives it, in the form of `daemonBook`, so that `diffBooks` lays a request
 * beside it. `known` keeps the messages that the route has shown as held, as `daemonBook` keeps them.
 */
export function bookFromRoute(ledger: RouteLedger, known: Set<string> = new Set()): DaemonBook {
    const head = (id: string, value: RouteLedger["m0"]): Entry | undefined =>
        value ? { id, sha: value.sha256, bytes: value.bytes, kind: "head" } : undefined;
    const units = ledger.edits
        .filter(({ block }) => block === undefined)
        .map(({ key, kind }) => ({ key, kind, bytes: 0 }));
    const editOf = (block: string): string | undefined =>
        units.find(({ key }) => {
            const target = key.slice(key.lastIndexOf(":") + 1);
            return target === block || target === midOf(block);
        })?.kind ?? ledger.edits.find((edit) => edit.block === block)?.kind;
    for (const { block_id, held } of ledger.tags) if (held) known.add(midOf(block_id));
    const live = ledger.tags.filter(({ block_id, held }) => held || !known.has(midOf(block_id)));
    return {
        ...ABSENT,
        present: true,
        rowVersion: ledger.row_version,
        m0: head("m0", ledger.m0),
        m1: head("m1", ledger.m1),
        boundaryId: ledger.boundary_id,
        boundaryTag: ledger.boundary_id === "" ? null : (ledger.boundary_tag ?? undefined),
        live: live.map(({ n, block_id, kind, sha256, bytes }) => {
            const edit = editOf(block_id);
            return { id: `§${n}§`, sha: sha256, bytes, kind, ...(edit ? { edit } : {}) };
        }),
        units,
        stale: ledger.tags.length - live.length,
    };
}
