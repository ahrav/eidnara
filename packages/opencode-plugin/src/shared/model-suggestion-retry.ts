import type { createOpencodeClient } from "@opencode-ai/sdk";

import { detectOverflow, extractErrorMessage } from "../features/context/overflow-detection";
import { log } from "./logger";
import { parseProviderModel } from "./resolve-fallbacks";

type Client = ReturnType<typeof createOpencodeClient>;

/**
 * The 3-second limit prevents a wedged abort endpoint from masking the original timeout or abort error. */
const ABORT_CALL_TIMEOUT_MS = 3000;

const DEFAULT_TIMEOUT_MS = 300_000;
const EXTERNAL_ABORT_MESSAGE = "prompt aborted by external signal";
const TIMEOUT_MESSAGE_PATTERN = /^(?:prompt|output) timed out after \d+ms$/;

export type PromptBody = {
    model?: { providerID: string; modelID: string };
    [key: string]: unknown;
};

export type PromptArgs = {
    path: { id: string };
    body: PromptBody;
    signal?: AbortSignal;
    [key: string]: unknown;
};

/**
 * A prompt facade may mutate nested request data such as `body.parts` before rejecting.
 * `structuredClone` gives each attempt its own copy of the whole JSON-compatible body.
 */
function cloneBody(body: PromptBody): PromptBody {
    return structuredClone(body);
}

function copyPromptArgs(args: PromptArgs, body: PromptBody): PromptArgs {
    return { ...args, body: cloneBody(body) };
}

/**
 * `PromptArgs.signal` is the SDK's own cancellation field, so a caller may supply it there instead of in options.
 */
function composeSignals(
    primary: AbortSignal | undefined,
    secondary: AbortSignal | undefined,
): AbortSignal | undefined {
    if (!primary) return secondary;
    if (!secondary || primary === secondary) return primary;
    return AbortSignal.any([primary, secondary]);
}

export interface PromptAttemptInfo {
    /** `label` identifies the model in logs as `primary` or `provider/model`. */
    label: string;
    /** Zero-based attempt index: 0 is primary, 1+ are fallback models. */
    attemptIndex: number;
    /** `isFallback` is true for configured fallbacks and false for the primary attempt. */
    isFallback: boolean;
    /** `totalAttempts` includes the primary and every configured fallback. */
    totalAttempts: number;
    /** `model` overrides the model for this attempt when supplied. */
    model?: { providerID: string; modelID: string };
}

export interface PromptRetryOptions {
    /** `timeoutMs` applies separately to each attempt's prompt phase and fetch-and-validate phase. 0 sets no limit, as in Pi's runner. */
    timeoutMs?: number;
    /**
     * External abort signal cancels the in-flight prompt and the fetch-and-validate phase;
     * `fetchOutput` receives a linked signal in `args.signal`.
     * A signal supplied in `PromptArgs.signal` also cancels both phases; either signal cancels when both are present.
     */
    signal?: AbortSignal;
    /**
     * `fallbackModels` lists alternates to try after the primary attempt fails.
     * Empty or undefined `fallbackModels` disables fallback iteration.
     *
     * Fallback policy:
     * No model that an error suggests is asked: `/eidnara-aug` says that what the user types goes to the models named here.
     * Abort, timeout, and context-overflow errors stop fallback iteration.
     */
    fallbackModels?: readonly string[];
    /**
     * `callContext` identifies the call site in structured logs.
     * Structured logs use `callContext` to correlate fallback attempts with a call site.
     * `callContext` defaults to `subagent`.
     */
    callContext?: string;
}

export interface ValidatedPromptRetryOptions<TOutput, TValidated> extends PromptRetryOptions {
    /**
     * OpenCode exposes results through session messages.
     * Each caller validates a different output shape.
     * `args.signal` aborts when the attempt's deadline passes or the external signal fires.
     */
    fetchOutput: (args: PromptArgs, attempt: PromptAttemptInfo) => Promise<TOutput>;
    /** Gives the id of the session that one fallback prompts in place of `args.path.id`, which every attempt prompts without it. */
    openFallbackSession?: () => Promise<string>;
    /**
     * A thrown validation error rejects the model output and advances to the next fallback.
     * Validation errors are never classified as transport failures, whatever their message says.
     */
    validateOutput: (
        output: TOutput,
        attempt: PromptAttemptInfo,
    ) => TValidated | Promise<TValidated>;
}

export interface ValidatedPromptRetryResult<TOutput, TValidated> {
    output: TOutput;
    validated: TValidated;
    attempt: PromptAttemptInfo;
}

/** `OutputValidationError` prevents `isNonRetryable` from classifying validation errors by their messages. */
class OutputValidationError extends Error {
    constructor(cause: unknown) {
        super(extractErrorMessage(cause), { cause });
        this.name = "OutputValidationError";
    }
}

function unwrapValidationError(error: unknown): unknown {
    return error instanceof OutputValidationError ? error.cause : error;
}

// Without `throwOnError`, the SDK client resolves HTTP errors as `{ error }` instead of rejecting.
export function resolvedSdkError(result: unknown): unknown {
    if (result && typeof result === "object" && "error" in result) {
        return (result as { error?: unknown }).error;
    }
    return undefined;
}

type DeadlinePhase = "prompt" | "output";

/**
 * `Promise.race` returns when the attempt is cancelled, even if `run` ignores its signal.
 * `onCancel` releases remote work before the timeout or abort error is thrown; its failure must not mask that error.
 */
async function runWithDeadline<T>(
    run: (signal: AbortSignal) => Promise<T>,
    timeoutMs: number,
    signal: AbortSignal | undefined,
    phase: DeadlinePhase,
    onCancel?: () => Promise<void>,
): Promise<T> {
    if (signal?.aborted) {
        throw new Error(EXTERNAL_ABORT_MESSAGE);
    }
    const controller = new AbortController();
    const timer = timeoutMs > 0 ? setTimeout(() => controller.abort(), timeoutMs) : undefined;
    const onExternalAbort = () => controller.abort();
    signal?.addEventListener("abort", onExternalAbort);
    const cancelled = new Promise<never>((_resolve, reject) => {
        controller.signal.addEventListener("abort", () => reject(new Error("cancelled")), {
            once: true,
        });
    });

    try {
        return await Promise.race([run(controller.signal), cancelled]);
    } catch (error) {
        if (signal?.aborted) {
            await onCancel?.();
            throw new Error(EXTERNAL_ABORT_MESSAGE);
        }
        if (controller.signal.aborted) {
            await onCancel?.();
            throw new Error(`${phase} timed out after ${timeoutMs}ms`);
        }
        throw error;
    } finally {
        clearTimeout(timer);
        signal?.removeEventListener("abort", onExternalAbort);
    }
}

function promptWithTimeout(
    client: Client,
    args: PromptArgs,
    timeoutMs: number,
    signal?: AbortSignal,
): Promise<void> {
    return runWithDeadline(
        async (attemptSignal) => {
            const result = await client.session.prompt({
                ...args,
                signal: attemptSignal,
            } as Parameters<typeof client.session.prompt>[0]);
            const error = resolvedSdkError(result);
            if (error) throw error;
        },
        timeoutMs,
        signal,
        "prompt",
        () => abortChildRun(client, args),
    );
}

/**
 * The child session continues running after a prompt timeout or external abort.
 * An abort-session failure must not mask the original timeout or abort error.
 * OpenCode before 1.15.12 looks for the run in the directory that the query names, so the abort names the prompt's.
 */
async function abortChildRun(client: Client, { path, query }: PromptArgs): Promise<void> {
    let timer: ReturnType<typeof setTimeout> | undefined;
    try {
        // The 3-second cleanup timeout prevents cleanup from delaying the original timeout or abort error.
        const result = await Promise.race([
            client.session.abort({ path, query } as Parameters<Client["session"]["abort"]>[0]),
            new Promise<void>((resolve) => {
                timer = setTimeout(resolve, ABORT_CALL_TIMEOUT_MS);
            }),
        ]);
        // The non-throwing SDK mode resolves an HTTP failure as `{ error }`, leaving the child running.
        const error = resolvedSdkError(result);
        if (error) throw error;
    } catch (error) {
        log(`[model-retry] child session abort failed for ${path.id}: ${String(error)}`);
    } finally {
        clearTimeout(timer);
    }
}

function errorName(error: unknown): string | undefined {
    if (error instanceof Error) return error.name;
    if (error && typeof error === "object") {
        const name = (error as { name?: unknown }).name;
        if (typeof name === "string") return name;
    }
    return undefined;
}

function ownMessage(error: unknown): string | undefined {
    if (error instanceof Error) return error.message;
    if (error && typeof error === "object") {
        const message = (error as { message?: unknown }).message;
        if (typeof message === "string") return message;
    }
    return undefined;
}

/**
 * Abort, timeout, and context-overflow errors stop fallback iteration, whether they arrive as `Error` instances or as plain payloads.
 */
function isNonRetryable(error: unknown, externalSignal?: AbortSignal): boolean {
    if (externalSignal?.aborted) return true;
    if (error instanceof OutputValidationError) return false;

    if (errorName(error) === "AbortError") return true;
    const message = ownMessage(error);
    if (message !== undefined) {
        if (message === EXTERNAL_ABORT_MESSAGE) return true;
        if (TIMEOUT_MESSAGE_PATTERN.test(message)) return true;
    }

    if (detectOverflow(error).isOverflow) return true;

    return false;
}

/**
 * The kind of `error` alone. Its message can quote the prompt, which the user can still take back between two attempts.
 * Of a chain that failed, the researcher logs whole the error that it is thrown: the first model's where every model
 * failed in a way that is tried on, and a fallback's own where that one ends the chain, as a timeout or a context that
 * is too long does. Behind an abort that OpenCode recorded it logs words of its own. Every other error of the chain is
 * logged by its name alone, so where a later model answers, the reason of an earlier one's failure is not in the log.
 */
function shortErr(error: unknown): string {
    return errorName(unwrapValidationError(error)) ?? "an error";
}

interface FallbackRun<T> {
    args: PromptArgs;
    options: PromptRetryOptions;
    attempt: (attemptArgs: PromptArgs, info: PromptAttemptInfo) => Promise<T>;
    terminalError: "first" | "last";
    failureNoun: string;
}

interface PlannedFallback {
    label: string;
    model: { providerID: string; modelID: string };
}

/**
 * Deduplicating on the parsed pair bills each provider/model once per run and keeps `totalAttempts` honest.
 */
function planFallbacks(fallbacks: readonly string[], callContext: string): PlannedFallback[] {
    const seen = new Set<string>();
    const plan: PlannedFallback[] = [];
    for (const spec of fallbacks) {
        const parsed = parseProviderModel(spec);
        if (!parsed) {
            log(`[${callContext}] skipping invalid fallback spec: ${spec}`);
            continue;
        }
        const label = `${parsed.providerID}/${parsed.modelID}`;
        if (seen.has(label)) {
            log(`[${callContext}] skipping duplicate fallback spec: ${spec}`);
            continue;
        }
        seen.add(label);
        plan.push({ label, model: parsed });
    }
    return plan;
}

async function runWithFallbacks<T>(run: FallbackRun<T>): Promise<T> {
    const { args, options } = run;
    const callContext = options.callContext ?? "subagent";
    const fallbacks = planFallbacks(options.fallbackModels ?? [], callContext);
    // `baseBody` is never handed to the facade, so fallbacks inherit no request-body mutations.
    const baseBody = cloneBody(args.body);
    const baseArgs = copyPromptArgs(args, baseBody);
    const totalAttempts = fallbacks.length + 1;

    const primaryLabel =
        baseBody.model?.providerID && baseBody.model.modelID
            ? `${baseBody.model.providerID}/${baseBody.model.modelID}`
            : "primary";

    let firstError: unknown = null;
    let lastError: unknown = null;

    try {
        return await run.attempt(baseArgs, {
            label: primaryLabel,
            attemptIndex: 0,
            isFallback: false,
            totalAttempts,
            model: baseBody.model,
        });
    } catch (error) {
        firstError = error;
        lastError = error;
        if (isNonRetryable(error, options.signal) || fallbacks.length === 0) {
            throw unwrapValidationError(error);
        }

        log(
            `[${callContext}] primary (${primaryLabel}) ${run.failureNoun}: ${shortErr(error)}; trying ${fallbacks.length} fallback(s)`,
        );
    }

    for (let i = 0; i < fallbacks.length; i += 1) {
        const { label, model } = fallbacks[i];
        const attemptArgs = copyPromptArgs(baseArgs, { ...baseBody, model });

        try {
            const result = await run.attempt(attemptArgs, {
                label,
                attemptIndex: i + 1,
                isFallback: true,
                totalAttempts,
                model,
            });
            log(
                `[${callContext}] fallback succeeded with ${label} (attempt ${i + 2}/${totalAttempts})`,
            );
            return result;
        } catch (error) {
            lastError = error;
            if (isNonRetryable(error, options.signal)) throw unwrapValidationError(error);

            const remaining = fallbacks.length - i - 1;
            if (remaining > 0) {
                log(
                    `[${callContext}] ${label} ${run.failureNoun}: ${shortErr(error)}; ${remaining} fallback(s) left`,
                );
            }
        }
    }

    log(
        `[${callContext}] all models exhausted; tried: ${[primaryLabel, ...fallbacks.map((f) => f.label)].join(", ")}; original error: ${shortErr(firstError)}; last error: ${shortErr(lastError)}`,
    );
    const terminal = run.terminalError === "first" ? firstError : lastError;
    throw unwrapValidationError(terminal) ?? new Error("All fallback models failed");
}

/**
 * The function tries the resolved primary model before `options.fallbackModels`.
 * `isNonRetryable` errors stop fallback retries.
 *
 * When every model fails, the last attempt's error is thrown.
 */
export function promptSyncWithModelSuggestionRetry(
    client: Client,
    args: PromptArgs,
    options: PromptRetryOptions = {},
): Promise<void> {
    const timeoutMs = options.timeoutMs ?? DEFAULT_TIMEOUT_MS;
    const signal = composeSignals(options.signal, args.signal);
    return runWithFallbacks<void>({
        args,
        options: { ...options, signal },
        attempt: (attemptArgs) => promptWithTimeout(client, attemptArgs, timeoutMs, signal),
        terminalError: "last",
        failureNoun: "failed",
    });
}

/**
 * When every model fails, the primary attempt's error is thrown.
 */
export function promptSyncWithValidatedOutputRetry<TOutput, TValidated = TOutput>(
    client: Client,
    args: PromptArgs,
    options: ValidatedPromptRetryOptions<TOutput, TValidated>,
): Promise<ValidatedPromptRetryResult<TOutput, TValidated>> {
    const timeoutMs = options.timeoutMs ?? DEFAULT_TIMEOUT_MS;
    const signal = composeSignals(options.signal, args.signal);
    return runWithFallbacks<ValidatedPromptRetryResult<TOutput, TValidated>>({
        args,
        options: { ...options, signal },
        attempt: async (attemptArgs, info) => {
            if (info.isFallback && options.openFallbackSession)
                attemptArgs.path = { id: await options.openFallbackSession() };
            await promptWithTimeout(client, attemptArgs, timeoutMs, signal);
            return runWithDeadline(
                async (phaseSignal) => {
                    const output = await options.fetchOutput(
                        { ...attemptArgs, signal: phaseSignal },
                        info,
                    );
                    let validated: TValidated;
                    try {
                        validated = await options.validateOutput(output, info);
                    } catch (error) {
                        throw new OutputValidationError(error);
                    }
                    return { output, validated, attempt: info };
                },
                timeoutMs,
                signal,
                "output",
            );
        },
        terminalError: "first",
        failureNoun: "failed validation/prompt",
    });
}
