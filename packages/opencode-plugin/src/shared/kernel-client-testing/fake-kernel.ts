/**
 * An in-memory stand-in for the daemon's `kernel.*` routes, driven through
 * the `KernelTransport` surface so consumers are tested against the same
 * client they ship with. It keeps the semantics the client relies on:
 * `known_as_of` tokens, the three conflict reasons, replay by operation key,
 * supersession chains, admission classes derived from `source_kind` and
 * lowered by the asserted classes, the envelope limits, disposition events
 * with the kernel's fixed table and approval-gated relaxation, previews of
 * them, and per-surface visibility: a `labeled` row serves only on
 * `explicit_search`, a non-active disposition serves labeled at most or not
 * at all, `sensitive` rows hide from the automatic surfaces, and `secret` rows
 * hide everywhere. Rows carry the project root they were written under and
 * serve only to that project. Scripted surface and commit states override the
 * row-backed replies.
 */

import { Buffer } from "node:buffer";
import { HostCallError } from "../host-client";
import {
    DISPOSITION_EVENTS,
    type DispositionEvent,
    type DispositionResult,
    type EvidenceRef,
    type KernelMemorySnapshot,
    type KernelTransport,
    type KernelTransportCall,
    MAX_COMMIT_OPERATIONS,
    MAX_COMMIT_TOKENS,
    type MemoryState,
    parseReadResponse,
    type Surface,
    type SurfaceVisibilities,
    sha256Hex,
    type Visibility,
} from "../kernel-client";
import type { NamedPerson } from "../named-person";
import { isRecord } from "../record-type-guard";

export type FakeDisposition =
    | "active"
    | "stale"
    | "disputed"
    | "superseded"
    | "rejected"
    | "contradicted"
    | "quarantined";

export interface FakeObject {
    object_id: string;
    object_kind: string;
    domain_id: string;
    source_kind: string;
    source_id: string;
    source_revision: number;
    created_commit_seq: number;
    invalidated_commit_seq: number | null;
    superseded_by: string | null;
    sensitivity: "normal" | "sensitive" | "secret";
    labeled: boolean;
    /** The kernel's disposition ratchet; `active` unless a disposition event moved it. */
    disposition: FakeDisposition;
    /** The approval the object's standing rests on. A test sets it on a seeded row; a disposition event that names none inherits it and none changes it, as the kernel's `record_admission` keeps it. */
    approval_object_id: string | null;
    /**
     * The project root the row was written under. `null` marks a seeded row
     * that serves to every project, a shape no route commit can produce.
     */
    project_root: string | null;
    decision?: { decision_kind: string; payload: { summary: string; rationale: string } };
}

interface Receipt {
    commit_seq: number;
    request_digest: string;
    tokens: { object_id: string; known_as_of: number }[];
    merged: string[];
    dispositions: DispositionResult[];
}

/** The kernel's fixed event table: the command outcome and the disposition each event asks for. */
const EVENT_EFFECT: Record<DispositionEvent, { outcome: string; disposition: FakeDisposition }> = {
    mark_stale: { outcome: "deny", disposition: "stale" },
    mark_disputed: { outcome: "deny", disposition: "disputed" },
    explicit_reject: { outcome: "reject", disposition: "rejected" },
    contradict: { outcome: "deny", disposition: "contradicted" },
    quarantine: { outcome: "quarantine", disposition: "quarantined" },
};

/** Moving to a lower rank is a relaxation and needs a valid approval. */
const DISPOSITION_RANK: Record<FakeDisposition, number> = {
    active: 0,
    stale: 1,
    disputed: 1,
    superseded: 1,
    rejected: 2,
    contradicted: 3,
    quarantined: 3,
};

type VisibilityRow = "automatic" | "explicit_labeled" | "review_only" | "audit_only";

function visibilityRow(labeled: boolean, disposition: FakeDisposition): VisibilityRow {
    switch (disposition) {
        case "active":
            return labeled ? "explicit_labeled" : "automatic";
        case "stale":
        case "disputed":
        case "superseded":
            return "explicit_labeled";
        case "rejected":
            return "review_only";
        case "contradicted":
        case "quarantined":
            return "audit_only";
    }
}

function surfaceVisibility(
    row: VisibilityRow,
    surface: Surface,
    sensitivity: Sensitivity,
): Visibility {
    if (sensitivity === "secret") return "hidden";
    if (sensitivity === "sensitive" && surface !== "explicit_search") return "hidden";
    if (row === "automatic") return "visible";
    if (row === "explicit_labeled" && surface === "explicit_search") return "labeled";
    return "hidden";
}

function surfaceVisibilities(row: VisibilityRow, sensitivity: Sensitivity): SurfaceVisibilities {
    return {
        auto_inject: surfaceVisibility(row, "auto_inject", sensitivity),
        auto_search: surfaceVisibility(row, "auto_search", sensitivity),
        explicit_search: surfaceVisibility(row, "explicit_search", sensitivity),
    };
}

type Operation = Record<string, unknown> & { op: string };

type Sensitivity = FakeObject["sensitivity"];

/** Keyed on the union so a new `Surface` member fails to typecheck here. */
const SURFACE_SET: Record<Surface, true> = {
    auto_inject: true,
    auto_search: true,
    explicit_search: true,
};
const SURFACES: readonly Surface[] = Object.keys(SURFACE_SET) as Surface[];

const SENSITIVITY_RANK: Record<Sensitivity, number> = { normal: 0, sensitive: 1, secret: 2 };

function restrictive(left: Sensitivity, right: Sensitivity): Sensitivity {
    return SENSITIVITY_RANK[left] >= SENSITIVITY_RANK[right] ? left : right;
}

/**
 * `project:` plus the sha256 of the root path bytes, the scope id the daemon
 * materializes per project. The daemon canonicalizes the root first; the fake
 * hashes `projectRoot` without canonicalizing.
 */
export function fakeProjectScopeId(projectRoot: string): string {
    return `project:${sha256Hex(projectRoot)}`;
}

/** One daemon reply body as the fake transport hands it to the client. */
type WireReply = Record<string, unknown>;

function invalid(reason: string): WireReply {
    return { state: { kind: "invalid", reason } };
}

function conflict(reason: string): WireReply {
    return { state: { kind: "conflict", reason } };
}

/** Thrown rather than returned: the daemon answers this code as an error frame with no kernel `state`, which the client maps to `invalid:invalid_input`. */
function invalidParams(message: string): HostCallError {
    return new HostCallError("terminal", message, "invalid_params");
}

/** Lower ranks are more trusted; an asserted class may only use a rank equal to or above the derived class. Keyed on the daemon's serialized class names. */
const SOURCE_RANK: Record<string, number> = {
    explicit_user: 0,
    trusted_local_code: 1,
    trusted_tool_result: 2,
    untrusted_repo_text: 3,
    untrusted_web: 4,
    model_inference: 5,
};

const TAINT_RANK: Record<string, number> = {
    user_explicit: 0,
    current_code: 1,
    current_test: 1,
    current_config: 1,
    user_inferred: 2,
    repo_untrusted_text: 3,
    tool_untrusted_output: 3,
    assistant_inference: 4,
    memory_classifier_inference: 4,
    personal: 5,
    unclassifiable: 5,
};

/** Everything a plugin relays is model output about something, so the derived source class is always `model_inference`; the taint class records what it is about. */
const DERIVED_CLASSES: Record<string, { source: string; taint: string }> = {
    assistant: { source: "model_inference", taint: "assistant_inference" },
    model: { source: "model_inference", taint: "assistant_inference" },
    memory_classifier: { source: "model_inference", taint: "memory_classifier_inference" },
    user: { source: "model_inference", taint: "user_inferred" },
};

/** The taints `model_inference` admits; a pair outside the table is malformed input, not an over-declaration. */
const MODEL_INFERENCE_TAINTS: ReadonlySet<string> = new Set([
    "user_inferred",
    "assistant_inference",
    "memory_classifier_inference",
    "personal",
    "unclassifiable",
]);

/** Keys the daemon strips from a `kernel.*`-routed body before parsing it with `deny_unknown_fields`. */
const ENVELOPE_KEYS: ReadonlySet<string> = new Set([
    "method",
    "kind",
    "session_id",
    "project_root",
]);

/** The daemon's `retrieval.query` request fields. `remaining_ms` decodes as `Option<u64>`, so a fractional or negative value fails to decode. */
const QUERY_REQUEST_FIELDS: ReadonlySet<string> = new Set([
    "query",
    "remaining_ms",
    "destination",
    "harness",
]);

/** The daemon decodes the request before it consults the route's limit set, so a body that fails to decode answers `invalid_params` even while the route is disabled. */
function checkQueryRequest(body: Record<string, unknown>): void {
    for (const key of Object.keys(body)) {
        if (!ENVELOPE_KEYS.has(key) && !QUERY_REQUEST_FIELDS.has(key)) {
            throw invalidParams(`invalid retrieval.query: unknown field \`${key}\``);
        }
    }
    if (typeof body.query !== "string") {
        throw invalidParams("invalid retrieval.query: `query` must be a string");
    }
    const remaining = body.remaining_ms;
    if (
        remaining !== undefined &&
        remaining !== null &&
        !(typeof remaining === "number" && Number.isSafeInteger(remaining) && remaining >= 0)
    ) {
        throw invalidParams(`invalid retrieval.query: \`remaining_ms\` ${remaining} is not a u64`);
    }
    if (body.destination !== "local" && body.destination !== "remote") {
        throw invalidParams("invalid retrieval.query: `destination` must be local or remote");
    }
    if (body.harness !== undefined && body.harness !== null && typeof body.harness !== "string") {
        throw invalidParams("invalid retrieval.query: `harness` must be a string");
    }
}

const GIT_OBJECT_ID = /^(?:[0-9a-f]{40}|[0-9a-f]{64})$/;

/** The members that only a matching `kernel.read` page has (`docs/host-wire-protocol.md`, Section 7.13). */
const MATCHING_READ_FIELDS = ["matching", "max_rows", "top", "room"] as const;
/** What a plain page's body holds; the daemon refuses any other member, whatever it is set to. */
const READ_FIELDS: ReadonlySet<string> = new Set([
    ...["method", "session_id", "project_root"],
    ...["surface", "as_of", "object_ids", "before", "gated", "block_room", "decisions_of"],
    ...MATCHING_READ_FIELDS,
]);
const PERCENT_ESCAPE = /%[0-9A-Fa-f]{2}/;
/** `confined_path::MAX_COMPONENTS` in the daemon. */
const MAX_PATH_COMPONENTS = 16;
/** `dispute::MAX_REASON_BYTES` in the daemon. */
const MAX_REASON_BYTES = 4096;
const UNRESERVED_BYTE = /^[A-Za-z0-9\-._~]$/;

/** Path validation mirrors the daemon's `confined_path::check` and the route's 1024-byte path cap. */
function repositoryPathWellFormed(path: string): boolean {
    if (Buffer.byteLength(path, "utf8") > 1024 || path.includes("\0")) return false;
    const components = path.split("/");
    return (
        components.length <= MAX_PATH_COMPONENTS &&
        components.every(
            (component) =>
                component !== "" &&
                component !== "." &&
                component !== ".." &&
                ![".git", ".eidnara"].includes(component.toLowerCase()),
        )
    );
}

/** The UTF-8 bytes of `value` under the route's reason encoding: an unreserved byte stays one byte and every other byte becomes a three-byte escape. */
function encodedBytes(value: string): number {
    let length = 0;
    for (const byte of Buffer.from(value, "utf8")) {
        length += UNRESERVED_BYTE.test(String.fromCharCode(byte)) ? 1 : 3;
    }
    return length;
}

/** The byte length of the `v=1` reason the route renders for a dispute. */
function disputeReasonBytes(
    event: string,
    taint: string,
    id: string | undefined,
    ref: EvidenceRef | undefined,
): number {
    let length = `v=1;op=kernel.commit;event=${event};reporter_taint=${taint}`.length;
    if (id !== undefined) length += ";evidence_id=".length + encodedBytes(id);
    if (ref !== undefined) {
        length +=
            ";path=".length +
            encodedBytes(ref.path) +
            ";oid=".length +
            encodedBytes(ref.git_object_id);
    }
    return length;
}

function evidenceRefWellFormed(ref: {
    path?: unknown;
    git_object_id?: unknown;
}): ref is EvidenceRef {
    return (
        typeof ref.path === "string" &&
        repositoryPathWellFormed(ref.path) &&
        !PERCENT_ESCAPE.test(ref.path) &&
        typeof ref.git_object_id === "string" &&
        GIT_OBJECT_ID.test(ref.git_object_id)
    );
}

/**
 * The route's evidence form rule, checked before any transaction: a
 * `mark_disputed` or `contradict` cites a non-empty `evidence_id`, a
 * well-formed `evidence_ref`, or both, and every other event cites neither.
 * A value holding a percent escape is refused, as the route's one-reading
 * rule refuses it, and so is a dispute whose rendered reason, carrying the
 * reporter's `taint`, exceeds 4096 bytes. The daemon's secret scan and its
 * liveness and visibility checks are left to the daemon.
 */
function disputeEvidenceWellFormed(operation: Operation, taint: string): boolean {
    if (operation.op !== "disposition") return true;
    const raw = operation as {
        evidence_id?: unknown;
        evidence_ref?: { path?: unknown; git_object_id?: unknown } | null;
    };
    const id = raw.evidence_id ?? undefined;
    const ref = raw.evidence_ref ?? undefined;
    if (operation.event !== "mark_disputed" && operation.event !== "contradict") {
        return id === undefined && ref === undefined;
    }
    if (id === undefined && ref === undefined) return false;
    if (id !== undefined && (typeof id !== "string" || id.length === 0 || PERCENT_ESCAPE.test(id)))
        return false;
    if (ref !== undefined && !evidenceRefWellFormed(ref)) return false;
    return disputeReasonBytes(operation.event, taint, id, ref) <= MAX_REASON_BYTES;
}

/** An assertion above the derived class is refused rather than clamped so the caller learns its claim was not accepted. */
function resolveClasses(
    body: Record<string, unknown>,
): { sourceKind: string; taint: string } | { reply: WireReply } {
    const sourceKind = body.source_kind;
    if (typeof sourceKind !== "string") throw invalidParams("kernel.commit requires source_kind");
    const derived = DERIVED_CLASSES[sourceKind];
    if (!derived) return { reply: invalid("invalid_input") };
    let source = derived.source;
    if (body.asserted_source_class !== undefined) {
        const asserted = body.asserted_source_class;
        if (typeof asserted !== "string" || !(asserted in SOURCE_RANK)) {
            return { reply: invalid("invalid_input") };
        }
        if ((SOURCE_RANK[asserted] as number) < (SOURCE_RANK[derived.source] as number)) {
            return { reply: invalid("class_over_declared") };
        }
        source = asserted;
    }
    let taint = derived.taint;
    if (body.asserted_taint_class !== undefined) {
        const asserted = body.asserted_taint_class;
        if (typeof asserted !== "string" || !(asserted in TAINT_RANK)) {
            return { reply: invalid("invalid_input") };
        }
        if ((TAINT_RANK[asserted] as number) < (TAINT_RANK[derived.taint] as number)) {
            return { reply: invalid("class_over_declared") };
        }
        taint = asserted;
    }
    // Every derived source is `model_inference` and a lower-ranked assertion was refused above, so this is the only source row the table needs.
    if (source !== "model_inference" || !MODEL_INFERENCE_TAINTS.has(taint)) {
        return { reply: invalid("invalid_input") };
    }
    return { sourceKind, taint };
}

/** Whether `operations` are what `kernel.user.mark` takes. */
function isUsersMark(operations: readonly Record<string, unknown>[]): boolean {
    const marks: readonly unknown[] = ["mark_stale", "explicit_reject", "quarantine"];
    return (
        operations.length > 0 &&
        operations.every(
            (sent) =>
                sent.op === "disposition" &&
                marks.includes(sent.event) &&
                (sent.approval_object_id ?? null) === null,
        )
    );
}

export class FakeKernel {
    tip = 0;
    readonly objects = new Map<string, FakeObject>();
    /** Latest commit that changed each object; `kernel.commit` compares tokens against it. */
    readonly lastChange = new Map<string, number>();
    readonly receipts = new Map<string, Receipt>();
    /** The name of the route that the call came over. */
    person: string | undefined;
    /** Every `decision_id` the store has held, live or retired; the daemon's `decisions` primary key refuses a second insert under any of them. */
    readonly decisionIds = new Set<string>();
    /** Objects the kernel would honor as approval authority: a live `adr_accepted` decision admitted by an explicit user, for as long as its own disposition stays `active`. Any other live object cited as an approval is valid to name but grants nothing, so a relaxation citing it is denied. */
    readonly approvals = new Set<string>();
    /** Every disposition each object has held, oldest first, so a read at `as_of` serves the disposition of that snapshot rather than the tip's. */
    private readonly dispositionHistory = new Map<
        string,
        { seq: number; disposition: FakeDisposition }[]
    >();
    /** Forces every read on a surface to answer with this state instead of rows. */
    readonly surfaceStates = new Map<Surface, MemoryState>();
    /** Forces only gated reads on a surface to answer with this state; an ungated read serves rows. */
    readonly gatedSurfaceStates = new Map<Surface, MemoryState>();
    /** Forces the next commit to answer with this state. */
    nextCommitState: MemoryState | null = null;
    /** The `retrieval.query` answer; the default reports the route disabled, so a search falls back to the snapshot scan. */
    routeReply: (body: Record<string, unknown>) => WireReply = () => ({
        kind: "terminal",
        terminal: "disabled",
    });
    /** Every read reply carries this `truncated` flag, standing in for a daemon that dropped rows to fit its per-read bounds. */
    readTruncated = false;
    /** Whether the route was opened with memory off (`docs/host-wire-protocol.md`, Section 7.12): a `kernel.read` gets the empty page, a chain is `absent`, and a `kernel.commit` is refused, while `kernel.user.list`, which then tells no room of a block, and `kernel.user.mark` (Section 7.25) are served as ever. `retrieval.query` answers by `routeReply` as before. */
    memoryOff = false;
    /** What a read that asks for the room of a block names in `block_left_out`; `undefined` stands for a fit that failed. */
    blockLeftOut: string[] | undefined = [];
    /** Rows served per unfiltered read when set, standing in for the daemon's newest-rows cap; a read with an `object_ids` filter ignores it, as the daemon's cap never binds a filter-sized read. */
    readRowCap: number | null = null;
    /** What each later page of a read answers in place of its rows when set, so that the rows behind the first page stay unread. */
    laterPageState: MemoryState | null = null;
    /** Rows served per filtered read when set, standing in for the daemon's serialization byte budget: the `object_ids` filter bypasses the row cap but not the budget, and the budget keeps a newest-first prefix of the filtered rows. */
    filteredReadRowCap: number | null = null;
    /** Runs after the client's read and before the commit's token check, standing in for a concurrent writer. */
    beforeCommit: (() => void) | null = null;
    /** The `scope_id` that a read serves for an object in place of its project's. */
    readonly scopeIds = new Map<string, string | null>();

    private nextSeq(): number {
        this.tip += 1;
        return this.tip;
    }

    /**
     * Seeds a live decision object as if a prior commit had written it. Route
     * writes are `labeled`; `labeled: false` stands in for a verified object
     * only a direct store commit can produce. Without `projectRoot` the row
     * serves to every project. `decision_id` defaults to `object_id`.
     */
    seedDecision(input: {
        object_id: string;
        decision_id?: string;
        decision_kind: string;
        summary: string;
        rationale?: string;
        labeled?: boolean;
        disposition?: FakeDisposition;
        sensitivity?: FakeObject["sensitivity"];
        source_revision?: number;
        domain_id?: string;
        source_kind?: string;
        source_id?: string;
        projectRoot?: string;
    }): FakeObject {
        const seq = this.nextSeq();
        const object: FakeObject = {
            object_id: input.object_id,
            object_kind: "decision",
            domain_id: input.domain_id ?? "memory",
            source_kind: input.source_kind ?? "assistant",
            source_id: input.source_id ?? "eidnara_memory",
            source_revision: input.source_revision ?? 1,
            created_commit_seq: seq,
            invalidated_commit_seq: null,
            superseded_by: null,
            sensitivity: input.sensitivity ?? "normal",
            labeled: input.labeled ?? true,
            disposition: input.disposition ?? "active",
            approval_object_id: null,
            project_root: input.projectRoot ?? null,
            decision: {
                decision_kind: input.decision_kind,
                payload: { summary: input.summary, rationale: input.rationale ?? "" },
            },
        };
        this.objects.set(object.object_id, object);
        this.lastChange.set(object.object_id, seq);
        this.decisionIds.add(input.decision_id ?? input.object_id);
        this.recordDisposition(object.object_id, seq, object.disposition);
        return object;
    }

    /** Seeds a live `adr_accepted` decision the fake honors as approval authority, as the route test's `seed_approval` does. */
    seedApproval(objectId: string, projectRoot?: string): FakeObject {
        const object = this.seedDecision({
            object_id: objectId,
            decision_kind: "adr_accepted",
            summary: "Approved by the user.",
            source_kind: "user",
            ...(projectRoot === undefined ? {} : { projectRoot }),
        });
        this.approvals.add(objectId);
        return object;
    }

    /** A change outside the client's view: the object's `known_as_of` advances without a payload change. */
    touch(objectId: string): void {
        const seq = this.nextSeq();
        this.lastChange.set(objectId, seq);
    }

    /**
     * The snapshot a client would hold after reading `surface` at the tip,
     * parsed through the same wire decoder, for consumers that take the
     * snapshot as a value instead of dialing. Without `projectRoot` no
     * project filter applies.
     */
    snapshot(surface: Surface = "explicit_search", projectRoot?: string): KernelMemorySnapshot {
        const parsed = parseReadResponse(
            this.readReply("kernel.read", { surface, gated: false }, projectRoot ?? null),
        );
        return parsed.payload
            ? {
                  state: parsed.state,
                  rows: parsed.payload.rows,
                  knownAsOf: parsed.payload.known_as_of,
                  truncated: parsed.payload.truncated,
              }
            : { state: parsed.state, rows: [], knownAsOf: null };
    }

    liveRows(): FakeObject[] {
        return [...this.objects.values()]
            .filter((object) => object.invalidated_commit_seq === null)
            .sort((left, right) => (left.object_id < right.object_id ? -1 : 1));
    }

    private static visibilityOn(object: FakeObject, surface: Surface): Visibility {
        return surfaceVisibility(
            visibilityRow(object.labeled, object.disposition),
            surface,
            object.sensitivity,
        );
    }

    private static servesOn(object: FakeObject, surface: Surface): boolean {
        return FakeKernel.visibilityOn(object, surface) !== "hidden";
    }

    private recordDisposition(objectId: string, seq: number, disposition: FakeDisposition): void {
        const history = this.dispositionHistory.get(objectId) ?? [];
        history.push({ seq, disposition });
        this.dispositionHistory.set(objectId, history);
    }

    /** Returns the object with its disposition at `asOf`, not its latest disposition. */
    private snapshotAt(object: FakeObject, asOf: number): FakeObject {
        const history = this.dispositionHistory.get(object.object_id) ?? [];
        let disposition = history[0]?.disposition ?? object.disposition;
        for (const entry of history) {
            if (entry.seq > asOf) break;
            disposition = entry.disposition;
        }
        return { ...object, disposition };
    }

    /** The daemon's serving order: newest commit first, then object ids in UTF-8 byte order. */
    private static servingOrder(
        left: Pick<FakeObject, "created_commit_seq" | "object_id">,
        right: Pick<FakeObject, "created_commit_seq" | "object_id">,
    ): number {
        if (left.created_commit_seq !== right.created_commit_seq) {
            return right.created_commit_seq - left.created_commit_seq;
        }
        return Buffer.compare(
            Buffer.from(left.object_id, "utf8"),
            Buffer.from(right.object_id, "utf8"),
        );
    }

    /** Whether a row is in the calling project's scope; a seeded row without a root, or a call without one, passes. */
    private static inProject(object: FakeObject, projectRoot: string | null): boolean {
        return (
            projectRoot === null ||
            object.project_root === null ||
            object.project_root === projectRoot
        );
    }

    private readReply(
        method: "kernel.read" | "kernel.user.list",
        body: Record<string, unknown>,
        projectRoot: string | null,
    ): WireReply {
        for (const key of Object.keys(body)) {
            if (!READ_FIELDS.has(key)) {
                throw invalidParams(`invalid ${method}: unknown field \`${key}\``);
            }
        }
        // The fake serves no matching page (`docs/host-wire-protocol.md`, Section 7.13) and refuses each of its members, which no TypeScript caller sends; a null member reads as absent, as the daemon reads it.
        for (const key of MATCHING_READ_FIELDS) {
            if (body[key] !== undefined && body[key] !== null) {
                throw invalidParams(`invalid ${method}: \`${key}\` is not served`);
            }
        }
        const surface = body.surface;
        if (!(SURFACES as readonly unknown[]).includes(surface)) return invalid("invalid_input");
        if (this.memoryOff && method === "kernel.read") {
            if (typeof body.as_of === "number" && body.as_of < 0) return invalid("invalid_input");
            return {
                state: { kind: "available" },
                known_as_of: 0,
                tip: 0,
                gated: body.gated === true,
                truncated: false,
                rows: [],
            };
        }
        const forced =
            this.surfaceStates.get(surface as Surface) ??
            (body.gated === true ? this.gatedSurfaceStates.get(surface as Surface) : undefined);
        if (forced && forced.kind !== "available") return { state: forced };
        const asOf = typeof body.as_of === "number" ? body.as_of : this.tip;
        if (asOf > this.tip) return { state: { kind: "unavailable", reason: "snapshot_diverged" } };
        const objectIds = Array.isArray(body.object_ids)
            ? new Set(body.object_ids.filter((id): id is string => typeof id === "string"))
            : null;
        let visible = [...this.objects.values()]
            .filter(
                (object) =>
                    object.created_commit_seq <= asOf &&
                    (object.invalidated_commit_seq === null ||
                        asOf < object.invalidated_commit_seq) &&
                    FakeKernel.inProject(object, projectRoot),
            )
            .map((object) => this.snapshotAt(object, asOf))
            .filter((object) => FakeKernel.servesOn(object, surface as Surface));
        if (objectIds !== null) {
            visible = visible.filter((object) => objectIds.has(object.object_id));
        }
        const domain = body.decisions_of ?? null;
        if (domain !== null) {
            if (objectIds !== null) {
                throw invalidParams(`${method} decisions_of stands beside no object_ids`);
            }
            visible = visible.filter(
                (object) => object.object_kind === "decision" && object.domain_id === domain,
            );
        }
        if (body.before && this.laterPageState) return { state: this.laterPageState };
        const before = body.before as { created_commit_seq: number; object_id: string } | undefined;
        if (before !== undefined) {
            visible = visible.filter((object) => FakeKernel.servingOrder(object, before) > 0);
        }
        // The daemon serves rows newest first, then by object id, and keeps that order's prefix when a cap binds. The row cap never binds a filtered read (a filter names at most `MAX_READ_OBJECT_IDS` rows, far under the cap), so it applies to unfiltered reads alone; the filtered cap stands in for the byte budget, which binds either way.
        visible.sort(FakeKernel.servingOrder);
        let truncated = this.readTruncated;
        const cap = objectIds === null ? this.readRowCap : this.filteredReadRowCap;
        if (cap !== null && visible.length > cap) {
            visible = visible.slice(0, cap);
            truncated = true;
        }
        const rows = visible.map((object) => {
            const {
                labeled,
                disposition: _disposition,
                approval_object_id: _approval,
                project_root,
                decision,
                ...row
            } = object;
            const visibility = FakeKernel.visibilityOn(object, surface as Surface);
            return {
                object: row,
                visibility,
                labeled: visibility === "labeled",
                scope_id: this.scopeIds.has(object.object_id)
                    ? this.scopeIds.get(object.object_id)
                    : fakeProjectScopeId(project_root ?? projectRoot ?? ""),
                token: { object_id: object.object_id, known_as_of: asOf },
                decision: decision ?? null,
            };
        });
        return {
            state: { kind: "available" },
            known_as_of: asOf,
            tip: this.tip,
            gated: body.gated === true,
            truncated,
            rows,
            ...(body.block_room === true && !this.memoryOff && this.blockLeftOut !== undefined
                ? { block_left_out: this.blockLeftOut }
                : {}),
        };
    }

    /**
     * The daemon's token check: an object the store never held or another
     * project's object is `not_found`, so foreign ids are not enumerable; a
     * token from a snapshot past the tip is refused before the object is
     * consulted; an invalidated object names the disposition that invalidated
     * it; a live object that changed after the token's `known_as_of` is
     * `known_as_of_advanced`.
     */
    private conflictFor(
        tokens: { object_id: string; known_as_of: number }[],
        projectRoot: string | null,
    ): WireReply | null {
        for (const token of tokens) {
            const object = this.objects.get(token.object_id);
            if (!object || !FakeKernel.inProject(object, projectRoot)) return invalid("not_found");
            if (token.known_as_of > this.tip) {
                return { state: { kind: "unavailable", reason: "snapshot_diverged" } };
            }
            if (object.invalidated_commit_seq !== null) {
                return conflict(object.superseded_by ? "superseded" : "retracted");
            }
            if ((this.lastChange.get(token.object_id) ?? 0) > token.known_as_of) {
                return conflict("known_as_of_advanced");
            }
        }
        return null;
    }

    /**
     * The checks a commit and a preview share, in the daemon's order: the
     * scripted state, the envelope limits, class resolution, then the receipt
     * lookup, so an over-declared class cannot replay a receipt.
     */
    private commitPreflight(
        body: Record<string, unknown>,
        projectRoot: string | null,
    ):
        | { reply: WireReply }
        | {
              operations: Operation[];
              tokens: { object_id: string; known_as_of: number }[];
              sourceKind: string;
              /** The resolved taint class, which decides whether a disposition may touch the user's authority. */
              taint: string;
              intent: { operation_key: string; request_digest: string };
              receiptKey: string;
              replayed: Receipt | null;
          } {
        if (this.nextCommitState) {
            const state = this.nextCommitState;
            this.nextCommitState = null;
            return { reply: { state } };
        }
        const operations = (body.operations as Operation[] | undefined) ?? [];
        if (operations.length > MAX_COMMIT_OPERATIONS) {
            throw invalidParams(
                `kernel.commit carries at most ${MAX_COMMIT_OPERATIONS} operations`,
            );
        }
        const tokens = (body.tokens as { object_id: string; known_as_of: number }[]) ?? [];
        if (tokens.length > MAX_COMMIT_TOKENS) {
            throw invalidParams(`kernel.commit carries at most ${MAX_COMMIT_TOKENS} tokens`);
        }
        const classes = resolveClasses(body);
        if ("reply" in classes) return classes;
        if (operations.some((operation) => !disputeEvidenceWellFormed(operation, classes.taint))) {
            return { reply: invalid("invalid_input") };
        }
        const intent = body.intent as { operation_key: string; request_digest: string };
        // The daemon keeps the operation keys of two projects apart, and those of two names.
        const receiptKey = JSON.stringify([projectRoot, intent.operation_key, this.person]);
        const replayed = this.receipts.get(receiptKey) ?? null;
        if (replayed && replayed.request_digest !== intent.request_digest) {
            return { reply: invalid("operation_key_reused") };
        }
        return {
            operations,
            tokens,
            sourceKind: classes.sourceKind,
            taint: classes.taint,
            intent,
            receiptKey,
            replayed,
        };
    }

    private commitReply(body: Record<string, unknown>, projectRoot: string | null): WireReply {
        const preflight = this.commitPreflight(body, projectRoot);
        if ("reply" in preflight) return preflight.reply;
        const { operations, tokens, sourceKind, taint, intent, receiptKey, replayed } = preflight;
        if (replayed) {
            return {
                state: { kind: "available" },
                receipt: { commit_seq: replayed.commit_seq, replayed: true },
                known_as_of: replayed.commit_seq,
                tokens: replayed.tokens,
                merged: replayed.merged,
                ...(replayed.dispositions.length === 0
                    ? {}
                    : { dispositions: replayed.dispositions }),
            };
        }
        this.beforeCommit?.();
        const tokenConflict = this.conflictFor(tokens, projectRoot);
        if (tokenConflict) return tokenConflict;
        // One envelope is atomic: rows change on a staged overlay in envelope order, and a refusal at any operation leaves the store and the tip untouched.
        const seq = this.tip + 1;
        const staged = new Map<string, FakeObject>();
        const stagedDecisionIds = new Set<string>();
        const touched = new Set<string>();
        /** Objects whose row changed structurally; the token advances for these alone. */
        const changed = new Set<string>();
        const merged = new Set<string>();
        const dispositions: DispositionResult[] = [];
        const view = (objectId: string): FakeObject | undefined =>
            staged.get(objectId) ?? this.objects.get(objectId);
        const stage = (objectId: string): FakeObject => {
            let row = staged.get(objectId);
            if (!row) {
                row = { ...(this.objects.get(objectId) as FakeObject) };
                staged.set(objectId, row);
            }
            return row;
        };
        // A commit target is looked up among this project's live objects only, so a missing, foreign, or invalidated target is `not_found` alike.
        const liveTarget = (objectId: string): FakeObject | null => {
            const target = view(objectId);
            if (
                !target ||
                !FakeKernel.inProject(target, projectRoot) ||
                target.invalidated_commit_seq !== null
            ) {
                return null;
            }
            return target;
        };
        // The daemon's `decisions` primary key refuses a `decision_id` any row has ever carried, live or retired, in this envelope or an earlier commit.
        const decisionIdHeld = (spec: Record<string, unknown>): boolean =>
            typeof spec.decision_id === "string" &&
            (this.decisionIds.has(spec.decision_id) || stagedDecisionIds.has(spec.decision_id));
        const insert = (spec: Record<string, unknown>, sensitivity: Sensitivity): void => {
            const objectId = spec.object_id as string;
            if (typeof spec.decision_id === "string") stagedDecisionIds.add(spec.decision_id);
            staged.set(objectId, {
                object_id: objectId,
                object_kind: "decision",
                domain_id: spec.domain_id as string,
                source_kind: sourceKind,
                source_id: spec.source_id as string,
                source_revision: spec.source_revision as number,
                created_commit_seq: seq,
                invalidated_commit_seq: null,
                superseded_by: null,
                sensitivity,
                labeled: true,
                disposition: "active",
                approval_object_id: null,
                project_root: projectRoot,
                decision: {
                    decision_kind: spec.decision_kind as string,
                    payload: spec.payload as { summary: string; rationale: string },
                },
            });
            touched.add(objectId);
            changed.add(objectId);
        };
        const invalidate = (target: FakeObject, supersededBy: string | null): void => {
            const row = stage(target.object_id);
            row.invalidated_commit_seq = seq;
            row.superseded_by = supersededBy;
            touched.add(row.object_id);
            changed.add(row.object_id);
        };
        for (const operation of operations) {
            if (operation.op === "insert_decision") {
                const spec = operation.spec as Record<string, unknown>;
                // The registry's primary key refuses any held id, live or retired, this project's or another's.
                if (view(spec.object_id as string)) return invalid("already_exists");
                if (decisionIdHeld(spec)) return invalid("already_exists");
                insert(spec, (spec.sensitivity as Sensitivity | undefined) ?? "normal");
            } else if (operation.op === "supersede_decision") {
                const replaced = liveTarget(operation.replaced_object_id as string);
                if (!replaced) return invalid("not_found");
                const spec = operation.spec as Record<string, unknown>;
                const replacementId = spec.object_id as string;
                // A replacement id another project holds is `not_found` whether live or retired, so its state is not revealed. A live in-project replacement is a fold survivor: the spec is discarded, the survivor keeps its stored label and revision, and the predecessor is re-pointed at it. A retired in-project one is a duplicate insert.
                const replacement = view(replacementId);
                if (replacement && !FakeKernel.inProject(replacement, projectRoot)) {
                    return invalid("not_found");
                }
                const survivor =
                    replacement && replacement.invalidated_commit_seq === null ? replacement : null;
                if (
                    survivor &&
                    restrictive(survivor.sensitivity, replaced.sensitivity) !== survivor.sensitivity
                ) {
                    return invalid("admission_policy");
                }
                const successor = survivor ?? {
                    domain_id: spec.domain_id as string,
                    source_kind: sourceKind,
                    source_id: spec.source_id as string,
                    source_revision: spec.source_revision as number,
                };
                if (successor.source_revision <= replaced.source_revision) {
                    return invalid("revision_not_advanced");
                }
                if (
                    successor.domain_id !== replaced.domain_id ||
                    successor.source_kind !== replaced.source_kind ||
                    successor.source_id !== replaced.source_id
                ) {
                    return invalid("invalid_input");
                }
                if (replacement && !survivor) return invalid("already_exists");
                if (!survivor && decisionIdHeld(spec)) {
                    return invalid("already_exists");
                }
                if (survivor) {
                    merged.add(survivor.object_id);
                    touched.add(survivor.object_id);
                    changed.add(survivor.object_id);
                } else {
                    // A non-fold successor may raise its predecessor's label but not lower it.
                    insert(
                        spec,
                        restrictive(
                            (spec.sensitivity as Sensitivity | undefined) ?? "normal",
                            replaced.sensitivity,
                        ),
                    );
                }
                invalidate(replaced, replacementId);
            } else if (operation.op === "retire_decision") {
                const retired = liveTarget(operation.object_id as string);
                if (!retired) return invalid("not_found");
                invalidate(retired, null);
            } else if (operation.op === "disposition") {
                const judged = this.judgeDisposition(operation, projectRoot, view, taint);
                if ("reply" in judged) return judged.reply;
                const row = stage(judged.result.object_id);
                row.disposition = judged.result.disposition as FakeDisposition;
                // An admission event is part of the receipt but does not advance the object's token.
                touched.add(row.object_id);
                dispositions.push(judged.result);
            } else {
                return invalid("invalid_input");
            }
        }
        this.tip = seq;
        for (const [objectId, row] of staged) {
            const existing = this.objects.get(objectId);
            if (!existing || existing.disposition !== row.disposition) {
                this.recordDisposition(objectId, seq, row.disposition);
            }
            if (existing) {
                Object.assign(existing, row);
            } else {
                this.objects.set(objectId, row);
            }
        }
        for (const objectId of changed) this.lastChange.set(objectId, seq);
        for (const decisionId of stagedDecisionIds) this.decisionIds.add(decisionId);
        const receipt: Receipt = {
            commit_seq: seq,
            request_digest: intent.request_digest,
            tokens: [...touched].sort().map((object_id) => ({ object_id, known_as_of: seq })),
            merged: [...merged].sort(),
            dispositions,
        };
        this.receipts.set(receiptKey, receipt);
        return {
            state: { kind: "available" },
            receipt: { commit_seq: seq, replayed: false },
            known_as_of: seq,
            tokens: receipt.tokens,
            merged: receipt.merged,
            ...(dispositions.length === 0 ? {} : { dispositions }),
        };
    }

    /**
     * The daemon's `disposition_request` and the kernel's ratchet: the target
     * must be a live in-project decision, a cited approval a live in-project
     * object, and a move toward a less restrictive disposition without one is
     * recorded as denied with the disposition unchanged. An operation that
     * names no approval inherits the target's stored one, and no disposition
     * changes the stored one, as the kernel keeps it for an event that raises
     * no support. A reporter whose resolved taint is
     * not `user_inferred` is refused, whatever it cites, on a seeded approval
     * and on a decision that rests on an approval.
     */
    private judgeDisposition(
        operation: Operation,
        projectRoot: string | null,
        view: (objectId: string) => FakeObject | undefined,
        taint: string,
    ): { result: DispositionResult } | { reply: WireReply } {
        const objectId = operation.object_id;
        const event = operation.event;
        if (
            typeof objectId !== "string" ||
            !(DISPOSITION_EVENTS as readonly unknown[]).includes(event)
        ) {
            throw invalidParams("kernel.commit disposition is malformed");
        }
        const target = view(objectId);
        if (
            !target ||
            !FakeKernel.inProject(target, projectRoot) ||
            target.invalidated_commit_seq !== null ||
            target.object_kind !== "decision"
        ) {
            return { reply: invalid("not_found") };
        }
        // The daemon's `refuse_rewriting_user_authority`, behind the liveness check and ahead of the approval chain.
        if (
            taint !== "user_inferred" &&
            (this.approvals.has(objectId) || target.approval_object_id !== null)
        ) {
            return { reply: invalid("admission_policy") };
        }
        const cited = operation.approval_object_id ?? undefined;
        if (cited !== undefined && typeof cited !== "string") {
            throw invalidParams("kernel.commit disposition approval is malformed");
        }
        const approval = cited ?? target.approval_object_id;
        let approved = false;
        if (approval !== null) {
            const object = view(approval);
            if (
                !object ||
                !FakeKernel.inProject(object, projectRoot) ||
                object.invalidated_commit_seq !== null
            ) {
                return { reply: invalid("not_found") };
            }
            // The kernel reads approval authority at use: a seeded approval whose own disposition has since left `active` grants nothing.
            approved = this.approvals.has(approval) && object.disposition === "active";
        }
        const effect = EVENT_EFFECT[event as DispositionEvent];
        const relaxes = DISPOSITION_RANK[effect.disposition] < DISPOSITION_RANK[target.disposition];
        const denied = relaxes && !approved;
        return {
            result: {
                object_id: objectId,
                event: event as DispositionEvent,
                outcome: effect.outcome,
                previous_disposition: target.disposition,
                disposition: denied ? target.disposition : effect.disposition,
                denied,
            },
        };
    }

    /** `kernel.commit` with `preview: true`: a recorded identity answers its receipt; otherwise operations are judged in order on an overlay of the tip, nothing is written, and no receipt is created. */
    private previewReply(body: Record<string, unknown>, projectRoot: string | null): WireReply {
        const tokens = (body.tokens as unknown[] | undefined) ?? [];
        if (tokens.length > 0)
            throw invalidParams("kernel.commit preview checks no tokens; send none");
        const operations = (body.operations as Operation[] | undefined) ?? [];
        if (operations.some((operation) => operation.op !== "disposition")) {
            throw invalidParams("kernel.commit preview supports disposition operations only");
        }
        const preflight = this.commitPreflight(body, projectRoot);
        if ("reply" in preflight) return preflight.reply;
        if (preflight.replayed) {
            return {
                state: { kind: "available" },
                known_as_of: this.tip,
                receipt: { commit_seq: preflight.replayed.commit_seq, replayed: true },
                previews: [],
            };
        }
        const previews = [];
        const staged = new Map<string, FakeObject>();
        const view = (id: string): FakeObject | undefined => staged.get(id) ?? this.objects.get(id);
        for (const operation of operations) {
            const judged = this.judgeDisposition(operation, projectRoot, view, preflight.taint);
            if ("reply" in judged) return judged.reply;
            const target = view(judged.result.object_id) as FakeObject;
            const current = surfaceVisibilities(
                visibilityRow(target.labeled, target.disposition),
                target.sensitivity,
            );
            const projected = surfaceVisibilities(
                visibilityRow(target.labeled, judged.result.disposition as FakeDisposition),
                target.sensitivity,
            );
            const visibility_changes = SURFACES.some(
                (surface) =>
                    current[surface] !== "hidden" && current[surface] !== projected[surface],
            );
            staged.set(target.object_id, {
                ...target,
                disposition: judged.result.disposition as FakeDisposition,
            });
            previews.push({ ...judged.result, current, projected, visibility_changes });
        }
        return { state: { kind: "available" }, known_as_of: this.tip, previews };
    }

    /** Seeds the version that corrects `replaced`, as `seedDecision` seeds a row, and retires the one that it corrects. */
    seedCorrection(replaced: string, input: Parameters<FakeKernel["seedDecision"]>[0]): FakeObject {
        const before = this.objects.get(replaced) as FakeObject;
        const { domain_id, source_kind, source_id, sensitivity, project_root } = before;
        const object = this.seedDecision({
            domain_id,
            source_kind,
            source_id,
            sensitivity,
            source_revision: before.source_revision + 1,
            ...(project_root === null ? {} : { projectRoot: project_root }),
            ...input,
        });
        before.invalidated_commit_seq = object.created_commit_seq;
        before.superseded_by = object.object_id;
        this.lastChange.set(replaced, object.created_commit_seq);
        return object;
    }

    /** `kernel.chain` for the project alone: the head that each id's corrections lead to, `absent` for an id that the project does not hold or whose chain leaves it. */
    private chainReply(ids: string[], projectRoot: string | null): WireReply {
        if (ids.length === 0 || ids.length > 64)
            throw invalidParams("kernel.chain takes 1 to 64 ids");
        const held = (id: string): FakeObject | undefined => {
            const object = this.memoryOff ? undefined : this.objects.get(id);
            return object && FakeKernel.inProject(object, projectRoot) ? object : undefined;
        };
        const chains = ids.map((id) => {
            let head = held(id);
            while (head?.superseded_by) head = held(head.superseded_by);
            if (!head) return { state: "absent" };
            const head_live = head.invalidated_commit_seq === null;
            const labeled = FakeKernel.visibilityOn(head, "explicit_search") === "labeled";
            const { disposition } = head;
            const caution =
                disposition === "stale"
                    ? "outdated"
                    : disposition === "disputed"
                      ? "disputed"
                      : "inferred";
            return {
                state: "resolved",
                head_id: head.object_id,
                head_live,
                ...(head_live && labeled ? { caution } : {}),
            };
        });
        return { state: { kind: "available" }, chains };
    }

    reply(call: KernelTransportCall): WireReply {
        const body = call.body as Record<string, unknown>;
        // The route is bound to the transport call's root; a body root that names another project is refused before any work. The daemon accepts the bytes of the root the route was opened with or of its resolved form, both held since the open; the fake compares with the transport call's root alone.
        if (typeof body.project_root === "string" && body.project_root !== call.projectRoot) {
            return invalid("project_mismatch");
        }
        const projectRoot = call.projectRoot;
        switch (call.method) {
            case "kernel.read":
            case "kernel.user.list":
                return this.readReply(call.method, body, projectRoot);
            case "kernel.chain":
                return this.chainReply(body.ids as string[], projectRoot);
            case "retrieval.query":
                checkQueryRequest(body);
                return this.routeReply(body);
            case "kernel.commit":
            case "kernel.user.mark":
                if (call.method === "kernel.commit") {
                    if (this.memoryOff) return invalid("admission_policy");
                } else {
                    // The daemon parses this body first, and so an operation that is none is no refusal of the policy.
                    const sent = body.operations;
                    if (!Array.isArray(sent) || !sent.every(isRecord)) {
                        throw invalidParams(`invalid ${call.method}: operations`);
                    }
                    if (!isUsersMark(sent)) return invalid("admission_policy");
                }
                return body.preview === true
                    ? this.previewReply(body, projectRoot)
                    : this.commitReply(body, projectRoot);
            default:
                return invalid("invalid_input");
        }
    }
}

/** A `KernelTransport` over a `FakeKernel` that records every call. */
export class FakeKernelTransport implements KernelTransport {
    readonly calls: KernelTransportCall[] = [];
    fileExists = true;
    rebinds = 0;
    /** Thrown by every call while set, standing in for a transport-level failure. */
    failWith: Error | null = null;
    /** The person whose name each route was opened with. */
    person: NamedPerson | undefined;

    constructor(readonly kernel: FakeKernel = new FakeKernel()) {}

    connectionFileExists(): boolean {
        return this.fileExists;
    }

    async call(args: KernelTransportCall): Promise<unknown> {
        this.calls.push(args);
        if (this.failWith) throw this.failWith;
        this.kernel.person = this.person?.name;
        return this.kernel.reply(args);
    }

    personOf(): NamedPerson | undefined {
        return this.person;
    }

    async ensureRoute(): Promise<void> {
        this.rebinds += 1;
    }

    methods(): string[] {
        return this.calls.map((call) => call.method);
    }
}
