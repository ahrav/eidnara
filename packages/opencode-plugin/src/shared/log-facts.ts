import { MAX_PLAUSIBLE_LIMIT, MIN_PLAUSIBLE_LIMIT } from "./context-limit-provenance";
import { readField } from "./guarded-read";
import { CALL_ERROR_KINDS } from "./host-client/errors";
import { FAILING_REASONS, NON_FAILING_REASONS } from "./host-lifecycle/daemon-reasons";
import { isRecord } from "./record-type-guard";

/**
 * The lines of the log that a public report can repeat. Such a line is the word `fact`, a kind of this table and the
 * kind's fields as JSON, and each field is a number in a range, a switch or a member of a list that stands here. The
 * writer and the reader go through the same check: the log is a file that anything can write into, so a line proves
 * nothing by its looks, nor does a number by its size. Every other line of the log is free text, which a report counts
 * and does not repeat.
 */
type Field = Numbers | "switch" | readonly string[];

/** The whole numbers that a field can hold. `rounded` where the writer measures it finer. */
interface Numbers {
    readonly from: number;
    readonly to: number;
    readonly rounded?: true;
}

const isNumbers = (field: Field): field is Numbers =>
    typeof field === "object" && !Array.isArray(field);

/** `value` where `numbers` has it, rounded first where they are. */
function numberIn({ from, to, rounded }: Numbers, value: unknown): number | undefined {
    if (typeof value !== "number") return undefined;
    const whole = rounded ? Math.round(value) : value;
    return Number.isInteger(whole) && whole >= from && whole <= to ? whole : undefined;
}

const COUNT: Numbers = { from: 0, to: 10_000_000 };
/** The milliseconds of a day: a pass ends long before. */
const MILLISECONDS: Numbers = { from: 0, to: 86_400_000, rounded: true };
const HTTP_STATUS: Numbers = { from: 100, to: 599 };
/** The extended codes have the code in their low byte and a further one above it. */
const SQLITE_CODE: Numbers = { from: 0, to: 0xffff };

/** Why the plugin declines a pass and leaves the request as the harness made it, or as it was sent last. */
export const PASS_DECLINE_REASONS = [
    "cleared",
    "stopped",
    "summary_late",
    "answer_late",
    "superseded",
    "capture_bytes",
    "invocation_budget",
    "unsupported_source",
    "context_changed",
    "host_container",
    "source_changed",
    "publication_failed",
    "deleted",
    "internal_child",
    "subagent_summary",
    "parent_learned",
    "daemon_session_busy",
    "daemon_status_unrecognized",
    "boundary_unknown",
    "discovery_declined",
    "history_unreadable",
] as const;

/** The names of the errors that this repository defines, and of those that the runtimes throw. */
const ERROR_CLASSES = [
    ...["Error", "AbortError", "AggregateError", "RangeError", "ReferenceError", "SyntaxError"],
    ...["TypeError", "URIError", "DOMException", "SQLiteError", "SystemError", "TimeoutError"],
    ...["HostCallError", "HostClientError", "SocketClosedError", "SocketTimeoutError"],
    ...["ConnectionFileError", "ConnectionTurnoverError", "ConnectionIdentityChangedError"],
    ...["StaleRouteHandleError", "ProducerError", "DecodeError", "InboundFrameError"],
    ...["BootstrapError", "NativeLaunchError", "ContractViolation", "ReadinessProbeControlError"],
    ...["WaiterDetachedError", "StorageProbeDaemonMismatchError", "StoreLifecycleError"],
    ...["LaneFullError", "ModuleLaneFullError"],
    ...["NativeCaptureError", "CaptureBudgetExceeded", "SourceRejected", "PassDeclined"],
    ...["AwsSourceError", "ProjectIdentityError", "UnknownConfigKeyError", "MemoryInputError"],
    "UnusablePrincipalError",
    ...["QueryBoundsError", "RustToolSessionDeletedError", "SqliteRuntimeUnavailableError"],
    ...["OutputValidationError", "ReviewClassifierError"],
];

/** The codes that such an error can carry: of the runtime, of SQLite, of the client for the daemon, and of the daemon. */
const ERROR_CODES = [
    ...["ENOENT", "EACCES", "EPERM", "EEXIST", "EISDIR", "ENOTDIR", "ELOOP", "EMFILE", "ENOSPC"],
    ...["EROFS", "EPIPE", "ECONNREFUSED", "ECONNRESET", "ECONNABORTED", "ETIMEDOUT", "EAGAIN"],
    ...["EINVAL", "EBUSY", "ENXIO", "ESRCH", "ENOTFOUND", "ERR_SQLITE_ERROR", "ABORT_ERR"],
    ...["SQLITE_BUSY", "SQLITE_LOCKED", "SQLITE_READONLY", "SQLITE_IOERR", "SQLITE_CORRUPT"],
    ...["SQLITE_FULL", "SQLITE_CANTOPEN", "SQLITE_NOTADB", "SQLITE_ERROR", "SQLITE_CONSTRAINT"],
    ...["deadline_expired", "request_deadline", "setup_deadline", "cleanup_deadline", "aborted"],
    ...["client_closed", "connection_dropped", "connection_retired", "connection_not_ready"],
    ...["connection_changed", "connection_generation_changed", "connection_goodbye"],
    // What a pass meets while no daemon is there: the native addon's word for a dial that nothing took up, and the
    // code of the pause that the transport makes behind it.
    ...["GenericFailure", "EIDNARA_HOST_CONNECTION_BACKOFF"],
    ...["connection_unavailable", "daemon_generation_changed", "generation_retired"],
    ...["protocol_violation", "malformed_control_response", "malformed_error_body"],
    ...["invalid_response_body", "write_failed", "setup_failed", "ring_full", "memory_cap"],
    ...["control_exhausted", "correlations_exhausted", "pending_capacity", "queue_full"],
    ...["frame_body_too_large", "control_body_too_large", "retained_response_limit"],
    ...["producer_aborted", "producer_overflow", "producer_underfill", "session_closed"],
    ...["route_closed", "route_gone", "route_refused", "route_unbound", "stale_route_handle"],
    ...["unknown_channel", "unknown_module", "target_unavailable", "module_timeout"],
    ...["module_reloading", "missing_identity", "ambiguous_route_open", "session_mismatch"],
    ...["session_unresolved", "session_resolve_failed", "session_resolve_timeout"],
    ...["bad_request", "invalid_params", "internal_error", "cancelled", "request_cancelled"],
    ...["unrecognized_request_shape", "unknown_serializer_profile", "protocol_retired"],
    ...["store_unavailable", "store_load_failed", "store_write_failed", "store_commit_failed"],
    ...["store_conflict", "store_failed", "note_store_failed", "encode_failed"],
    ...["transform_failed", "transform_output_too_large", "transform_recipe_omitted"],
    ...["transform_base_revision_missing", "transform_output_revision_exhausted"],
    "session_state_unsupported",
    ...["authority_draining", "authority_not_module", "authority_generation_mismatch"],
    ...["authority_project_mismatch", "authority_transform_page_in_progress"],
    ...["attempt_mismatch", "authority_transform_page_attempt_mismatch", "kernel_unavailable"],
    ...["credential_value_too_large", "unsupported_platform", "data_dir_insecure"],
    ...["spawn_failed", "timeout", "signal_exit", "output_cap_exceeded", "malformed_output"],
    ...["exit_disagreement", "command_mismatch", "usage_error", "not_found", "open_failed"],
    ...["stat_failed", "read_failed", "not_directory", "not_regular_file", "multiply_linked"],
    ...["foreign_owner", "insecure_permissions", "oversize", "replaced_during_read"],
    ...["invalid_utf8", "invalid_json", "invalid_setup_socket", "invalid_key"],
    ...["invalid_daemon_id", "invalid_pid", "invalid_daemon_ver"],
    ...FAILING_REASONS,
];

/** Why the daemon began no summary with a pass: the word ahead of what `no_fire` of the transform response adds. */
const NO_SUMMARY = [
    ...["busy", "reattaching", "recovering", "recovered", "pending_rewrite", "no_models"],
    ...["eidnara_off", "compaction_off", "config_unread"],
    ...["missing_boundary", "backoff", "continued_ordinal_offset_missing", "trigger_false"],
    ...["assemble_failed", "assemble", "archived", "native_authority", "state_load_failed"],
    ...["subagent_session", "reconcile_pending", "superseded"],
];

const ERROR = {
    class: ERROR_CLASSES,
    code: ERROR_CODES,
    /** Of a call to the daemon, whether it left: behind `outcome_unknown` the daemon can have done what was asked. */
    kind: CALL_ERROR_KINDS,
    http_status: HTTP_STATUS,
    sqlite_code: SQLITE_CODE,
} as const satisfies Record<string, Field>;

export const LOG_FACTS = {
    /** A plugin that was loaded with its configuration. `unresolved` where the daemon does not go by the user's file. */
    configuration: { state: ["admitted", "unresolved"], warnings: COUNT, enabled: "switch" },
    fold_authority: { kind: ["eidnara", "native", "unresolved"] },
    /** A start of the daemon that was refused, or that failed often enough for a notice. */
    start_refused: { reason: [...FAILING_REASONS, ...NON_FAILING_REASONS] },
    /** One request of the harness: what the daemon decided, or why the plugin declined, and what went out. */
    pass: {
        decision: ["HARD", "SOFT", "SOFT+", "PASSTHROUGH", "declined", "cancelled", "error"],
        declined: PASS_DECLINE_REASONS,
        served_from: ["transform", "daemon_lkg", "last_applied", "raw", "unknown"],
        applied: "switch",
        summary_begun: "switch",
        no_summary: NO_SUMMARY,
        elapsed_ms: MILLISECONDS,
        daemon_ms: MILLISECONDS,
        messages: COUNT,
    },
    summary_wait: {
        event: ["begins", "without", "absent", "starting", "unanswered", "failed", "full"],
    },
    /** The provider refused a request as too long. */
    overflow: { reported_limit: { from: MIN_PLAUSIBLE_LIMIT, to: MAX_PLAUSIBLE_LIMIT } },
    /** Text that was to be captured and was not confirmed yet, or is lost. */
    capture: { event: ["pending", "unconfirmed", "lost"], ...ERROR },
    /** The transport let go of its connection to the daemon. */
    connection_let_go: { how: ["release", "retire", "disown"] },
    error: ERROR,
} as const satisfies Record<string, Record<string, Field>>;

export type LogFactKind = keyof typeof LOG_FACTS;
export type FactValue = string | number | boolean;
export type FactFields = Readonly<Record<string, FactValue>>;

/**
 * What of `fields` may stand in a fact of `kind`: a number in its range, a switch, and of a list its member. Another text
 * is "other". A field that the table does not know, or that holds another kind of value or a number out of its range, is
 * left out.
 */
export function checkedFields(
    kind: LogFactKind,
    fields: Readonly<Record<string, unknown>>,
): FactFields {
    const checked: Record<string, FactValue> = {};
    for (const [name, field] of Object.entries<Field>(LOG_FACTS[kind])) {
        const value = Object.hasOwn(fields, name) ? fields[name] : undefined;
        if (isNumbers(field)) {
            const number = numberIn(field, value);
            if (number !== undefined) checked[name] = number;
        } else if (field === "switch") {
            if (typeof value === "boolean") checked[name] = value;
        } else if (typeof value === "string") {
            checked[name] = field.find((member) => member === value) ?? "other";
        }
    }
    return checked;
}

const MAX_CAUSES = 8;

/**
 * The class and the codes of `error`, and of its causes where it has none itself. Anything can be thrown, so a member
 * whose read throws counts as absent: this runs where an error is being told, and nothing catches one there.
 */
export function errorFields(error: unknown): Record<string, unknown> {
    const chain: ((key: string) => unknown)[] = [];
    let current = error;
    while (typeof current === "object" && current !== null && chain.length < MAX_CAUSES) {
        const link = current;
        const member = (key: string) => readField(link, key);
        chain.push(member);
        current = member("cause");
    }
    const first = <V>(read: (member: (key: string) => unknown) => V | undefined): V | undefined =>
        chain.map(read).find((value) => value !== undefined);
    const known = (code: unknown) =>
        typeof code === "string" && ERROR_CODES.includes(code) ? code : undefined;
    const text = (value: unknown) => (typeof value === "string" ? value : undefined);
    const number = (value: unknown) => (typeof value === "number" ? value : undefined);
    return {
        class: first((member) => text(member("name"))),
        code:
            first((member) => known(member("code"))) ??
            first((member) => (text(member("code")) === undefined ? undefined : "other")),
        // Another error can have a member of this name, and it says something else there.
        kind: first((member) =>
            member("name") === "HostCallError" ? text(member("kind")) : undefined,
        ),
        // An error can have a number of another kind there, and the status is that of its cause.
        http_status: first(
            (member) =>
                numberIn(HTTP_STATUS, member("status")) ??
                numberIn(HTTP_STATUS, member("statusCode")),
        ),
        // `node:sqlite` has the number in `errcode`, and Bun's SQLite in `errno`.
        sqlite_code: first((member) =>
            number(member(member("name") === "SQLiteError" ? "errno" : "errcode")),
        ),
    };
}

export interface LoggedFact {
    readonly at: Date;
    /** The tag of the line; `undefined` where the fact is of the whole process. */
    readonly session: string | undefined;
    readonly kind: LogFactKind;
    readonly fields: FactFields;
}

const FACT_LINE =
    /^\[(\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}\.\d{3}Z)\] (?:\[eidnara\]\[([^\]]+)\] )?fact ([a-z_]+) (\{.*\})$/;

/** The fact in `line` of a log, or `undefined` where it holds none. */
export function readFact(line: string): LoggedFact | undefined {
    const [, time, tag, kind, json] = FACT_LINE.exec(line) ?? [];
    if (time === undefined || kind === undefined || json === undefined) return undefined;
    if (!Object.hasOwn(LOG_FACTS, kind)) return undefined;
    const at = new Date(time);
    let fields: unknown;
    try {
        fields = JSON.parse(json);
    } catch {
        return undefined;
    }
    if (Number.isNaN(at.getTime()) || !isRecord(fields)) return undefined;
    const known = kind as LogFactKind;
    const session = tag === "global" ? undefined : tag;
    return { at, session, kind: known, fields: checkedFields(known, fields) };
}
