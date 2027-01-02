import { randomUUID } from "node:crypto";
import { realpathSync } from "node:fs";
import { relative } from "node:path";
import { loadUserTierConfigDetailed } from "@eidnara/opencode/config";
import {
    eidnaraUserConfigBasePath,
    findTierFile,
    homeFault,
} from "@eidnara/opencode/config/config-paths";
import {
    literalChainModel,
    normalizeSummarizerChain,
} from "@eidnara/opencode/config/fold-authority";
import { expandConfigPath, shownFilePath } from "@eidnara/opencode/config/schema/eidnara";
import { resolveProjectRootDirectory } from "@eidnara/opencode/features/context/project-identity";
import { activeReviewer } from "@eidnara/opencode/shared/asked-models";
import type { HostClient, HostClientOptions } from "@eidnara/opencode/shared/host-client";
import { isHostCallError, rawJsonInteger } from "@eidnara/opencode/shared/host-client";
import {
    connectionFilePath,
    resolveLifecycleDataRoot,
} from "@eidnara/opencode/shared/host-lifecycle";
import { evaluateWire } from "@eidnara/opencode/shared/host-lifecycle/compatibility";
import { OTHER_INSTALL_REMEDY } from "@eidnara/opencode/shared/host-lifecycle/start-notice";
import { stateKey } from "@eidnara/opencode/shared/kernel-client/state";
import { memoryAutoCaptureEnabled } from "@eidnara/opencode/shared/memory-capture";
import { shellQuote } from "@eidnara/opencode/shared/shell-quote";
import { printableBlock, printableLine } from "../lib/terminal-text";
import {
    boundedText,
    decodePage,
    decodeReviewStatus,
    decodeSelected,
    decodeUseOutcome,
    integerText,
    isHex64,
    MAX_IDENTITY_BYTES,
    MAX_PAGE_ITEMS,
    MAX_TEXT_BYTES,
    type Proposal,
    type ReadTerminal,
    type Reference,
    type ReviewAnswer,
    type ReviewStatus,
    STATUS_COUNTERS,
} from "./review-wire";

export const REVIEW_HARNESS = "cli";
export const DEFAULT_LIMIT = 16;
const REQUEST_TIMEOUT_MS = 10_000;

/** One bound covers every daemon wait: the control calls, `route.open`, and the routed request. */
export function hostClientOptions(
    timeoutMs: number = REQUEST_TIMEOUT_MS,
): Pick<HostClientOptions, "requestTimeoutMs" | "routeOpenDeadlineMs"> {
    return { requestTimeoutMs: timeoutMs, routeOpenDeadlineMs: timeoutMs };
}

/** The connection-scoped operations the command uses. */
export type ReviewConnection = Pick<
    HostClient,
    "authenticated" | "catalogList" | "hostStatus" | "routeOpen" | "request" | "closeAsync"
>;

export interface ReviewCommandDependencies {
    connect: (connectionFile: string) => Promise<ReviewConnection>;
    /** Resolves a project path to the root the harness routes bind; throws when the path does not exist. */
    resolveProjectRoot: (path: string) => string;
    cwd: () => string;
    /** The person's own configuration file; `undefined` where there is none. */
    userConfigFile: () => string | undefined;
    env: Record<string, string | undefined>;
    stdout: (line: string) => void;
    stderr: (line: string) => void;
}

/** The OpenCode and Pi routes bind the Git worktree root, so a subdirectory reaches the same project digest; `realpathSync.native` first so a missing path still throws. */
export function defaultResolveProjectRoot(path: string): string {
    return resolveProjectRootDirectory(realpathSync.native(path));
}

/** The home is looked at on both sides of making the path, as the plugins' loaders do, since a link can come or go between. */
export function defaultUserConfigFile(): string | undefined {
    const before = homeFault();
    const base = eidnaraUserConfigBasePath();
    return base === undefined || before || homeFault() ? undefined : findTierFile(base);
}

export const defaultDependencies = {
    connect: async (connectionFile) => {
        const { HostClient } = await import("@eidnara/opencode/shared/host-client");
        return HostClient.connect({ connectionFile, ...hostClientOptions() });
    },
    resolveProjectRoot: defaultResolveProjectRoot,
    cwd: () => process.cwd(),
    userConfigFile: defaultUserConfigFile,
    env: process.env,
    stdout: (line) => console.log(line),
    stderr: (line) => console.error(line),
} satisfies ReviewCommandDependencies;

export type ReviewArgs =
    | {
          command: "list";
          project: string | null;
          limit: number;
          after: string | null;
          json: boolean;
      }
    | { command: "show"; project: string | null; causalIdentity: string; json: boolean }
    | { command: "outcome"; project: string | null; objectId: string; json: boolean }
    | { command: "status"; json: boolean };

export function usage(): string {
    return [
        "Usage:",
        "  eidnara review list [--project PATH] [--limit 1..64] [--after CURSOR] [--json]",
        "  eidnara review show <causal-identity> [--project PATH] [--json]",
        "  eidnara review outcome <decision-object-id> [--project PATH] [--json]",
        "  eidnara review status [--json]",
        "",
        "Reads completed MemoryReviewer outcomes for the project bound to PATH or the current",
        "directory, one page or one selected proposal per invocation. Nothing here changes",
        "canonical memory, accepts a proposal, or starts review work; retain and no_change",
        "proposals do not change, extend, or corroborate the memory they name.",
        "Outcome prints how many unretired serves a decision has, one per harness, session, and",
        "served set, and how many of those serves a dispute or contradiction followed, or",
        "unavailable when the Kernel cannot answer. Where memory is off for the project both are 0.",
        "Status is host-wide and names no project. An open activation state means model",
        "disclosure for review is admitted, by the deployment owner's activation record or by",
        "the user's memory_reviewer.enabled switch; it is not compaction status, and it applies",
        'nothing. Its line "Session review" says whether your own configuration file turns the',
        "session review on; that review changes memory without asking. The daemon connection is a",
        "bearer key, not an OS sandbox.",
    ].join("\n");
}

export function parseReviewArgs(args: string[]): ReviewArgs | string {
    const [command, ...rest] = args;
    if (command !== "list" && command !== "show" && command !== "outcome" && command !== "status")
        return usage();
    let project: string | null = null;
    let limit = DEFAULT_LIMIT;
    let after: string | null = null;
    let json = false;
    const positional: string[] = [];
    for (let index = 0; index < rest.length; index++) {
        const token = rest[index];
        const value = (): string | null => (index + 1 < rest.length ? rest[++index] : null);
        switch (token) {
            case "--json":
                json = true;
                break;
            case "--project": {
                if (command === "status") return "review status takes no --project";
                const path = value();
                if (path === null || path.length === 0) return "--project requires a path";
                project = path;
                break;
            }
            case "--limit": {
                if (command !== "list") return `review ${command} takes no --limit`;
                const text = value();
                const parsed =
                    text !== null && /^[1-9][0-9]?$/.test(text) ? Number(text) : Number.NaN;
                if (!(parsed >= 1 && parsed <= MAX_PAGE_ITEMS))
                    return `--limit must be 1..${MAX_PAGE_ITEMS}`;
                limit = parsed;
                break;
            }
            case "--after": {
                if (command !== "list") return `review ${command} takes no --after`;
                const cursor = value();
                if (!isHex64(cursor)) return "--after must be a lower-hex sha256 causal identity";
                after = cursor;
                break;
            }
            default:
                if (token.startsWith("-"))
                    return `Unknown review argument: ${printableLine(token, 64)}`;
                positional.push(token);
        }
    }
    if (command === "show") {
        if (positional.length !== 1 || !isHex64(positional[0])) {
            return "review show requires one lower-hex sha256 causal identity";
        }
        return { command, project, causalIdentity: positional[0], json };
    }
    if (command === "outcome") {
        if (
            positional.length !== 1 ||
            positional[0].length === 0 ||
            boundedText(positional[0], MAX_IDENTITY_BYTES) === null
        ) {
            return `review outcome requires one decision object id of 1 to ${MAX_IDENTITY_BYTES} bytes`;
        }
        return { command, project, objectId: positional[0], json };
    }
    if (positional.length > 0) {
        return `Unexpected review ${command} argument: ${printableLine(positional[0], 64)}`;
    }
    return command === "list" ? { command, project, limit, after, json } : { command, json };
}

function terminalText(terminal: ReadTerminal): string {
    switch (terminal) {
        case "disabled":
            return "Review access is disabled: no review store is installed, or this bound root has no active MODULE memories authority, including no authority-route binding, or memory is off for this project. The daemon does not identify which cause applies.";
        case "store_unavailable":
            return "The review store could not be read.";
        case "not_selected":
            return "No selected proposal: there is no completed receipt for this identity, or its outcome selected nothing.";
        case "incarnation_mismatch":
            return "The receipt was recorded under another Kernel or Memory Store incarnation.";
        case "selection_mismatch":
            return "The receipt's selection does not match the staged proposal.";
        case "kernel_refused":
            return "The Kernel refused the read.";
        case "review_expired":
            return "The review hold has expired; the proposal is no longer readable.";
        default:
            return "A disclosed input no longer passes the Kernel for a local reader.";
    }
}

/** JSON output with every `bigint` as an exact number token; safe integers already serialize exactly. */
function toJson(value: unknown): string {
    return JSON.stringify(value, (_key, entry) =>
        typeof entry === "bigint" ? rawJsonInteger(entry) : entry,
    );
}

function refusalLines<T extends ReadTerminal, B>(
    answer: Exclude<ReviewAnswer<T, B>, { kind: "body" }>,
    json: boolean,
): string {
    if (json) return toJson(answer);
    if (answer.kind === "terminal") return terminalText(answer.terminal);
    if (answer.kind === "state") return `Kernel state: ${stateKey(answer.state)}`;
    return `The response could not be validated: ${answer.detail}.`;
}

function referenceLines(label: string, references: Reference[]): string[] {
    if (references.length === 0) return [`${label}: none`];
    return [
        `${label}:`,
        ...references.map((reference) => {
            const span = reference.span
                ? ` [${printableLine(reference.span.alias, MAX_IDENTITY_BYTES)} ${integerText(reference.span.start)}..${integerText(reference.span.end)}]`
                : "";
            return `  ${printableLine(reference.evidence_id, MAX_IDENTITY_BYTES)}${span}`;
        }),
    ];
}

function proposalLines(proposal: Proposal): string[] {
    const target =
        proposal.target.kind === "staged_candidate"
            ? `staged candidate ${printableLine(proposal.target.candidate_id, MAX_IDENTITY_BYTES)}`
            : `memory ${printableLine(proposal.target.object_id, MAX_IDENTITY_BYTES)} revision ${integerText(proposal.target.source_revision)} known as of ${integerText(proposal.target.known_as_of)} commit token ${integerText(proposal.target.commit_token)}`;
    const lines = [`Action: ${proposal.action}`, `Target: ${target}`];
    if (proposal.new_text !== undefined) {
        // Every text line is indented so a model-authored line such as `Support:` never reads as the command's own field.
        lines.push(
            "Text:",
            ...printableBlock(proposal.new_text)
                .split("\n")
                .map((line) => `  ${line}`),
        );
    }
    lines.push(...referenceLines("Support", proposal.support));
    lines.push(...referenceLines("Contradictions", proposal.contradictions));
    lines.push(
        proposal.limitations.length === 0
            ? "Limitations: none"
            : `Limitations:\n${proposal.limitations.map((text) => `  ${printableLine(text, MAX_TEXT_BYTES)}`).join("\n")}`,
    );
    lines.push(`Uncertainty: ${proposal.uncertainty}`);
    lines.push(
        `Manifest: ${printableLine(proposal.manifest.manifest_id, MAX_IDENTITY_BYTES)} ${proposal.manifest.digest}`,
    );
    return lines;
}

const UNREPORTED = "unreported";

/** Characters a POSIX shell passes through unquoted. */
const SHELL_PLAIN = /^[A-Za-z0-9_./-]+$/;
/** Linux `PATH_MAX`. */
const MAX_PATH_LINE = 4096;

/** The command reruns the same walk from any directory: the root is explicit and a non-default page size is repeated. */
function nextPageCommand(projectRoot: string, limit: number, next: string): string {
    // A root that printable rendering would alter cannot be quoted back into a command that reaches the same directory.
    if (printableLine(projectRoot, MAX_PATH_LINE) !== projectRoot) {
        return `rerun this command with --after ${next}`;
    }
    const project = SHELL_PLAIN.test(projectRoot) ? projectRoot : shellQuote(projectRoot);
    const size = limit === DEFAULT_LIMIT ? "" : ` --limit ${limit}`;
    return `eidnara review list --project ${project}${size} --after ${next}`;
}

/**
 * What the person's own file says of the session review, by the reader that both plugins go by. The switch alone does not
 * say it: the review of single memories runs by the same one, and neither runs without a model. A file that this reader
 * refuses says nothing for certain, since the daemon reads it by a check of its own.
 */
function sessionReviewLine(
    path: string,
    { config, admission }: ReturnType<typeof loadUserTierConfigDetailed>,
): string {
    const file = `your file ${shownFilePath(path)}`;
    if (admission.status === "unresolved") {
        return `Session review: not certain; ${file} is refused by the plugins' reader, and the daemon may still review by it: ${printableLine(admission.reason, MAX_TEXT_BYTES)}`;
    }
    if (!config.memory_reviewer?.enabled) {
        return `Session review: off; ${file} does not turn it on.`;
    }
    const turnsOn = `Session review: off; ${file} turns the switch on and`;
    // The reader takes such a list for none and says so, and the daemon reviews no project by it.
    if (config.configWarnings?.some((warning) => warning.includes('"excluded_projects"'))) {
        return `${turnsOn} its memory_reviewer.excluded_projects is no list of directories, each absolute or from ~/, with no white space at an end and no {env:} or {file:} reference, so no project is reviewed.`;
    }
    const reviewer = activeReviewer(config);
    const named = literalChainModel(reviewer?.model);
    const model = named ?? normalizeSummarizerChain(config.history_summarizer)[0];
    if (reviewer === undefined || model === undefined) {
        return `${turnsOn} leaves no model to review by.`;
    }
    const shown = (reference: string) => printableLine(reference, MAX_IDENTITY_BYTES);
    if (reviewer.review === "session" && reviewer.apply !== "propose") {
        if (!config.enabled || !memoryAutoCaptureEnabled(config)) {
            return `${turnsOn} memory capture off, so no session is sent.`;
        }
        if (config.principal !== undefined) {
            return `Session review: not certain; ${file} turns the switch on and names a principal: sessions opened under it are not reviewed, and those of a harness that started before may still be.`;
        }
        const origin = named === undefined ? " (the first of your summarizer chain)" : "";
        return `Session review: on by ${file}; mode ${reviewer.apply}; model ${shown(model)}${origin}; it changes memory without asking.`;
    }
    if (!config.enabled || !config.memory.enabled) {
        return `${turnsOn} memory off, so no memory is reviewed.`;
    }
    const firstStage = shown(literalChainModel(reviewer.stage1_model) ?? "derived");
    const decider = literalChainModel(reviewer.classifier);
    const classifier = decider === undefined ? "" : `; classifier ${shown(decider)}`;
    return `Session review: off; ${file} turns on the review of single memories: mode ${reviewer.apply}; review model ${shown(model)}; first-stage model ${firstStage}${classifier}.`;
}

/** The line of the person's switch, and behind it one where their file leaves the working directory's project out of the review: a directory that it lists is the root or holds it, with each link followed. One that is not there holds no project that is. That line names no project and no path. */
function reviewSwitchText(dependencies: ReviewCommandDependencies): string {
    const path = dependencies.userConfigFile();
    if (path === undefined) return "Session review: off; you have no configuration file.";
    const loaded = loadUserTierConfigDetailed(path);
    const own = sessionReviewLine(path, loaded);
    const followed = (at: string) => {
        try {
            return realpathSync.native(at);
        } catch {
            return undefined;
        }
    };
    try {
        const root = followed(dependencies.resolveProjectRoot(dependencies.cwd()));
        const holds = (listed: string) => {
            const at = followed(expandConfigPath(listed));
            return (
                at !== undefined && root !== undefined && !/^\.\.(?:\/|$)/.test(relative(at, root))
            );
        };
        if (!loaded.config.memory_reviewer?.excluded_projects?.some(holds)) return own;
    } catch {
        return own;
    }
    return `${own}\nThis project: kept out of review by your own file (memory_reviewer.excluded_projects).`;
}

function measured(value: number | null, unit = ""): string {
    return value === null ? "unavailable" : `${value}${unit}`;
}

function sessionCountsLine({ counters, session_given_up_at_ms }: ReviewStatus): string {
    const {
        session_passes: passes,
        session_requests: requests,
        sessions_given_up: givenUp,
    } = counters;
    const since = "Session review since the daemon started:";
    if (passes === null || requests === null || givenUp === null) return `${since} unavailable.`;
    const last = givenUp === 0 ? "" : ` (last at ${measured(session_given_up_at_ms, " ms")})`;
    const counted = (count: number, one: string, more: string) =>
        `${count} ${count === 1 ? one : more}`;
    return `${since} ${counted(passes, "pass", "passes")}, ${counted(requests, "request", "requests")} sent, ${counted(givenUp, "session", "sessions")} given up${last}.`;
}

function statusLines(status: ReviewStatus, sessionReview: string): string[] {
    const lines = [
        `MemoryReviewer store: ${status.memory_reviewer_state ?? UNREPORTED}`,
        `Activation (disclosure admission, not application): ${status.activation_state ?? UNREPORTED}`,
        sessionReview,
        `Sampled at: ${measured(status.sampled_at_ms, " ms")}`,
    ];
    for (const name of STATUS_COUNTERS) {
        lines.push(`${name}: ${measured(status.counters[name])}`);
    }
    if (status.memory_reviewer_state === "ready") lines.push(sessionCountsLine(status));
    lines.push(
        "The other counters are overlapping populations over the whole data home, not a total, a ratio, or a per-project view.",
    );
    return lines;
}

/** Only closed codes and error names reach the terminal; a message may carry peer text. */
export function failureText(subject: string, error: unknown): string {
    if (isHostCallError(error)) {
        const code = error.code === undefined ? "" : ` (${printableLine(error.code, 64)})`;
        return `${subject} failed: ${error.kind}${code}.`;
    }
    const { name, code } = (error ?? {}) as { name?: unknown; code?: unknown };
    if (name === "ConnectionFileError" && code === "not_found") {
        return `${subject} failed: the daemon connection file is absent; start the daemon first.`;
    }
    return `${subject} failed before a response could be formed (${printableLine(typeof name === "string" ? name : "error", 64)}).`;
}

export function rootFailureText(subject: string, reason: "data_dir_insecure" | "no_data_dir") {
    const cause =
        reason === "data_dir_insecure"
            ? "the data directory is insecure"
            : "no data directory could be resolved";
    return `${subject} failed: ${cause}.`;
}

export async function runReviewCommand(
    args: string[],
    dependencies: ReviewCommandDependencies = defaultDependencies,
): Promise<number> {
    const parsed = parseReviewArgs(args);
    if (typeof parsed === "string") {
        dependencies.stderr(parsed);
        return 2;
    }
    const subject = `Review ${parsed.command}`;
    const root = resolveLifecycleDataRoot(dependencies.env);
    if (!root.ok) {
        dependencies.stderr(rootFailureText(subject, root.reason));
        return 1;
    }
    let projectRoot: string | null = null;
    if (parsed.command !== "status") {
        try {
            projectRoot = dependencies.resolveProjectRoot(parsed.project ?? dependencies.cwd());
        } catch {
            dependencies.stderr(
                `Review ${parsed.command} failed: the project path does not exist.`,
            );
            return 2;
        }
    }
    let connection: ReviewConnection;
    try {
        connection = await dependencies.connect(connectionFilePath(root.root));
    } catch (error) {
        dependencies.stderr(failureText(subject, error));
        return 1;
    }
    try {
        const rendered = await render(parsed, connection, projectRoot, dependencies);
        dependencies.stdout(rendered.text);
        return rendered.ok ? 0 : 1;
    } catch (error) {
        dependencies.stderr(failureText(subject, error));
        return 1;
    } finally {
        await connection.closeAsync().catch(() => {});
    }
}

async function render(
    parsed: ReviewArgs,
    connection: ReviewConnection,
    projectRoot: string | null,
    dependencies: ReviewCommandDependencies,
): Promise<{ text: string; ok: boolean }> {
    const expectedDaemonId = connection.authenticated?.daemonId;
    if (!expectedDaemonId) throw new Error("the daemon went before it was asked for its build");
    const fence = { expectedDaemonId };
    const snapshot = await connection.hostStatus(fence);
    if (!evaluateWire(snapshot.wireDigest).ok) {
        return {
            ok: false,
            text: parsed.json
                ? toJson({ kind: "incompatible", detail: "daemon of another build" })
                : `Review access is unavailable: the running daemon is of another build. ${OTHER_INSTALL_REMEDY}`,
        };
    }
    if (parsed.command === "status" || projectRoot === null) {
        const status = decodeReviewStatus(snapshot.metrics);
        return {
            ok: true,
            text: parsed.json
                ? toJson({ kind: "status", health: snapshot.health, ...status })
                : [
                      `Host health: ${snapshot.health}`,
                      ...statusLines(status, reviewSwitchText(dependencies)),
                  ].join("\n"),
        };
    }
    // Compatibility is discovered on the same connection: the context module must be served before a route is opened to it.
    const catalog = await connection.catalogList(fence);
    if (!catalog.some((entry) => entry.module_id === "context")) {
        return {
            ok: false,
            text: parsed.json
                ? toJson({ kind: "incompatible", detail: "context module absent" })
                : "Review access is unavailable: the daemon serves no context module.",
        };
    }
    const session = `eidnara-review:${randomUUID()}`;
    const handle = await connection.routeOpen(
        { kind: "tool_provider", module_id: "context" },
        { project_root: projectRoot, harness: REVIEW_HARNESS, session },
        { ...fence, consumerIdentity: null },
    );
    const envelope = { session_id: session, project_root: projectRoot };
    if (parsed.command === "list") {
        const raw = await connection.request(
            handle,
            {
                ...envelope,
                method: "review.list",
                limit: parsed.limit,
                after: parsed.after,
            },
            { exactIntegers: true },
        );
        const answer = decodePage(raw, parsed.limit, parsed.after);
        if (answer.kind !== "body") return { ok: false, text: refusalLines(answer, parsed.json) };
        const { items, next } = answer.body;
        if (parsed.json) {
            return {
                ok: true,
                text: toJson({ kind: "page", project_root: projectRoot, items, next }),
            };
        }
        const lines = [`Project: ${printableLine(projectRoot, MAX_PATH_LINE)}`];
        if (items.length === 0) {
            lines.push(
                "No completed outcomes on this page. A rule that a session review replaced is not listed here: `/eidnara-memory-mark list` shows it with what replaced it.",
            );
        }
        for (const item of items) {
            const reason = item.reason ? ` (${item.reason})` : "";
            const selected = item.selected ? " selected" : "";
            lines.push(
                `${item.causal_identity} gen ${integerText(item.generation)} ${item.outcome}${reason}${selected}`,
            );
        }
        lines.push(
            next === null
                ? "End of walk. Outcomes completing behind the cursor appear on a fresh walk."
                : `Next page: ${nextPageCommand(projectRoot, parsed.limit, next)}`,
        );
        return { ok: true, text: lines.join("\n") };
    }
    if (parsed.command === "outcome") {
        return renderOutcome(parsed, connection, handle, envelope, projectRoot);
    }
    const raw = await connection.request(
        handle,
        {
            ...envelope,
            method: "review.read",
            causal_identity: parsed.causalIdentity,
        },
        { exactIntegers: true },
    );
    const answer = decodeSelected(raw, parsed.causalIdentity);
    if (answer.kind !== "body") return { ok: false, text: refusalLines(answer, parsed.json) };
    const selected = answer.body;
    if (parsed.json) {
        return {
            ok: true,
            text: toJson({ kind: "proposal", project_root: projectRoot, ...selected }),
        };
    }
    return {
        ok: true,
        text: [
            `Project: ${printableLine(projectRoot, MAX_PATH_LINE)}`,
            `Causal identity: ${selected.causal_identity}`,
            `Reference: ${printableLine(selected.reference.database_incarnation_id, MAX_IDENTITY_BYTES)} ${printableLine(selected.reference.candidate_id, MAX_IDENTITY_BYTES)} ${selected.reference.payload_digest}`,
            ...proposalLines(selected.proposal),
            `Review expires at: ${integerText(selected.review_expires_at)} ms`,
            "Reference only: this proposal is not applied, and viewing it changes nothing.",
        ].join("\n"),
    };
}

/** One `review.use_outcome` read: both counts, or `unavailable` for any other answer, including a daemon that predates the method. */
async function renderOutcome(
    parsed: Extract<ReviewArgs, { command: "outcome" }>,
    connection: ReviewConnection,
    handle: Parameters<ReviewConnection["request"]>[0],
    envelope: { session_id: string; project_root: string },
    projectRoot: string,
): Promise<{ text: string; ok: boolean }> {
    const unavailable = (answer: unknown, detail: string) => ({
        ok: false,
        text: parsed.json
            ? toJson({ kind: "unavailable", project_root: projectRoot, answer })
            : `Use-outcome counts: unavailable (${detail}).`,
    });
    let raw: unknown;
    try {
        raw = await connection.request(
            handle,
            { ...envelope, method: "review.use_outcome", object_id: parsed.objectId },
            { exactIntegers: true },
        );
    } catch (error) {
        if (!isHostCallError(error)) throw error;
        if (error.code === "unrecognized_request_shape") {
            return unavailable(
                { kind: "error", code: error.code },
                "the daemon does not answer review.use_outcome",
            );
        }
        if (error.code === "invalid_response_body") {
            return unavailable(
                { kind: "error", code: error.code },
                "the daemon's answer could not be decoded",
            );
        }
        throw error;
    }
    const answer = decodeUseOutcome(raw, parsed.objectId);
    if (answer.kind === "state")
        return unavailable(answer, `Kernel state ${stateKey(answer.state)}`);
    if (answer.kind === "malformed") {
        return unavailable(answer, `the response could not be validated: ${answer.detail}`);
    }
    const counts = answer.body;
    if (parsed.json) {
        return { ok: true, text: toJson({ kind: "counts", project_root: projectRoot, ...counts }) };
    }
    return {
        ok: true,
        text: [
            `Project: ${printableLine(projectRoot, MAX_PATH_LINE)}`,
            `Decision: ${printableLine(counts.object_id, MAX_IDENTITY_BYTES)}`,
            `Unretired serves: ${counts.served_sessions}`,
            `Disputed after serve: ${counts.disputed_after_serve}`,
            "Counts cover the project's unretired serves; a serve is counted disputed when a dispute or contradiction committed after it. Where memory is off for the project both are 0.",
        ].join("\n"),
    };
}
