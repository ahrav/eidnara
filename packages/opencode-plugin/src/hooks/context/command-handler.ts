import { randomUUID } from "node:crypto";
import type { MemoryOffSource } from "../../config/project-security";
import type { ContextResearcherConfig } from "../../config/schema/eidnara";
import { runContextResearcher } from "../../features/context/context-researcher/agent";
import { augmentationBlock } from "../../features/context/context-researcher/core";
import { clearSessionPollCaches } from "../../plugin/rpc-handlers";
import type { PluginContext } from "../../plugin/types";
import { sessionLog } from "../../shared";
import { formatSearchAdmission } from "../../shared/admission-status";
import { beginAugmentationWait } from "../../shared/augmentation-wait";
import { newNameLine } from "../../shared/changed-name";
import { type CommandLifetimes, createCommandLifetimes } from "../../shared/command-lifetimes";
import {
    formatCompactionTimingLines,
    summarizeCompactionTiming,
} from "../../shared/compaction-timing";
import { dropWaitingMessages, parseDropWaitingArgs } from "../../shared/drop-waiting";
import { FLUSH_STATUS_TIMEOUT_MS, flushAnswer } from "../../shared/flush-answer";
import {
    editsAloneText,
    foldAuthorityStatus,
    formatFoldAuthorityLines,
    type PluginFoldAuthority,
    withDiskAuthority,
} from "../../shared/fold-authority-status";
import { unconfirmedDaemonOf } from "../../shared/host-lifecycle/unconfirmed-daemon";
import { type KernelClientResolver, renderToolStateText } from "../../shared/kernel-client";
import { unavailable } from "../../shared/kernel-client/state";
import {
    captureStatusText,
    editorPromptMark,
    markOpenCodeCommandParts,
    memoryOffBeside,
    memoryStatusText,
    type sessionMemoryOff,
    statusOfRoot,
    TYPED_AT,
    unreadCommandLinesText,
} from "../../shared/memory-capture";
import {
    listedMemory,
    MEMORY_LIST_UNAVAILABLE_TITLE,
    type MemoryList,
    type MemoryListRequest,
    memoryMarkAnswer,
    parseMemoryListArgs,
    projectMemoryReach,
    renderMemoryList,
    unreadList,
} from "../../shared/memory-list";
import {
    formatMemoryMarkOutcome,
    formatMemoryMarkUsage,
    MEMORY_MARK_COMMAND,
    MEMORY_MARK_CONFIRM_FLAG,
    MEMORY_MARK_USAGE,
    memoryMarkOperationId,
    parseMemoryMarkArgs,
    parseMemoryShowArgs,
    runMemoryMarkCommand,
} from "../../shared/memory-mark-command";
import { statusProjectLines } from "../../shared/memory-project";
import { renderMemoryShow } from "../../shared/memory-show";
import { modelUsageLines } from "../../shared/model-usage";
import { getSdkWindowUnderFloor, type ModelLimits } from "../../shared/models-dev-cache";
import type { UnservedAddresses } from "../../shared/moved-address";
import { sessionNameLines } from "../../shared/named-person";
import { RECOMP_OFF } from "../../shared/recomp-command";
import { parseReturnedArgs, takeSessionBack } from "../../shared/returned-session";
import { answerSession, dropGivenBackPrompt, notifySession } from "../../shared/rpc-notifications";
import { shellQuote } from "../../shared/shell-quote";
import { awsCredentialsHealth, formatAwsCredentialsHealth } from "../../shared/source-health";
import { summarizerNotice, summaryOutage } from "../../shared/summarizer-failure";
import {
    formatTailHygiene,
    resolveTailHygieneStatus,
    type WireTailHygieneBaseline,
} from "../../shared/tail-hygiene-status";
import { formatWindowDerivationLine, noWindowLine } from "../../shared/window-geometry";
import { resolveContextWindowGeometry } from "./event-resolvers";
import { answersLater, MAX_WRAPUP_REQUEST_BUDGET_MS } from "./module-transport";
import { isStatusNotUp, NOT_UP_STATUS, STAYS_OFF_STATUS, statusTimeoutMs } from "./not-up";
import type { NotificationParams, TuiToast } from "./send-session-notification";
import { PromptRefusedError, sendUserPrompt, wholeToast } from "./send-session-notification";
import type { RustModeModuleClient } from "./transform-session-client";

export function parseWrapupArgs(
    raw: string,
): { ok: true; messagesToKeep: number } | { ok: false; message: string } {
    const trimmed = raw.trim();
    if (trimmed === "") return { ok: true, messagesToKeep: 20 };
    if (!/^\d+$/.test(trimmed)) {
        return {
            ok: false,
            message:
                "Usage: `/eidnara-wrapup [messages_to_keep]` where messages_to_keep is a positive integer.",
        };
    }
    const messagesToKeep = Number.parseInt(trimmed, 10);
    if (!Number.isSafeInteger(messagesToKeep) || messagesToKeep <= 0) {
        return { ok: false, message: "messages_to_keep must be a positive integer." };
    }
    return { ok: true, messagesToKeep };
}

export interface CommandExecuteInput {
    command: string;
    sessionID: string;
    arguments: string;
}

export interface CommandExecuteOutput {
    parts: Array<{ type: string; text?: string }>;
}

const SENTINEL_PREFIX = "__CONTEXT_MANAGEMENT_";

// Effect HTTP uses plain-string TypeIds, not Symbols.
// Effect HTTP guards check string keys, so plugin-built responses need no Effect import.
const HTTP_SERVER_RESPONSE_TYPE_ID = "~effect/http/HttpServerResponse";
const HTTP_COOKIES_TYPE_ID = "~effect/http/Cookies";
const HTTP_BODY_TYPE_ID = "~effect/http/HttpBody";
const ERROR_REPORTER_IGNORE = "~effect/ErrorReporter/ignore";
const ANSWER_CONTENT_TYPE = "text/plain; charset=utf-8";

/** The 204 response prevents OpenCode from forwarding the handled command to the LLM.
 *
 * The thrown `Error` preserves `.message` and `.stack` on hosts that do not recognize the Effect HTTP tags.
 * The thrown duck-typed 204 Effect response makes OpenCode treat the command as handled without importing Effect.
 * OpenCode recognizes responses with the `"~effect/http/HttpServerResponse"` TypeId.
 * OpenCode recognizes `"~effect/http/HttpServerResponse" in defect`.
 * The HTTP boundary skips JSON-500 logging when it recognizes the response.
 * The HTTP boundary writes a recognized response as HTTP 204.
 *
 * Response.toWeb's empty-body path requires status, statusText, headers, cookies.cookies, and body._tag.
 *
 * The shim duck-types an Effect HTTP response because the command hook has no handled, cancel, or no-reply result.
 *
 * With an `answer` the response is a 400 that holds the text: the web app, an editor and `opencode run`
 * show it as what became of the command. The text stays out of the error's message and stack, which
 * OpenCode puts into the traces it exports.
 * */
function throwSentinel(command: string, answer?: string): never {
    const sentinel = new Error(`${SENTINEL_PREFIX}${command.toUpperCase()}_HANDLED__`) as Error &
        Record<string, unknown>;
    sentinel[HTTP_SERVER_RESPONSE_TYPE_ID] = HTTP_SERVER_RESPONSE_TYPE_ID;
    sentinel[ERROR_REPORTER_IGNORE] = true;
    sentinel.status = answer === undefined ? 204 : 400;
    sentinel.statusText = undefined;
    sentinel.headers = answer === undefined ? {} : { "content-type": ANSWER_CONTENT_TYPE };
    sentinel.cookies = { [HTTP_COOKIES_TYPE_ID]: HTTP_COOKIES_TYPE_ID, cookies: {} };
    sentinel.body = { [HTTP_BODY_TYPE_ID]: HTTP_BODY_TYPE_ID, ...responseBody(answer) };
    throw sentinel;
}

function responseBody(answer: string | undefined): Record<string, unknown> {
    if (answer === undefined) return { _tag: "Empty" };
    const body = new TextEncoder().encode(answer);
    return {
        _tag: "Uint8Array",
        body,
        contentType: ANSWER_CONTENT_TYPE,
        contentLength: body.length,
    };
}

/** Stops OpenCode from sending a command the plugin has already answered. */
export function stopHandledCommand(command: string, answer?: string): never {
    throwSentinel(command, answer);
}

/** The headings of a command that failed. `/eidnara-<command>: Unavailable` is a setting of the user's and no failure. */
const FAILED_HEADING = /: Failed$|^Eidnara \w+: Unavailable$/;

interface ReplyDeps {
    /** OpenCode's own toast, which reaches a terminal that has no TUI plugin of Eidnara's. */
    showToast?: (toast: TuiToast) => void;
    /** Leaves a toast that our own terminal shows its time, ahead of the notices that wait for their turn. */
    holdScreen?: (forMs: number | undefined) => void;
    /** The configured `toast_duration_ms`. At 0 our terminal shows no toast. */
    toastDurationMs?: number;
    isSessionDeleted?: (sessionId: string) => boolean;
}

/**
 * A dialog with the text, or the status dialog, which loads what it shows. Left out, a toast shows a text
 * that it holds whole.
 */
type ReplyDialog = "text" | "status";

/** A prompt of the user's that a command did not send, or cannot say that it did. */
interface LostPrompt {
    text: string;
    /** What OpenCode's toast says of it. It quotes neither the prompt nor the reply. Left out where the user took the prompt back. */
    notice: string | undefined;
}

/**
 * Ends a command with its reply, a text under a `##` heading that names the outcome, and writes
 * nothing into the session. A row of the session would take OpenCode's prompt road, where an undo
 * that still waits becomes final and the first row of an untitled session waits for its title.
 *
 * The request carries the whole text in every case, since nothing in it says which client sent it. A
 * TUI of ours that names the session shows it besides, at once or when it comes to the session: the text
 * waits until one acknowledges it (`answerSession`). OpenCode's own terminal, read at 1.19.6, ignores
 * what its request is answered with, so where no TUI of ours has shown the reply in time, OpenCode's
 * toast says that the command was answered, under the outcome. That toast reaches every terminal of
 * the OpenCode server, also one in another project, and so it quotes nothing of the text, and it
 * names no cause, since none is known.
 *
 * Of a `lost` prompt with a notice OpenCode's toast tells in every case, once and at once. Another terminal of the
 * session can acknowledge the reply, while the one that asked has cleared its input and shows nothing.
 */
function reply(
    deps: ReplyDeps,
    target: { command: string; sessionId: string; isPassing?: boolean },
    text: string,
    dialog?: ReplyDialog,
    lost?: LostPrompt,
): never {
    const { command, sessionId } = target;
    if (deps.isSessionDeleted?.(sessionId)) throwSentinel(command);
    const [heading = "", ...body] = text.split("\n\n");
    const title = heading.replace(/^## /, "");
    const message = body.join("\n\n");
    const toastsOn = deps.toastDurationMs === undefined || deps.toastDurationMs > 0;
    const toast = dialog === undefined && toastsOn ? wholeToast(text) : undefined;
    // The status dialog loads what it shows by a read of its own, which can fail, so it has the text too.
    const action = dialog === "status" ? "show-status-dialog" : "show-result-dialog";
    const variant = FAILED_HEADING.test(title) ? "error" : "info";
    if (lost?.notice) deps.showToast?.({ title, message: lost.notice, variant });
    if (toast) deps.holdScreen?.(deps.toastDurationMs);
    answerSession({
        command,
        sessionId,
        type: toast ? "toast" : "action",
        payload: toast ? { ...toast } : { action, title, message },
        prompt: lost?.text,
        isPassing: target.isPassing,
        onUnshown: (waits) => {
            if (lost?.notice) return;
            const next = waits ? " The next terminal that opens its session shows it." : "";
            deps.showToast?.({
                title,
                message: `/${command} was answered, but its text could not be shown in a terminal.${next} To check Eidnara's plugin, run:\neidnara doctor`,
                variant,
            });
        },
    });
    throwSentinel(command, `${title}\n\n${message}`);
}

/** Says how a command goes on. The toast is progress and no answer, so none waits for a terminal that comes later. */
function announce(
    deps: ReplyDeps,
    sessionId: string,
    title: string,
    message: string,
    variant: "info" | "warning" = "info",
): void {
    const toast = { title, message, variant };
    if (notifySession("toast", { ...toast }, sessionId)) deps.holdScreen?.(deps.toastDurationMs);
    else deps.showToast?.(toast);
}

class SessionDeletedDuringCommandError extends Error {}

function rethrowDeletedCommand(error: unknown, command: string): void {
    if (error instanceof SessionDeletedDuringCommandError) throwSentinel(command);
}

export function moduleResponseValue(response: unknown): Record<string, unknown> {
    if (response && typeof response === "object") {
        const value = response as Record<string, unknown>;
        if (value.result && typeof value.result === "object") {
            return value.result as Record<string, unknown>;
        }
        return value;
    }
    return {};
}

function rustCommandId(operation: string): string {
    return `opencode-${operation}-${randomUUID()}`;
}

function formatWrapupMessage(value: Record<string, unknown>): string {
    const disposition = typeof value.disposition === "string" ? value.disposition : "failed";
    const summary = typeof value.summary === "string" ? value.summary : "";
    const rounds = typeof value.rounds === "number" ? value.rounds : 0;
    switch (disposition) {
        case "completed":
            return `## Eidnara Wrapup: Completed\n\n${summary || "Wrapup completed."}${summary && rounds > 0 ? ` (${rounds} round${rounds === 1 ? "" : "s"})` : ""}`;
        case "nothing_to_compact":
            return `## Eidnara Wrapup: Nothing To Compact\n\n${summary || "Nothing to compact."}`;
        case "already_in_progress":
            return `## Eidnara Wrapup: Already Running\n\n/eidnara-wrapup is already running for this session${rounds > 0 ? ` (${rounds} round${rounds === 1 ? "" : "s"} complete)` : ""}. Wait for it to finish, then run /eidnara-wrapup again if more history remains.`;
        case "retryable":
            // A nonterminal disposition indicates that the drain made progress but stopped before the keep watermark for a retryable reason.
            // The orchestrator renders retryable dispositions as Partial rather than Failed.
            // A retryable disposition instructs the user to rerun /eidnara-wrapup instead of reporting failure.
            return `## Eidnara Wrapup: Partial\n\n${summary || "Wrapup made progress but stopped before the keep watermark."} Run /eidnara-wrapup again to continue.`;
        default:
            return `## Eidnara Wrapup: Failed\n\n${summary || "Wrapup failed; try /eidnara-wrapup again."}${rounds > 0 ? ` (${rounds} round${rounds === 1 ? "" : "s"})` : ""}`;
    }
}

function statusUsage(value: Record<string, unknown>): Record<string, unknown> {
    return value.usage && typeof value.usage === "object"
        ? (value.usage as Record<string, unknown>)
        : {};
}

function statusInputTokens(value: Record<string, unknown>): number {
    const usage = statusUsage(value);
    return typeof usage.current_total_input_tokens === "number"
        ? usage.current_total_input_tokens
        : 0;
}

function statusCount(value: Record<string, unknown>, key: string): number {
    return typeof value[key] === "number" ? (value[key] as number) : 0;
}

function statusObject(value: Record<string, unknown>, key: string): Record<string, unknown> {
    const nested = value[key];
    return nested && typeof nested === "object" ? (nested as Record<string, unknown>) : {};
}

function plural(count: number, noun: string): string {
    return `${count} ${noun}${count === 1 ? "" : "s"}`;
}

const MAX_STATUS_REJECT_ERROR_CHARS = 160;

function formatRustStatusText(
    value: Record<string, unknown>,
    unserved: UnservedAddresses | undefined,
    isNamedDaemon: boolean | undefined,
): string {
    const usage = statusUsage(value);
    const tokens = statusInputTokens(value);
    const limit = typeof usage.context_limit_tokens === "number" ? usage.context_limit_tokens : 0;
    const coverage = value.coverage_ordinal == null ? "none" : String(value.coverage_ordinal);
    const boundary = value.boundary_present === true ? "present" : "absent";
    const history_segments = statusCount(value, "history_segment_count");
    const pendingDrops = statusCount(value, "pending_drop_count");
    const tags = statusCount(value, "tag_count");
    const pendingM1 =
        value.pending_m1_delta === true
            ? `pending${typeof value.pending_m1_age_ms === "number" ? ` (${Math.round(value.pending_m1_age_ms / 1000)}s)` : ""}`
            : "none";
    const wrapup =
        value.wrapup_active === true
            ? `running (${plural(statusCount(value, "wrapup_rounds"), "round")} complete)`
            : "idle";
    const history_summarizer = statusObject(value, "history_summarizer");
    const publishFailures = statusCount(history_summarizer, "consecutive_publish_failures");
    const publishHealth =
        history_summarizer.publish_health_degraded === true
            ? `degraded (${publishFailures} consecutive publish failures)`
            : `ok (${plural(publishFailures, "consecutive publish failure")})`;
    const notice = summarizerNotice(
        history_summarizer,
        "OpenCode",
        undefined,
        unserved,
        isNamedDaemon,
    );
    const passTrace = statusObject(value, "pass_trace");
    const rejectError =
        typeof passTrace.last_reject_error === "string" && passTrace.last_reject_error !== ""
            ? `; last reject: ${passTrace.last_reject_error.slice(0, MAX_STATUS_REJECT_ERROR_CHARS)}`
            : "";
    const lines = [
        "### Module Cache",
        `- Usage: ${tokens.toLocaleString()}${limit > 0 ? ` / ${limit.toLocaleString()} tokens` : " tokens"}`,
        `- Boundary: ${boundary}`,
        `- Coverage ordinal: ${coverage}`,
        `- HistorySegments: ${history_segments}`,
        `- Pending: ${plural(pendingDrops, "drop")}, ${plural(tags, "tag")}, m1 delta ${pendingM1}`,
        `- Wrapup: ${wrapup}`,
        notice === undefined
            ? `- HistorySummarizer publish health: ${publishHealth}`
            : `- ⚠ HistorySummarizer: ${notice.text}`,
        `- AWS credentials: ${formatAwsCredentialsHealth(awsCredentialsHealth(value.aws_credentials))}`,
    ];
    const searchAdmission = formatSearchAdmission(value.search_admission);
    if (searchAdmission !== null) {
        lines.push(`- Search admission: ${searchAdmission}`);
    }
    if (value.pass_trace && typeof value.pass_trace === "object") {
        lines.push(
            `- Passes: ${statusCount(passTrace, "receive_count")} received, ${statusCount(passTrace, "reject_count")} rejected${rejectError}`,
        );
    }
    if (typeof value.summary === "string" && value.summary.trim() !== "") {
        lines.push(`- Daemon: ${value.summary.trim()}`);
    }
    return lines.join("\n");
}

/**
 * /eidnara-aug uses ContextResearcher to augment the user's prompt and sends the prompt as a user message, with the researcher's block, when it returns one, in a second, synthetic text part that the model receives and that the capture readers named at `sendUserPrompt` leave out of the user's text. The researcher takes its time, and capture can have been off when the prompt was typed, so the message keeps that time.
 */
async function executeAugmentation(
    deps: ReplyDeps & {
        researcherOffText: string;
        context_researcher?: {
            config: ContextResearcherConfig;
            projectPath: string;
            client: PluginContext["client"];
            language?: string;
        };
        /** Where it names none, no researcher runs: the block says that it holds the memory of the session's project. */
        namedProjectRoot?: (sessionId: string) => Promise<string | undefined>;
        sessionDirectory?: (sessionId: string) => string | false | undefined;
        /** Whether the host serves an editor by now, which puts an attachment into the arguments. */
        servesEditor?: () => boolean;
    },
    sessionId: string,
    userPrompt: string,
    promptContext: NotificationParams,
): Promise<never> {
    const typedAt = Date.now();
    const target = { command: "eidnara-aug", sessionId };
    if (!deps.context_researcher?.config) {
        reply(deps, target, `## /eidnara-aug: Off\n\n${deps.researcherOffText}`);
    }

    const prompt = userPrompt.trim();
    if (prompt.length === 0) {
        reply(
            deps,
            target,
            "## /eidnara-aug: No Prompt\n\nUsage: `/eidnara-aug <your prompt>`\n\nProvide a prompt to augment with project memory context.",
        );
    }

    const wait = beginAugmentationWait(sessionId, () =>
        announce(deps, sessionId, "/eidnara-aug", "Preparing augmentation…"),
    );

    sessionLog(sessionId, "/eidnara-aug: running context_researcher");
    // A lookup that failed must not keep the wait from its end.
    const root = await deps.namedProjectRoot?.(sessionId).catch(() => undefined);
    if (!root) sessionLog(sessionId, "/eidnara-aug: OpenCode named no directory for it");
    const context_researcherResult = await runContextResearcher({
        client: deps.context_researcher.client,
        sessionId,
        projectPath: deps.context_researcher.projectPath,
        sessionDirectory: root ? deps.sessionDirectory?.(sessionId) || root : null,
        userMessage: prompt,
        config: deps.context_researcher.config,
        language: deps.context_researcher.language,
        signal: wait.signal,
    }).finally(() => wait.end());
    if (wait.signal.aborted) {
        sessionLog(sessionId, "/eidnara-aug: cancelled, prompt not sent");
        const text = `## /eidnara-aug: Cancelled\n\nYour prompt was not sent. This is what you typed:\n\n${prompt}`;
        reply(deps, target, text, "text", { text: prompt, notice: undefined });
    }

    const augmentation =
        context_researcherResult.kind === "found"
            ? augmentationBlock(context_researcherResult.text)
            : undefined;
    if (context_researcherResult.kind === "found") {
        sessionLog(
            sessionId,
            `/eidnara-aug: context_researcher returned ${context_researcherResult.text.length} chars`,
        );
    } else {
        sessionLog(
            sessionId,
            "/eidnara-aug: context_researcher returned no result, sending prompt as-is",
        );
    }

    try {
        // The replacement turn keeps the agent, model, and variant the intercepted command carried; a bare text prompt would run under the session default.
        await sendUserPrompt(
            deps.context_researcher.client,
            sessionId,
            prompt,
            promptContext,
            augmentation,
            { [TYPED_AT]: typedAt, ...(deps.servesEditor?.() ? editorPromptMark(prompt) : {}) },
        );
    } catch (error) {
        const reason = error instanceof Error ? error.message : String(error);
        sessionLog(sessionId, `/eidnara-aug: failed to send augmented prompt: ${reason}`);
        // Only a refusal says that the prompt was not taken. After any other error the turn can be under
        // way, and a second send would run it twice.
        const refused = error instanceof PromptRefusedError;
        const text = refused
            ? `## /eidnara-aug: Failed\n\nThe augmented prompt was not sent to the session: ${reason}\n\nYour original prompt was not sent either. Send it again, with or without /eidnara-aug:\n\n${prompt}`
            : `## /eidnara-aug: Delivery unconfirmed\n\nOpenCode did not confirm the augmented prompt: ${reason}\n\nIt can be in this session all the same, now or in a moment. This is what you typed:\n\n${prompt}`;
        const notice = refused
            ? "A prompt typed with /eidnara-aug was not sent. If it was yours, it is in your terminal's prompt history. Send it again from there."
            : "OpenCode did not confirm a prompt typed with /eidnara-aug. If it was yours, look at its session first, since it can be there all the same. It is in your terminal's prompt history too.";
        // The typed prompt stands in no message of the session, so the reply gives it back whole.
        reply(deps, target, text, "text", { text: prompt, notice });
    }

    // Behind the send, which has words of its own where it fails.
    if (context_researcherResult.kind === "failed")
        announce(
            deps,
            sessionId,
            "/eidnara-aug",
            "context_researcher gave no answer, so your prompt went out without anything from it. Eidnara's log has the reason.",
            "warning",
        );
    // An earlier reply that still waits would tell the user to send again what has gone out now.
    dropGivenBackPrompt(target.command, sessionId, prompt);
    throwSentinel(target.command);
}

/** OpenCode's command path has no dialog, so the confirmation is the reply itself: the user re-issues the command with the confirm flag. */
export const MEMORY_MARK_ACTOR = "user:opencode";

/** Behind a bare `--`, `opencode run` takes no word for an option of its own. */
const RUN_FORM = `opencode run --command ${MEMORY_MARK_COMMAND} --`;
/** Words that a POSIX shell and zsh pass through unquoted. zsh replaces a word that begins with `=`. */
const SHELL_WORD = /^(?!=)[\w@%+=:,./-]+$/;

/** The `opencode run` command must parse to the same mark as the flagged command. */
function withRunForm(answer: string): string {
    return answer.replace(/^\/\S+ (?:.* )?--.*$/gm, (line) => {
        const [, ...words] = line.split(" ");
        const quoted = words.map((word) => (SHELL_WORD.test(word) ? word : shellQuote(word)));
        return `${line}\nOr, from a shell in this project's directory:\n${RUN_FORM} ${quoted.join(" ")}`;
    });
}

/** Whether the marked memory is among what the session goes on with, nobody looks up. */
export const BLOCK_STAYS =
    "Eidnara cannot take in more of this session, so the agent goes on with what it was given before, this memory too if it was among that. A new session is without it.";

/** A failed session lookup pins the launch directory as the root, which can be another project. */
const NO_PROJECT: MemoryList = {
    title: MEMORY_LIST_UNAVAILABLE_TITLE,
    text: "OpenCode did not say for certain which project this session belongs to. Nothing was read or written. Start OpenCode again, open this session and run the command again.",
};

async function executeMemoryMark(
    deps: {
        kernelClient?: KernelClientResolver;
        memoryOffSources?: readonly MemoryOffSource[];
        isSessionDeleted?: (sessionId: string) => boolean;
        namedProjectRoot?: (sessionId: string) => Promise<string | undefined>;
        keepsOldBlock?: (sessionId: string) => boolean;
    },
    sessionId: string,
    rawArguments: string,
    /** Ends when the session is deleted. */
    signal: AbortSignal,
): Promise<string> {
    // A line of the show form with its one id is answered ahead of this.
    const show = parseMemoryShowArgs(rawArguments);
    const parsed = show?.ok === false ? show : parseMemoryMarkArgs(rawArguments);
    if (!parsed.ok) {
        const answer = formatMemoryMarkUsage(parsed);
        // The answer to a named file's id has no usage: no form of a mark takes such an id.
        if (!parsed.message.includes(MEMORY_MARK_USAGE)) return answer;
        return `${answer}\nFrom a shell in the project's directory: ${RUN_FORM} <mark> <object_id> ${MEMORY_MARK_CONFIRM_FLAG}`;
    }
    if (!deps.kernelClient) {
        const state = { kind: "disabled", sources: deps.memoryOffSources } as const;
        return formatMemoryMarkOutcome({ kind: "refused", step: "preview", state }, parsed.args);
    }
    const projectRoot = await deps.namedProjectRoot?.(sessionId);
    const isSessionDeleted = () => signal.aborted || deps.isSessionDeleted?.(sessionId) === true;
    if (isSessionDeleted()) throwSentinel(MEMORY_MARK_COMMAND);
    if (projectRoot === undefined) return memoryListReply(NO_PROJECT);
    const client = deps.kernelClient({ sessionId, projectRoot });
    const outcome = await runMemoryMarkCommand({
        client,
        operationId: memoryMarkOperationId(sessionId, parsed.args),
        repeats: true,
        actor: MEMORY_MARK_ACTOR,
        args: parsed.args,
        readListed: () => listedMemory(client, parsed.args.objectId, signal),
        readReach: () => projectMemoryReach(client, parsed.args.objectId, signal),
        isCancelled: isSessionDeleted,
        signal,
    });
    // A mark changes what the status counts, also one whose outcome is not known.
    clearSessionPollCaches(sessionId);
    const answered = await memoryMarkAnswer({ client, outcome, args: parsed.args, signal });
    // A session deleted mid-command gets no notification, which would recreate daemon state for it.
    if (isSessionDeleted()) throwSentinel(MEMORY_MARK_COMMAND);
    // Whoever marks it once more, since the agent still goes by it, reads why.
    const isMarked = outcome.kind === "applied" || outcome.kind === "unchanged";
    const text =
        isMarked && deps.keepsOldBlock?.(sessionId)
            ? `${answered.text}\n\n${BLOCK_STAYS}`
            : answered.text;
    // `opencode run` begins a session of its own, where the line would be a new mark and not settle the one that is open.
    return "open" in outcome ? text : withRunForm(text);
}

function memoryListReply({ title, text }: MemoryList): string {
    return `## ${title}\n\n${text}`;
}

/** A page of the list, or for an `objectId` what is known of that one memory. */
async function executeMemoryList(
    deps: CommandHandlerDeps,
    sessionId: string,
    request: MemoryListRequest | { objectId: string },
    signal: AbortSignal,
): Promise<MemoryList> {
    if (!deps.kernelClient) {
        const text = renderToolStateText({ kind: "disabled", sources: deps.memoryOffSources });
        return { title: MEMORY_LIST_UNAVAILABLE_TITLE, text };
    }
    const projectRoot = await deps.namedProjectRoot?.(sessionId);
    const isSessionDeleted = () => signal.aborted || deps.isSessionDeleted?.(sessionId) === true;
    if (isSessionDeleted()) throwSentinel(MEMORY_MARK_COMMAND);
    if (projectRoot === undefined) return NO_PROJECT;
    if ("objectId" in request) {
        const client = deps.kernelClient({ sessionId, projectRoot });
        const { objectId } = request;
        const said = await renderMemoryShow(client, projectRoot, objectId, signal, deps.autoInject);
        return said === undefined || isSessionDeleted() ? throwSentinel(MEMORY_MARK_COMMAND) : said;
    }
    const isSubagent = await deps.isSubagentSession(sessionId);
    // As the status asks it, a subagent's session aside.
    const offers = isSubagent ? undefined : deps.offersCapture?.(sessionId);
    const list = await renderMemoryList({
        client: deps.kernelClient({ sessionId, projectRoot }),
        projectRoot,
        directory: deps.sessionDirectory?.(sessionId) || undefined,
        request,
        memoryNotice: offers === false ? undefined : deps.memoryNotice,
        offersCapture: offers,
        readStatus: async () => {
            const method = "session.status";
            const body = { method, session_id: sessionId };
            const timeoutMs = FLUSH_STATUS_TIMEOUT_MS;
            const call = { sessionId, projectRoot, method, body, timeoutMs, signal } as const;
            return moduleResponseValue(await deps.moduleClient.call(call));
        },
        autoInject: deps.autoInject,
        signal,
    });
    if (list === undefined || isSessionDeleted()) throwSentinel(MEMORY_MARK_COMMAND);
    const repeats = deps.rejectedRepeats?.(sessionId);
    if (repeats === undefined) return list;
    // It leads the page, since the list itself shows no rejected memory and a dialog can cut the end.
    const stated = [
        "You stated again in this session what you had taken out of memory, and that repeat was kept out:",
        ...repeats.map((id) => `- ${id}`),
        "To bring one back, if you have not yet, mark it stale and state the rule once more:",
        `/${MEMORY_MARK_COMMAND} mark_stale ID`,
    ];
    return { ...list, text: `${stated.join("\n")}\n\n${list.text}` };
}

interface CommandHandlerDeps extends ReplyDeps {
    /** Why compaction is off, or `undefined` while it is on. It is fixed at the start, and no command looks for it anew. */
    compactionOff?: string;
    /** Whether the host serves an editor by now, which puts an attachment into a command's arguments. */
    servesEditor?: () => boolean;
    foldAuthority?: PluginFoldAuthority;
    getLiveModelKey?: (sessionId: string) => string | undefined;
    /** This instance's model limits; without them the status names no window. */
    modelLimits?: ModelLimits;
    memoryNotice?: string;
    /** What the status of the session says while capture is off, where the file of its project alone turned it off. */
    projectCaptureOff?: (sessionId: string) => string | undefined;
    /** That memory is off by the files of the session. An `unread` one is told in the toast of a daemon that is not up too. */
    memoryOff?: (sessionId: string) => ReturnType<typeof sessionMemoryOff>;
    /** The `memory.auto_inject.enabled` that this instance loaded. */
    autoInject?: boolean;
    /** What a notice said of the session's requests, as long as it holds. */
    standingNotice?: (sessionId: string) => string | undefined;
    /** Whether the session's requests are refused and go out with the block of memories that was served last. */
    keepsOldBlock?: (sessionId: string) => boolean;
    /** Whether this instance hands in what is said in the session, its subagents aside. */
    offersCapture?: (sessionId: string) => boolean;
    /** The rejected memories whose rules the session's user stated again. */
    rejectedRepeats?: (sessionId: string) => readonly string[] | undefined;
    /** How many of the session's typed lines were passed over since no listing names their command. */
    unreadCommandLines?: (sessionId: string) => number | undefined;
    /** The `session.wrapup` request carries no subagent flag, so the handler gates `/eidnara-wrapup` on this predicate. */
    isSubagentSession: (sessionId: string) => boolean | Promise<boolean>;
    /** Prevents a command whose route lookup lost to session deletion from recreating daemon state. */
    isSessionDeleted?: (sessionId: string) => boolean;
    /** Behind the user's word that a session which this instance saw deleted is back: lets go of that deletion here, or
     * holds the session where its deletion is noted and not confirmed, which `heldNotice` then tells. */
    comesBack?: (sessionId: string) => Promise<void>;
    /** Hands in again what the session holds of the last 48 hours, as `ReturnedInput.offerAgain` says. */
    offerAgain?: (sessionId: string) => Promise<number | undefined>;
    /** The folders beside `projectRoot` that a delete of the session goes to. */
    otherRoots?: (sessionId: string, projectRoot: string) => string[];
    /** What each command says in a session of which nothing goes to the daemon yet. */
    heldNotice?: (sessionId: string) => string | undefined;
    /** Ended by the owner of the session's routes, so that a memory command under way opens none again. */
    lifetimes?: CommandLifetimes;
    onFlush?: (sessionId: string) => void;
    /** Whether the provider refused a request of the session as too long and has answered none since. */
    refusedForLength?: (sessionId: string) => boolean;
    /** What the daemon does not call for this instance's sessions, by its answer to their latest route. */
    unservedAddresses?: () => UnservedAddresses | undefined;
    /** Whether `host.connection_file` names the daemon, which `eidnara daemon stop` does not end then. */
    isNamedDaemon?: () => boolean;
    /** Whether the daemon can make no summary for this instance's sessions. */
    foldsNothing?: (sessionId: string) => boolean;
    /** Takes the words typed behind the name of a command that runs in a subagent, whose message cannot carry them. */
    offerCommandLine?: (sessionId: string, words: string) => void;
    moduleClient: RustModeModuleClient;
    /** Resolves the kernel client `/eidnara-memory-mark` previews and commits through; the command answers `disabled` when absent. */
    kernelClient?: KernelClientResolver;
    memoryOffSources?: readonly MemoryOffSource[];
    /** The daemon keys session state by `(session, project_root)`; commands route by the same root as the transform of the session. */
    resolveProjectRoot?: (sessionId: string) => Promise<string> | string;
    /** The root for a call. It throws where the session has none yet, so that a command fails as its call would. */
    answeredRoot?: (sessionId: string) => string;
    /** The same root, where OpenCode itself named the session's directory and it is no fallback. */
    namedProjectRoot?: (sessionId: string) => Promise<string | undefined>;
    /** The session's directory, once one of the two has resolved. It can lie below that root. */
    sessionDirectory?: (sessionId: string) => string | false | undefined;
    /** What `/eidnara-aug` says where `context_researcher` is absent. */
    researcherOffText: string;
    context_researcher?: {
        config: ContextResearcherConfig;
        projectPath: string;
        client: PluginContext["client"];
        language?: string;
    };
}

export function createEidnaraCommandHandler(deps: CommandHandlerDeps) {
    const lifetimes = deps.lifetimes ?? createCommandLifetimes();
    /** The sessions that this instance let go of for a line, until one comes as far as the daemon's word. */
    const letGo = new Set<string>();

    const isStatusCommand = (command: string): boolean => command === "eidnara-status";
    const isFlushCommand = (command: string): boolean => command === "eidnara-flush";
    const isRecompCommand = (command: string): boolean => command === "eidnara-recomp";
    const isWrapupCommand = (command: string): boolean => command === "eidnara-wrapup";
    const isAugCommand = (command: string): boolean => command === "eidnara-aug";
    const isMemoryMarkCommand = (command: string): boolean => command === MEMORY_MARK_COMMAND;
    const callRust = async (
        method: Parameters<RustModeModuleClient["call"]>[0]["method"],
        body: Record<string, unknown>,
        timeoutMs?: number,
        resolvedProjectRoot?: string,
    ): Promise<Record<string, unknown>> => {
        const sessionId = body.session_id as string;
        const projectRoot =
            resolvedProjectRoot ?? (await deps.resolveProjectRoot?.(sessionId)) ?? process.cwd();
        if (deps.isSessionDeleted?.(sessionId)) throw new SessionDeletedDuringCommandError();
        return moduleResponseValue(
            await deps.moduleClient.call({
                sessionId,
                projectRoot: deps.answeredRoot?.(sessionId) ?? projectRoot,
                method,
                body,
                ...(timeoutMs === undefined ? {} : { timeoutMs }),
            }),
        );
    };

    return {
        "command.execute.before": async (
            input: CommandExecuteInput,
            output: CommandExecuteOutput,
            params: NotificationParams,
        ): Promise<void> => {
            const isStatus = isStatusCommand(input.command);
            const isFlush = isFlushCommand(input.command);
            const isRecomp = isRecompCommand(input.command);
            const isWrapup = isWrapupCommand(input.command);
            const isAug = isAugCommand(input.command);
            const isMemoryMark = isMemoryMarkCommand(input.command);

            if (!isStatus && !isFlush && !isRecomp && !isWrapup && !isAug && !isMemoryMark) {
                // The parts hold the command's body, which the user did not type; capture reads
                // the mark for the message's text, or as nothing where the line cannot carry it.
                const words = markOpenCodeCommandParts(
                    input.command,
                    input.arguments,
                    output.parts ?? [],
                    deps.servesEditor?.(),
                );
                if (words !== undefined) deps.offerCommandLine?.(input.sessionID, words);
                return;
            }

            const sessionId = input.sessionID;
            const target = { command: input.command, sessionId };
            let result = "";
            let statusRead = false;

            const returned = isMemoryMark ? parseReturnedArgs(input.arguments) : undefined;
            if (returned?.ok && deps.isSessionDeleted?.(sessionId)) {
                letGo.add(sessionId);
                await deps.comesBack?.(sessionId);
            }

            const held = deps.heldNotice?.(sessionId);
            if (held) reply(deps, target, `## /${input.command}: Unavailable\n\n${held}`);

            if (isRecomp) reply(deps, target, `## Eidnara Recomp: Off\n\n${RECOMP_OFF}`);

            if (deps.compactionOff && (isFlush || isWrapup)) {
                const command = `/${input.command}`;
                reply(
                    deps,
                    target,
                    `## ${command}: Unavailable\n\nEidnara compaction is disabled (${deps.compactionOff}). ${command} manages compacted history and has no effect in this mode.`,
                );
            }

            if (isAug) {
                await executeAugmentation(deps, sessionId, input.arguments, params);
                return; // executeAugmentation throws sentinel internally
            }

            if (isMemoryMark) {
                const show = parseMemoryShowArgs(input.arguments);
                const listed = show?.ok ? show : parseMemoryListArgs(input.arguments);
                const drops = parseDropWaitingArgs(input.arguments);
                const answer = await lifetimes.run(sessionId, async (signal) => {
                    // The kernel's connection can answer where the question had none, and a guess lists or marks another memory.
                    await deps.namedProjectRoot?.(sessionId);
                    try {
                        deps.answeredRoot?.(sessionId);
                    } catch (error) {
                        const isStarting = answersLater(error) === "starting";
                        const state = isStarting ? "store_starting" : "daemon_absent";
                        const isRefused = unconfirmedDaemonOf(error) !== undefined;
                        const reason = isRefused ? "daemon_unconfirmed" : state;
                        return memoryListReply(unreadList(unavailable(reason)));
                    }
                    if (listed) {
                        return memoryListReply(
                            await executeMemoryList(deps, sessionId, listed, signal),
                        );
                    }
                    const isCancelled = () =>
                        signal.aborted || deps.isSessionDeleted?.(sessionId) === true;
                    if (returned) {
                        if (!returned.ok) return formatMemoryMarkUsage(returned);
                        const method = "memory.capture.return";
                        const project = await deps.namedProjectRoot?.(sessionId);
                        if (project === undefined) return memoryListReply(NO_PROJECT);
                        const body = { method, session_id: sessionId };
                        const { moduleClient } = deps;
                        const back = await takeSessionBack({
                            harness: "OpenCode",
                            sessionId,
                            projectRoot: project,
                            otherRoots: deps.otherRoots?.(sessionId, project),
                            person: moduleClient.personOf?.(sessionId, project)?.name,
                            wasHeldHere: letGo.delete(sessionId),
                            call: async (root) => {
                                if (root === project)
                                    return callRust(method, body, undefined, project);
                                try {
                                    return moduleResponseValue(
                                        await moduleClient.call({
                                            sessionId,
                                            projectRoot: root,
                                            method,
                                            body,
                                        }),
                                    );
                                } finally {
                                    // The daemon goes by the routes that a session has, and this one is none of its own.
                                    await moduleClient
                                        .forgetRoute?.(sessionId, root)
                                        .catch(() => {});
                                }
                            },
                            offerAgain: async () => deps.offerAgain?.(sessionId),
                            isCancelled,
                        });
                        return back?.text ?? throwSentinel(input.command);
                    }
                    if (!drops) return executeMemoryMark(deps, sessionId, input.arguments, signal);
                    if (!drops.ok) return formatMemoryMarkUsage(drops);
                    const method = "memory.capture.drop";
                    const project = await deps.namedProjectRoot?.(sessionId);
                    const dropped = await dropWaitingMessages({
                        args: drops.args,
                        project,
                        harness: "OpenCode",
                        call: (body) =>
                            callRust(
                                method,
                                { method, session_id: sessionId, ...body },
                                undefined,
                                project,
                            ),
                        isCancelled,
                    });
                    return dropped?.text ?? throwSentinel(input.command);
                });
                reply(deps, target, answer, "text");
            }

            if (isFlush) {
                // Read ahead of the flush, which names nothing that waits; a failed read is said so.
                let status: Record<string, unknown> | undefined;
                try {
                    status = await callRust(
                        "session.status",
                        { method: "session.status", session_id: sessionId },
                        FLUSH_STATUS_TIMEOUT_MS,
                    );
                } catch (error) {
                    rethrowDeletedCommand(error, input.command);
                }
                try {
                    const value = await callRust("session.flush", {
                        method: "session.flush",
                        session_id: sessionId,
                    });
                    const { waited, text } = flushAnswer(value, status);
                    result = `## Eidnara Flush: ${waited ? "Done" : "Nothing Pending"}\n\n${text}`;
                } catch (error) {
                    rethrowDeletedCommand(error, input.command);
                    result = `## Eidnara Flush: Failed\n\nError: Failed to flush context operations. ${error instanceof Error ? error.message : String(error)}`;
                }
                if (deps.refusedForLength?.(sessionId)) {
                    const outage = summaryOutage(status);
                    result +=
                        deps.foldsNothing?.(sessionId) || outage === "key_refused"
                            ? '\n\nThe model refused a recent request as too long, and Eidnara can make no summary in this session. Type /compact, and OpenCode makes one, in place of any that Eidnara made. Your message is still in the session: send a short one behind that, such as "go on".'
                            : outage === "no_answer"
                              ? '\n\nThe model refused a recent request as too long, and the last try to summarize gave no answer from its provider. Send a short message, such as "go on", once the provider answers again. Or try /compact: where it succeeds, OpenCode\'s own summary takes the place of those that Eidnara made of this session.'
                              : '\n\nThe model refused a recent request as too long. Your message is still in the session, so send a short one, such as "go on": Eidnara tries to make room ahead of it. If that is refused as well, send another. If none helps, /eidnara-status says whether summaries fail here, and why.';
                }
                deps.onFlush?.(sessionId);
            }

            if (isStatus) {
                let rustStatus: Record<string, unknown> | undefined;
                let statusError: string | undefined;
                const projectRoot = (await deps.resolveProjectRoot?.(sessionId)) ?? process.cwd();
                try {
                    rustStatus = await callRust(
                        "session.status",
                        {
                            method: "session.status",
                            session_id: sessionId,
                            looks: true,
                        },
                        statusTimeoutMs(deps.moduleClient, sessionId),
                        projectRoot,
                    );
                } catch (error) {
                    rethrowDeletedCommand(error, input.command);
                    sessionLog(sessionId, "rust session.status failed:", error);
                    // With no dialog named it is a toast, unless toasts are off, and leaves the keys to a user who types on.
                    if (isStatusNotUp(deps.moduleClient, sessionId, error)) {
                        const staysOff = deps.memoryOff?.(sessionId).unread ? STAYS_OFF_STATUS : "";
                        reply(deps, { ...target, isPassing: true }, NOT_UP_STATUS + staysOff);
                    }
                    statusError = error instanceof Error ? error.message : String(error);
                }
                statusRead = rustStatus !== undefined;
                const queue = statusRead ? await deps.moduleClient.captureQueue?.() : undefined;
                const liveModelKey = deps.getLiveModelKey?.(sessionId);
                const modelSlash = liveModelKey?.indexOf("/") ?? -1;
                const liveModel =
                    liveModelKey && modelSlash > 0
                        ? {
                              providerID: liveModelKey.slice(0, modelSlash),
                              modelID: liveModelKey.slice(modelSlash + 1),
                          }
                        : undefined;
                const windowGeometry = resolveContextWindowGeometry(
                    liveModel?.providerID,
                    liveModel?.modelID,
                    deps.modelLimits,
                );
                const statedWindow = getSdkWindowUnderFloor(deps.modelLimits, liveModel);
                const rustTailHygiene = rustStatus?.tail_hygiene;
                const tailHygiene = resolveTailHygieneStatus(
                    rustTailHygiene && typeof rustTailHygiene === "object"
                        ? (rustTailHygiene as WireTailHygieneBaseline)
                        : undefined,
                );
                const lines = [rustStatus ? "## Eidnara Status" : "## Eidnara Status: Unavailable"];
                if (deps.compactionOff) {
                    lines.push(
                        "",
                        editsAloneText(deps.foldAuthority, "OpenCode", rustStatus?.summary) ??
                            `**Compaction:** disabled at plugin startup (${deps.compactionOff}) — the Fold Authority section shows the authority the daemon applies.`,
                    );
                }
                if (rustStatus) {
                    const unserved = deps.unservedAddresses?.();
                    lines.push(
                        "",
                        formatRustStatusText(rustStatus, unserved, deps.isNamedDaemon?.()),
                    );
                    if (deps.foldAuthority) {
                        lines.push(
                            "",
                            ...formatFoldAuthorityLines(
                                withDiskAuthority(
                                    foldAuthorityStatus(deps.foldAuthority, rustStatus.summary),
                                    deps.foldAuthority,
                                ),
                                { markdown: true },
                            ),
                        );
                    }
                    if (windowGeometry) {
                        lines.push(
                            `- ${formatWindowDerivationLine(statusInputTokens(rustStatus), windowGeometry)}`,
                        );
                    }
                    if (statedWindow !== undefined) lines.push(`- ${noWindowLine(statedWindow)}`);
                    const timing = formatCompactionTimingLines(
                        summarizeCompactionTiming(sessionId, projectRoot, rustStatus),
                    );
                    if (timing.length > 0) lines.push("", ...timing);
                } else {
                    lines.push(
                        "",
                        `Session status is unavailable: ${statusError ?? "no response"}`,
                    );
                }
                if (tailHygiene !== undefined) {
                    lines.push(
                        "",
                        "### Tail Hygiene",
                        `- Reclaimable / eligible: ${formatTailHygiene(tailHygiene)}`,
                        "- Reasoning is excluded from both terms.",
                    );
                }
                const named = await deps.namedProjectRoot?.(sessionId);
                const person = deps.moduleClient.personOf?.(sessionId, projectRoot);
                // As the memory commands do, which refuse a session whose directory OpenCode did not name.
                const client = named
                    ? deps.kernelClient?.({ sessionId, projectRoot: named })
                    : undefined;
                const changed = newNameLine(person);
                lines.push("", sessionNameLines(person, client) + changed);
                const folder = deps.sessionDirectory?.(sessionId) || undefined;
                lines.push("", ...statusProjectLines(projectRoot, undefined, folder));
                const isSubagent = await deps.isSubagentSession(sessionId);
                const offers = isSubagent ? undefined : deps.offersCapture?.(sessionId);
                // What is said in a subagent's session is never taken, whatever a file says.
                const projectOff = isSubagent ? undefined : deps.projectCaptureOff?.(sessionId);
                const isRootKnown = named === projectRoot;
                const counted = statusOfRoot(rustStatus, isRootKnown);
                const noFold =
                    isSubagent || Boolean(deps.compactionOff) || deps.foldsNothing?.(sessionId);
                const { unread, written } = deps.memoryOff?.(sessionId) ?? {};
                const memory = [
                    unread ?? memoryOffBeside(rustStatus, written, projectOff),
                    deps.standingNotice?.(sessionId),
                    captureStatusText(rustStatus, offers === true, !person && !changed),
                    unreadCommandLinesText(deps.unreadCommandLines?.(sessionId)),
                    memoryStatusText(counted, deps.memoryNotice, projectOff, offers, noFold, queue),
                ].filter((text) => text !== undefined);
                if (memory.length > 0) lines.push("", `**Memory:** ${memory.join(" ")}`);
                const usage = modelUsageLines(rustStatus, isRootKnown);
                if (usage.length > 0) lines.push("", ...usage);
                const combinedStatus = lines.join("\n");
                result += result ? `\n\n${combinedStatus}` : combinedStatus;
            }

            if (isWrapup) {
                const parsed = parseWrapupArgs(input.arguments);
                if (await deps.isSubagentSession(sessionId)) {
                    result =
                        "## Eidnara Wrapup: Skipped\n\n/eidnara-wrapup is only available in primary sessions.";
                } else if (!parsed.ok) {
                    result = `## Eidnara Wrapup: Invalid Arguments\n\n${parsed.message}`;
                } else {
                    const keep = parsed.messagesToKeep;
                    const projectRoot =
                        (await deps.resolveProjectRoot?.(sessionId)) ?? process.cwd();
                    if (deps.isSessionDeleted?.(sessionId)) throwSentinel(input.command);
                    announce(deps, sessionId, "Eidnara Wrapup", "Starting wrapup…");
                    try {
                        const value = await callRust(
                            "session.wrapup",
                            {
                                method: "session.wrapup",
                                session_id: sessionId,
                                keep,
                                command_id: rustCommandId("wrapup"),
                            },
                            MAX_WRAPUP_REQUEST_BUDGET_MS,
                            projectRoot,
                        );
                        result = formatWrapupMessage(value);
                    } catch (error) {
                        rethrowDeletedCommand(error, input.command);
                        result = `## Eidnara Wrapup: Failed\n\n${error instanceof Error ? error.message : String(error)}`;
                    }
                }
            }

            sessionLog(sessionId, `command ${input.command} handled via command.execute.before`);
            // The status dialog reads the status anew and shows no failure, so a status that could not be read
            // goes out as the text.
            if (isStatus) reply(deps, target, result, statusRead ? "status" : "text");
            reply(deps, target, result, isFlush ? "text" : undefined);
        },
    };
}
