/**
 * OpenCode sessions resolve per-model limits only through OpenCode's SDK.
 *
 * Use `client.config.providers()` to resolve OpenCode session limits.
 * Avoid direct reads of `models.json`; a concurrent write can expose partial data.
 *
 * Layers:
 * Each plugin instance holds its own `ModelLimits`, since OpenCode answers by directory.
 * Warm its table once at startup from the SDK.
 * Seed the table from persisted values so restarts retain limits before SDK warming completes.
 *
 * A context window outside [16,000, 3,000,000] is ignored, in OpenCode's answer and in the saved file. A cap on
 * the prompt alone has a floor of its own, 1,024, and a row that has only such a cap counts too. A row whose window
 * is under the floor, and that has no such cap, gives no limit: it holds the figure for the notice, and is not saved.
 * Retry startup warming when OpenCode's provider service is unavailable.
 *
 * Pi resolves its limit through `ctx.getModel().contextWindow`, not `getSdkContextLimit()`.
 * `getSdkContextLimit()` returns `undefined` for Pi.
 */

import { createHash } from "node:crypto";
import {
    chmodSync,
    lstatSync,
    mkdirSync,
    readdirSync,
    renameSync,
    rmSync,
    writeFileSync,
} from "node:fs";
import { basename, dirname, join } from "node:path";
import type { ContextLimitProvenance } from "./context-limit-provenance";
import { getEidnaraStorageDir } from "./data-path";
import { getHarness } from "./harness";
import { modelRefLookupOrder } from "./harness-provider-map";
import { sessionLog } from "./logger";
import { readRegularFileSync } from "./regular-file";
import {
    deriveWindowGeometry,
    getWindowOverlay,
    isSaneLimit,
    isSanePromptCap,
    resolveWindowOverlayFacts,
    type WindowGeometryResult,
    windowUnderFloor,
} from "./window-geometry";
import { HOST_SDK_READ_TIMEOUT_MS, TimeoutError, withTimeout } from "./with-timeout";

interface OpencodeClientLike {
    config: {
        providers: (options?: { signal?: AbortSignal }) => Promise<{
            data?: { providers?: unknown };
        }>;
    };
}

type RefreshOutcome = "ok" | "failed" | "timed_out";

export type OutputReserveConfig = number | { default: number; [modelKey: string]: number };

export interface ModelLimit {
    context?: number;
    input?: number;
    output?: number;
}

interface CachedModelMetadata {
    /** Legacy resolved value, retained so pre-upgrade persisted caches remain readable. */
    limit?: number;
    /** Raw combined context window. Reservation is applied only when the value is read. */
    contextLimit?: number;
    /** Provider-enforced prompt cap. Undefined when only a combined context window is known. */
    inputLimit?: number;
    /** Maximum generated tokens advertised by the provider/model catalog. */
    outputLimit?: number;
    /** The context window that OpenCode states where it is under the floor. Such a row has no limit. */
    underFloor?: number;
    /** Provider metadata says the model accepts image input. Unknown is false. */
    vision?: boolean;
}

let outputReserveConfig: OutputReserveConfig | undefined;

/**
 * What OpenCode said of the models of one directory. A project's `opencode.json` can name models and
 * limits that no other directory has, and OpenCode runs one plugin instance for each directory, all in
 * one process. So each instance holds its own, and every reader is handed the one of its instance.
 */
export interface ModelLimits {
    /** The directory as OpenCode names it. Without one nothing is saved, and nothing saved is read. */
    readonly directory: string | undefined;
    /**
     * `client.config.providers()` fills it; `null` until that or the persisted seed did. The seed is not
     * read once it is filled. Pi leaves it `null` and resolves limits from `contextWindow`.
     */
    table: Map<string, CachedModelMetadata> | null;
    seedLoaded: boolean;
    /** A result whose request started before the last applied request is discarded. */
    refreshGeneration: number;
    appliedGeneration: number;
    authRewarmDone: boolean;
    authRewarmTimeouts: number;
    readonly readTimeoutMs: number;
    /** Runs once OpenCode's answer has replaced `table`, whichever read brought it. */
    onApplied?: () => void;
    /** Receives the providers of each answer with the number of its request, also of one that came too late for `table`. */
    onProviders?: (providers: readonly unknown[], request: number) => void;
    /** What OpenCode gives a whole request to each provider that the daemon calls in this instance's folder, read as a pass is
     * made and as a call for capture work is sent. */
    requestTimeouts?: () => Record<string, number> | undefined;
    /** The reads that OpenCode has not answered. A read is never called off, so one that hangs stays here. */
    openReads: number;
    /** When the last read went out, by `performance.now`. */
    lastReadAt: number;
}

/** So many reads can be open at once. Where they hang, one more goes out a minute behind the last, so no number bounds them then. */
const MAX_OPEN_READS = 4;
const STUCK_READS_MS = 60_000;

export function createModelLimits(
    directory?: string,
    readTimeoutMs = HOST_SDK_READ_TIMEOUT_MS,
): ModelLimits {
    return {
        directory,
        table: null,
        seedLoaded: false,
        refreshGeneration: 0,
        appliedGeneration: 0,
        authRewarmDone: false,
        authRewarmTimeouts: 0,
        openReads: 0,
        lastReadAt: 0,
        readTimeoutMs,
    };
}

/**
 * For the end of an instance: an answer still under way changes and saves nothing then, since another
 * instance of the directory can have saved a newer one, and no read is tried again.
 */
export function endModelLimits(limits: ModelLimits): void {
    limits.onProviders = undefined;
    limits.refreshGeneration += 1;
    limits.appliedGeneration = Number.POSITIVE_INFINITY;
}

/** The directories whose limits stay saved; the file with the oldest time goes first. */
export const MAX_SAVED_DIRECTORIES = 32;
/** The names that `savedLimitsPath` gives in OpenCode, which alone saves a table. */
const SAVED_LIMITS_NAME = /^opencode-[0-9a-f]{16}\.json$/;
/** Far above what a real table takes: a row has about 150 bytes, so this holds some 100,000 models. */
const MAX_SAVED_LIMITS_BYTES = 16 * 1024 * 1024;

/**
 * The saved table survives restarts, so a cold start has limits before OpenCode's first answer, which then
 * replaces them. Each directory has a file of its own and none starts with the limits of another. Only
 * OpenCode saves a table.
 */
export function savedLimitsPath(directory: string): string {
    const name = createHash("sha256").update(directory).digest("hex").slice(0, 16);
    return join(getEidnaraStorageDir(), "model-context-limits", `${getHarness()}-${name}.json`);
}

/**
 * Leaves `justSaved` and the newest of the others by the time of the file. Best effort: other processes write
 * and drop files in the folder at the same time.
 */
function dropOldestSavedLimits(justSaved: string): void {
    const folder = dirname(justSaved);
    const others = readdirSync(folder)
        .filter((name) => SAVED_LIMITS_NAME.test(name) && name !== basename(justSaved))
        .flatMap((name) => {
            const path = join(folder, name);
            const found = lstatSync(path, { throwIfNoEntry: false });
            return found?.isFile() ? [{ path, savedAt: found.mtimeMs }] : [];
        });
    others.sort((a, b) => b.savedAt - a.savedAt);
    for (const { path } of others.slice(MAX_SAVED_DIRECTORIES - 1)) rmSync(path, { force: true });
}

/** Seeding before SDK warm-up preserves last-known-good limits across restarts.
 * Invalid persisted metadata is discarded before it enters the table.
 * */
function loadPersistedLimitsOnce(limits: ModelLimits): void {
    if (limits.seedLoaded || limits.table !== null || limits.directory === undefined) return;
    limits.seedLoaded = true;
    try {
        const raw = readRegularFileSync(savedLimitsPath(limits.directory), MAX_SAVED_LIMITS_BYTES, {
            noFollow: true,
        });
        const obj = JSON.parse(raw) as Record<
            string,
            | number
            | {
                  limit?: number;
                  contextLimit?: number;
                  inputLimit?: number;
                  outputLimit?: number;
                  vision?: boolean;
              }
        >;
        const map = new Map<string, CachedModelMetadata>();
        for (const [key, persisted] of Object.entries(obj)) {
            // A malformed entry is skipped on its own so the valid rows around it still seed.
            if (
                typeof persisted !== "number" &&
                (typeof persisted !== "object" || persisted === null)
            ) {
                continue;
            }
            const limit = typeof persisted === "number" ? persisted : persisted.limit;
            const contextLimit = typeof persisted === "number" ? undefined : persisted.contextLimit;
            const inputLimit = typeof persisted === "number" ? undefined : persisted.inputLimit;
            const outputLimit = typeof persisted === "number" ? undefined : persisted.outputLimit;
            const vision = typeof persisted === "number" ? false : persisted.vision === true;
            if (isSaneLimit(contextLimit) || isSaneLimit(limit) || isSanePromptCap(inputLimit)) {
                map.set(key, {
                    limit: isSaneLimit(limit) ? limit : undefined,
                    contextLimit: isSaneLimit(contextLimit) ? contextLimit : undefined,
                    inputLimit: isSanePromptCap(inputLimit) ? inputLimit : undefined,
                    outputLimit: isFinitePositive(outputLimit) ? outputLimit : undefined,
                    vision,
                });
            }
        }
        if (map.size > 0) {
            limits.table = map;
            sessionLog(
                "global",
                `models-dev-cache: seeded ${map.size} entries from persisted cache (cold start)`,
            );
        }
    } catch {
        // Persisted-cache read failures leave the table unset.
    }
}

/** Temp-write and rename prevent readers from observing a torn file.
 * */
function persistLimits(directory: string, table: Map<string, CachedModelMetadata>): void {
    const obj: Record<string, CachedModelMetadata> = {};
    for (const [key, value] of table) {
        if (isSaneLimit(value.limit) || isSanePromptCap(value.inputLimit)) {
            obj[key] = {
                limit: value.limit,
                contextLimit: isSaneLimit(value.contextLimit) ? value.contextLimit : undefined,
                inputLimit: isSanePromptCap(value.inputLimit) ? value.inputLimit : undefined,
                outputLimit: isFinitePositive(value.outputLimit) ? value.outputLimit : undefined,
                vision: value.vision === true,
            };
        }
    }
    const target = savedLimitsPath(directory);
    const tmp = `${target}.${process.pid}.tmp`;
    try {
        // An empty file would take one of the places that the limits of other directories have.
        if (Object.keys(obj).length === 0) {
            rmSync(target, { force: true });
            return;
        }
        mkdirSync(dirname(target), { recursive: true });
        // `writeFileSync` applies `mode` only when it creates the file, so a stale
        // temp file from an interrupted write must go first or its mode survives.
        rmSync(tmp, { force: true });
        writeFileSync(tmp, JSON.stringify(obj), { encoding: "utf-8", mode: 0o600 });
        renameSync(tmp, target);
        chmodSync(target, 0o600);
        dropOldestSavedLimits(target);
    } catch {
        // A failed persist loses only cold-start cache warmth, not correctness.
        try {
            rmSync(tmp, { force: true });
        } catch {
            // Best effort; the next write removes the temp file before reuse.
        }
    }
}

function isFinitePositive(value: number | undefined): value is number {
    return typeof value === "number" && Number.isFinite(value) && value > 0;
}

const VISION_MARKER = /image|vision/i;

/**
 * A matching key with `false` does not indicate vision support.
 * An `output` branch describes generation, not accepted input.
 */
function hasVisionMarker(value: unknown): boolean {
    if (typeof value === "string") return VISION_MARKER.test(value);
    if (Array.isArray(value)) return value.some(hasVisionMarker);
    if (typeof value !== "object" || value === null) return false;
    return Object.entries(value).some(([key, entry]) => {
        if (key === "output") return false;
        return typeof entry === "boolean"
            ? entry && VISION_MARKER.test(key)
            : hasVisionMarker(entry);
    });
}

function modelKeyLookupOrder(providerID: string, modelID: string): string[] {
    const candidates = [...modelRefLookupOrder(`${providerID}/${modelID}`), modelID];
    const colon = modelID.lastIndexOf(":");
    if (colon > 0) {
        const bareModel = modelID.slice(0, colon);
        candidates.push(...modelRefLookupOrder(`${providerID}/${bareModel}`), bareModel);
    }
    return [...new Set(candidates)];
}

/* */
export function resolveOutputReserve(
    providerID: string,
    modelID: string,
    config: OutputReserveConfig | undefined = outputReserveConfig,
): number | undefined {
    if (typeof config === "number")
        return Number.isFinite(config) && config >= 0 ? config : undefined;
    if (!config) return undefined;
    for (const candidate of modelKeyLookupOrder(providerID, modelID)) {
        const value = config[candidate];
        if (typeof value === "number" && Number.isFinite(value) && value >= 0) return value;
    }
    return Number.isFinite(config.default) && config.default >= 0 ? config.default : undefined;
}

/** Set the user-tier reservation override shared by every resolved-limit consumer. */
export function setOutputReserveConfig(config: OutputReserveConfig | undefined): void {
    outputReserveConfig = config;
}

/** Delegates so the provider geometry table, output cap ratio, and half-window floor exist once. */
export function resolveLimit(
    limit: ModelLimit | undefined,
    providerID: string,
    modelID: string,
    reserveConfig: OutputReserveConfig | undefined = outputReserveConfig,
): number | undefined {
    return deriveWindowGeometry(providerID, modelID, limit, {
        outputReserveOverride: resolveOutputReserve(providerID, modelID, reserveConfig),
    })?.usableSoft;
}

function setCachedModelMetadata(
    cache: Map<string, CachedModelMetadata>,
    key: string,
    model:
        | {
              limit?: ModelLimit;
              experimental?: { modes?: Record<string, unknown> };
              capabilities?: unknown;
              modalities?: unknown;
              input?: unknown;
              attachment?: unknown;
          }
        | undefined,
): void {
    const contextLimit = model?.limit?.context;
    const inputLimit = model?.limit?.input;
    const outputLimit = model?.limit?.output;
    const rawLimit = isSaneLimit(contextLimit)
        ? contextLimit
        : isSanePromptCap(inputLimit)
          ? inputLimit
          : undefined;

    // Raw-metadata validation precedes reservation so a valid raw limit remains cacheable after output reservation.
    const underFloor = rawLimit === undefined ? windowUnderFloor(contextLimit) : undefined;
    if (rawLimit === undefined && underFloor === undefined) return;

    const vision = [model?.capabilities, model?.modalities, model?.input, model?.attachment].some(
        hasVisionMarker,
    );
    const value: CachedModelMetadata = {
        // The sane raw limit remains the fallback when no reserved limit is usable.
        // The resolver resolves context, input, and output limits at use time so user overrides remain live.
        limit: rawLimit,
        contextLimit: isSaneLimit(contextLimit) ? contextLimit : undefined,
        inputLimit: isSanePromptCap(inputLimit) ? inputLimit : undefined,
        outputLimit: isFinitePositive(outputLimit) ? outputLimit : undefined,
        underFloor,
        vision,
    };
    cache.set(key, value);

    // OpenCode creates derived model IDs from experimental.modes
    // Derived IDs such as gpt-5.4-fast inherit their parent model's context limit.
    // An explicit catalog row for a derived ID takes precedence regardless of catalog order.
    const modes = model?.experimental?.modes;
    if (modes && typeof modes === "object") {
        for (const mode of Object.keys(modes)) {
            const derivedKey = `${key}-${mode}`;
            if (!cache.has(derivedKey)) cache.set(derivedKey, value);
        }
    }
}

/**
 *
 * Plugin startup and authentication recovery refresh model metadata.
 * The provider endpoint supplies resolved model metadata.
 *
 * The loader retries empty provider responses so startup can populate the limit cache.
 * At startup, `config.providers()` can return no providers.
 * A retry is skipped once any other refresh has started since the failed attempt began.
 *
 */
export async function refreshModelLimitsFromApi(
    limits: ModelLimits,
    client: OpencodeClientLike,
    options?: { retries?: number; retryDelayMs?: number },
): Promise<void> {
    const attempts = Math.max(1, (options?.retries ?? 0) + 1);
    const delayMs = options?.retryDelayMs ?? 1000;
    for (let attempt = 1; attempt <= attempts; attempt++) {
        const ownGeneration = limits.refreshGeneration + 1;
        const outcome = await refreshModelLimitsOnce(limits, client);
        if (outcome === "ok") return;
        if (attempt < attempts) {
            await new Promise((resolve) => setTimeout(resolve, delayMs));
            if (limits.refreshGeneration !== ownGeneration) return;
        }
    }
}

const MAX_AUTH_REWARM_TIMEOUTS = 2;

/**
 * After a successful warm, `authRewarmDone` prevents further `config.providers()` calls of the instance.
 *
 * Authentication-specific limits can differ from unauthenticated catalog limits.
 * The startup cache can contain unauthenticated limits.
 *
 * `authRewarmDone` is set before the await to suppress concurrent refreshes.
 * A failed refresh clears `authRewarmDone` so a later call can retry.
 * Timed-out waiters detach and permit one retry before the latch stays closed.
 * Do not abort the underlying read: OpenCode can share its provider-initialization
 * fiber with the user's first getModel call. Cancelling it interrupts that call.
 * A startup refresh still in flight when this runs cannot overwrite the
 * authenticated result: `refreshModelLimitsOnce` applies results in request order.
 */
export async function refreshModelLimitsAfterAuthOnce(
    limits: ModelLimits,
    client: OpencodeClientLike,
): Promise<void> {
    if (limits.authRewarmDone) return;
    limits.authRewarmDone = true;
    const outcome = await refreshModelLimitsOnce(limits, client);
    if (outcome === "ok") return;
    if (outcome === "timed_out") {
        limits.authRewarmTimeouts += 1;
        if (limits.authRewarmTimeouts >= MAX_AUTH_REWARM_TIMEOUTS) return;
    }
    limits.authRewarmDone = false;
}

/** The list of providers in an answer to `config.providers()`, which can be empty; `undefined` where it has none. */
function providersOf(answer: unknown): unknown[] | undefined {
    const providers = (answer as { data?: { providers?: unknown } } | undefined)?.data?.providers;
    return Array.isArray(providers) ? providers : undefined;
}

/* */
async function refreshModelLimitsOnce(
    limits: ModelLimits,
    client: OpencodeClientLike,
): Promise<RefreshOutcome> {
    const now = performance.now();
    if (limits.openReads >= MAX_OPEN_READS && now - limits.lastReadAt < STUCK_READS_MS)
        return "failed";
    limits.lastReadAt = now;
    const generation = ++limits.refreshGeneration;
    try {
        const asked = Promise.resolve(client.config.providers());
        limits.openReads += 1;
        void asked.then(
            (answer) => {
                limits.openReads -= 1;
                const providers = providersOf(answer);
                if (providers) limits.onProviders?.(providers, generation);
            },
            () => {
                limits.openReads -= 1;
            },
        );
        const providers = providersOf(
            await withTimeout(asked, limits.readTimeoutMs, "provider metadata read timed out"),
        );
        if (!providers?.length) {
            sessionLog(
                "global",
                "models-dev-cache: API refresh returned no providers payload (will retry if attempts remain)",
            );
            return "failed";
        }

        const map = new Map<string, CachedModelMetadata>();
        let hasGaps = false;
        for (const entry of providers) {
            const p = entry as {
                id?: string;
                models?: Record<
                    string,
                    {
                        limit?: ModelLimit;
                        experimental?: { modes?: Record<string, unknown> };
                    }
                >;
            };
            if (!p?.id || !p.models || typeof p.models !== "object") continue;
            for (const [modelId, model] of Object.entries(p.models)) {
                const key = `${p.id}/${modelId}`;
                setCachedModelMetadata(map, key, model);
                hasGaps ||= !map.has(key);
            }
        }
        if (map.size === 0) {
            sessionLog(
                "global",
                "models-dev-cache: API refresh returned providers without a usable model limit; keeping the last-known-good cache (will retry if attempts remain)",
            );
            return "failed";
        }
        if (generation < limits.appliedGeneration) {
            sessionLog(
                "global",
                `models-dev-cache: discarded a stale API refresh of ${map.size} entries because a later refresh already applied`,
            );
            return "ok";
        }
        limits.appliedGeneration = generation;

        // An answer with no limit in it can be a degraded one: what it does not say stands. It is asked for again only
        // where it names a model without a figure, since a model that it leaves out can be one that the user took out.
        const hasNoLimit = [...map.values()].every((row) => row.underFloor !== undefined);
        if (hasNoLimit) {
            loadPersistedLimitsOnce(limits);
            for (const [key, row] of limits.table ?? []) if (!map.has(key)) map.set(key, row);
        }

        const previousSize = limits.table?.size ?? null;
        limits.table = map;
        limits.onApplied?.();
        // `persistLimits` preserves sane-filtered limits for the next cold start.
        if (limits.directory !== undefined) persistLimits(limits.directory, map);

        if (previousSize === null) {
            sessionLog(
                "global",
                `models-dev-cache: API layer loaded ${map.size} model metadata entries`,
            );
        } else if (previousSize !== map.size) {
            sessionLog(
                "global",
                `models-dev-cache: API layer loaded ${map.size} model metadata entries (was ${previousSize})`,
            );
        }
        return hasNoLimit && hasGaps ? "failed" : "ok";
    } catch (error) {
        sessionLog(
            "global",
            "models-dev-cache: API refresh failed:",
            error instanceof Error ? error.message : String(error),
        );
        return error instanceof TimeoutError ? "timed_out" : "failed";
    }
}

/**
 * The resolver uses OpenCode's `config.providers()` SDK result for prompt limits.
 * The resolver does not read OpenCode's `models.json` file directly.
 * A read of that file during a write can produce invalid limits.
 *
 * Resolution:
 * Cold start seeds the table from the persisted last-known-good file once.
 * The resolver converts raw SDK metadata into an output-reserved usable limit.
 * `undefined` leaves fallback and retry behavior to the caller.
 *
 * Pi resolves limits from `ctx.model.contextWindow` instead of warming a table.
 * Pi uses `ctx.model.contextWindow` when this function returns `undefined`.
 */
/**
 * `limit` represents raw context only for legacy rows without `contextLimit`
 * or `inputLimit`. When `inputLimit` is present, `limit` is not a combined
 * window; reading it as one would reserve output against a pre-carved cap.
 */
function rawContextOf(metadata: CachedModelMetadata): number | undefined {
    if (metadata.contextLimit !== undefined) return metadata.contextLimit;
    return metadata.inputLimit === undefined ? metadata.limit : undefined;
}

/**
 * A `prompt_only` detection is a provider prompt cap, so it joins the input
 * candidates and the smallest wins. Any other detection caps `context` downward.
 */
function splitDetectedLimit(
    metadata: CachedModelMetadata,
    detectedContextLimit: number | undefined,
    provenance: ContextLimitProvenance | undefined,
): { input: number | undefined; contextCap: number | undefined } {
    const detected = isFinitePositive(detectedContextLimit) ? detectedContextLimit : undefined;
    if (detected === undefined) {
        return { input: metadata.inputLimit, contextCap: undefined };
    }
    if (provenance === "prompt_only") {
        const candidates = [metadata.inputLimit, detected].filter(isFinitePositive);
        return { input: Math.min(...candidates), contextCap: undefined };
    }
    return { input: metadata.inputLimit, contextCap: detected };
}

export function getSdkWindowGeometry(
    limits: ModelLimits,
    providerID: string,
    modelID: string,
    detectedContextLimit?: number,
    options?: {
        detectedLimitProvenance?: ContextLimitProvenance;
        harness?: "opencode" | "pi";
    },
): WindowGeometryResult | undefined {
    if (getHarness() === "pi") return undefined;
    loadPersistedLimitsOnce(limits);
    const metadata = lookupMetadataWithTagFallback(limits.table, providerID, modelID);
    if (!metadata || metadata.underFloor !== undefined) return undefined;
    const rawContext = rawContextOf(metadata);
    const { input, contextCap } = splitDetectedLimit(
        metadata,
        detectedContextLimit,
        options?.detectedLimitProvenance,
    );
    const result = deriveWindowGeometry(
        providerID,
        modelID,
        {
            context: rawContext,
            input,
            output: metadata.outputLimit,
        },
        {
            overlay: resolveWindowOverlayFacts(providerID, modelID, getWindowOverlay()),
            outputReserveOverride: resolveOutputReserve(providerID, modelID),
            harness: options?.harness ?? "opencode",
            contextCap,
        },
    );
    if (!result || !isFinitePositive(input)) return result;
    // A provider prompt cap is a wall for the hard limit, not only the soft one.
    return {
        ...result,
        usableHard: Math.max(result.usableSoft, Math.min(result.usableHard, input)),
    };
}

/** The window that OpenCode states for the model itself where it is under the floor, so that Eidnara reads none. */
export function getSdkWindowUnderFloor(
    limits: ModelLimits | undefined,
    model: { providerID: string; modelID: string } | undefined,
): number | undefined {
    return model && limits?.table?.get(`${model.providerID}/${model.modelID}`)?.underFloor;
}

export function getSdkContextLimit(
    limits: ModelLimits,
    providerID: string,
    modelID: string,
    detectedContextLimit?: number,
    options?: {
        reservation?: "default" | "none";
        detectedLimitProvenance?: ContextLimitProvenance;
    },
): number | undefined {
    if (getHarness() === "pi") return undefined;
    if (options?.reservation !== "none") {
        return getSdkWindowGeometry(limits, providerID, modelID, detectedContextLimit, {
            detectedLimitProvenance: options?.detectedLimitProvenance,
        })?.usableSoft;
    }
    loadPersistedLimitsOnce(limits);
    const metadata = lookupMetadataWithTagFallback(limits.table, providerID, modelID);
    if (!metadata || metadata.underFloor !== undefined) return undefined;
    const rawContext = rawContextOf(metadata);
    const { input, contextCap } = splitDetectedLimit(
        metadata,
        detectedContextLimit,
        options?.detectedLimitProvenance,
    );
    const context =
        contextCap === undefined
            ? rawContext
            : isFinitePositive(rawContext)
              ? Math.min(rawContext, contextCap)
              : contextCap;
    return resolveLimit(
        {
            context,
            input,
            output: metadata.outputLimit,
        },
        providerID,
        modelID,
        0,
    );
}

/**
 */
/** Image-input support uses the same models.dev metadata cache as limits. */
export function modelSupportsVision(
    limits: ModelLimits,
    providerID: string,
    modelID: string,
): boolean {
    loadPersistedLimitsOnce(limits);
    return lookupMetadataWithTagFallback(limits.table, providerID, modelID)?.vision === true;
}

export function getSdkInputLimit(
    limits: ModelLimits,
    providerID: string,
    modelID: string,
): number | undefined {
    if (getHarness() === "pi") return undefined;
    loadPersistedLimitsOnce(limits);
    const direct = lookupMetadataWithTagFallback(limits.table, providerID, modelID)?.inputLimit;
    return isSanePromptCap(direct) ? direct : undefined;
}

/**
 * Exact lookup precedes fallback so models with tagged metadata remain distinct.
 *
 */
function lookupMetadataWithTagFallback(
    cache: Map<string, CachedModelMetadata> | null,
    providerID: string,
    modelID: string,
): CachedModelMetadata | undefined {
    if (!cache) return undefined;
    const exact = cache.get(`${providerID}/${modelID}`);
    if (exact) return exact;

    const colonIdx = modelID.lastIndexOf(":");
    if (colonIdx > 0) {
        return cache.get(`${providerID}/${modelID.slice(0, colonIdx)}`);
    }
    return undefined;
}
