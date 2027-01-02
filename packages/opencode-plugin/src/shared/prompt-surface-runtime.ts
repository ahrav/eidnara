import {
    closeSync,
    constants as fsConstants,
    fstatSync,
    openSync,
    readSync,
    statSync,
} from "node:fs";
import { dirname, isAbsolute, resolve } from "node:path";

import { eidnaraUserConfigBasePath } from "../config/config-paths";
import {
    addedToMemory,
    EIDNARA_MEMORY_LIGHT_DESCRIPTION,
    EIDNARA_NOTE_LIGHT_DESCRIPTION,
    EIDNARA_REDUCE_LIGHT_DESCRIPTION,
    EIDNARA_SEARCH_LIGHT_DESCRIPTION,
} from "../tools/light-descriptions";
import { piModelRefToCanonical } from "./harness-provider-map";
import {
    type PromptSurfaceConfig,
    type PromptSurfacePreset,
    promptSurfaceConfigIdentity,
    resolvePromptSurface,
} from "./prompt-surface";

const GUIDANCE_MARKER = "## Eidnara";
const GUIDANCE_MARKER_LINE = /^## Eidnara[\t ]*\r?$/gm;

export const MAX_GUIDANCE_OVERRIDE_BYTES = 1 << 20;

/**
 */
export const ACTIVE_TOOL_IDS = [
    "eidnara_reduce",
    "eidnara_note",
    "eidnara_memory",
    "eidnara_search",
] as const;

export type PromptSurfaceToolId = (typeof ACTIVE_TOOL_IDS)[number];

export const LIGHT_TOOL_DESCRIPTIONS = {
    eidnara_reduce: EIDNARA_REDUCE_LIGHT_DESCRIPTION,
    eidnara_note: EIDNARA_NOTE_LIGHT_DESCRIPTION,
    eidnara_memory: EIDNARA_MEMORY_LIGHT_DESCRIPTION,
    eidnara_search: EIDNARA_SEARCH_LIGHT_DESCRIPTION,
} as const satisfies Readonly<Record<PromptSurfaceToolId, string>>;

/**
 */
export function promptSurfaceHashMaterial(
    systemContent: string,
    preset: PromptSurfacePreset = "full",
): string {
    return preset === "full"
        ? systemContent
        : `${systemContent}\n\0eidnara-prompt-surface:${preset}`;
}

const PROMPT_SURFACE_TOOL_ID_SET = new Set<string>(ACTIVE_TOOL_IDS);

export interface PromptSurfaceGuidanceSelection {
    /* */
    preset: PromptSurfacePreset;
    /** Complete user-authored primary section captured when a model-key epoch starts. */
    primaryOverride?: string;
}

export interface PromptSurfaceRegistrationSelection {
    preset: PromptSurfacePreset;
    descriptionFor: (toolId: string, fullDescription: string) => string;
}

export interface PromptSurfaceRuntime {
    resolveRegistration: (
        config: PromptSurfaceConfig | undefined,
    ) => PromptSurfaceRegistrationSelection;
    resolveGuidance: (
        config: PromptSurfaceConfig | undefined,
        modelKey: string | undefined,
    ) => PromptSurfaceGuidanceSelection;
}

export interface CreatePromptSurfaceRuntimeOptions {
    /** Explicit test/integration seam; production derives the USER config directory. */
    userConfigDirectory?: string;
    warn: (message: string) => void;
}

function resolveUserConfigDirectory(
    options: CreatePromptSurfaceRuntimeOptions,
): string | undefined {
    if (options.userConfigDirectory) return resolve(options.userConfigDirectory);

    const sharedBase = eidnaraUserConfigBasePath();
    return sharedBase === undefined ? undefined : dirname(sharedBase);
}

/** Number of `## Eidnara` heading lines in `content`; prose that mentions the marker does not count. */
export function guidanceMarkerCount(content: string): number {
    return content.match(GUIDANCE_MARKER_LINE)?.length ?? 0;
}

class GuidanceOversizedError extends Error {}

// The size seen by an earlier `stat` cannot bound this read because the file can change between the two calls.
// One descriptor opened with `O_NOFOLLOW | O_NONBLOCK` makes a swapped-in symlink fail the open and a swapped-in FIFO fail the descriptor type check instead of blocking.
// The bound is enforced on the bytes read, so a file growing under the read still throws `GuidanceOversizedError`.
function readBoundedUtf8(path: string, limit: number): string {
    const flags =
        fsConstants.O_RDONLY | (fsConstants.O_NOFOLLOW ?? 0) | (fsConstants.O_NONBLOCK ?? 0);
    const fd = openSync(path, flags);
    try {
        if (!fstatSync(fd).isFile()) {
            throw new Error("not a regular file");
        }
        const buffer = Buffer.allocUnsafe(limit + 1);
        let filled = 0;
        while (filled < buffer.length) {
            const read = readSync(fd, buffer, filled, buffer.length - filled, null);
            if (read === 0) break;
            filled += read;
        }
        if (filled > limit) {
            throw new GuidanceOversizedError(`exceeds ${limit} bytes`);
        }
        return buffer.toString("utf8", 0, filled);
    } finally {
        closeSync(fd);
    }
}

/**
 * The runtime shares one warning set across tool registration and every guidance epoch.
 * The runtime reports each invalid override once instead of on every model call.
 */
export function createPromptSurfaceRuntime(
    options: CreatePromptSurfaceRuntimeOptions,
): PromptSurfaceRuntime {
    const userConfigDirectory = resolveUserConfigDirectory(options);
    const warned = new Set<string>();

    const warnOnce = (key: string, message: string): void => {
        if (warned.has(key)) return;
        warned.add(key);
        options.warn(message);
    };

    const readGuidanceOverride = (configuredPath: string | undefined): string | undefined => {
        if (!configuredPath) return undefined;
        let path: string;
        if (isAbsolute(configuredPath)) {
            path = configuredPath;
        } else if (userConfigDirectory === undefined) {
            warnOnce(
                `guidance-no-user-dir:${configuredPath}`,
                `prompt_surface.guidance_override_path (${configuredPath}) is relative but no user configuration directory exists (HOME and XDG_CONFIG_HOME are unset or not absolute); using built-in guidance.`,
            );
            return undefined;
        } else {
            // The system follows each `..`, as for the daemon. `resolve` and `join` fold it by the text.
            path = `${userConfigDirectory}/${configuredPath}`;
        }

        let content: string;
        const warnOversized = (): undefined => {
            warnOnce(
                `guidance-oversized:${path}`,
                `prompt_surface.guidance_override_path (${path}) exceeds ${MAX_GUIDANCE_OVERRIDE_BYTES} bytes; using built-in guidance.`,
            );
            return undefined;
        };
        try {
            const metadata = statSync(path);
            if (!metadata.isFile()) {
                warnOnce(
                    `guidance-not-file:${path}`,
                    `prompt_surface.guidance_override_path (${path}) is not a file; using built-in guidance.`,
                );
                return undefined;
            }
            if (metadata.size > MAX_GUIDANCE_OVERRIDE_BYTES) return warnOversized();
            content = readBoundedUtf8(path, MAX_GUIDANCE_OVERRIDE_BYTES);
        } catch (error) {
            if (error instanceof GuidanceOversizedError) return warnOversized();
            const reason = error instanceof Error ? error.message : String(error);
            warnOnce(
                `guidance-unreadable:${path}:${reason}`,
                `prompt_surface.guidance_override_path (${path}) could not be read (${reason}); using built-in guidance.`,
            );
            return undefined;
        }

        if (content.trim().length === 0) {
            warnOnce(
                `guidance-empty:${path}`,
                `prompt_surface.guidance_override_path (${path}) is empty; using built-in guidance.`,
            );
            return undefined;
        }

        const markers = guidanceMarkerCount(content);
        if (markers !== 1) {
            warnOnce(
                `guidance-marker-count:${path}:${markers}`,
                `prompt_surface.guidance_override_path (${path}) must contain exactly one ${JSON.stringify(GUIDANCE_MARKER)} section marker; found ${markers}. Using built-in guidance.`,
            );
            return undefined;
        }

        return content;
    };

    return {
        resolveRegistration(config) {
            // OpenCode and Pi expose one immutable provider tool map per host
            // Model routes do not select text.
            // registration owner's default and user-tier overrides can choose text.
            const { preset } = resolvePromptSurface(config, undefined);

            const overrides = config?.tool_descriptions ?? {};
            for (const [toolId, description] of Object.entries(overrides)) {
                if (!PROMPT_SURFACE_TOOL_ID_SET.has(toolId)) {
                    warnOnce(
                        `unknown-tool:${toolId}`,
                        `prompt_surface.tool_descriptions.${toolId} is not a known eidnara_* tool ID; the override was ignored.`,
                    );
                } else if (description.trim().length === 0) {
                    warnOnce(
                        `empty-tool:${toolId}`,
                        `prompt_surface.tool_descriptions.${toolId} is empty; the override was ignored.`,
                    );
                }
            }

            return {
                preset,
                descriptionFor(toolId, fullDescription) {
                    if (!PROMPT_SURFACE_TOOL_ID_SET.has(toolId)) return fullDescription;
                    const override = overrides[toolId];
                    if (override !== undefined && override.trim().length > 0) return override;
                    if (preset !== "light") return fullDescription;
                    const light = LIGHT_TOOL_DESCRIPTIONS[toolId as PromptSurfaceToolId];
                    return toolId === "eidnara_memory"
                        ? light + addedToMemory(fullDescription)
                        : light;
                },
            };
        },

        resolveGuidance(config, modelKey) {
            const { preset } = resolvePromptSurface(config, modelKey);
            return {
                preset,
                primaryOverride: readGuidanceOverride(config?.guidance_override_path),
            };
        },
    };
}

interface GuidanceEpoch {
    /** `configIdentity` keeps a re-parsed but unchanged configuration in the same epoch. */
    configIdentity: string;
    modelKey: string | undefined;
    selection: PromptSurfaceGuidanceSelection;
}

/**
 * The `prompt_surface_*` fields every daemon route that selects guidance receives. The daemon
 * freezes the first selection it sees for a session, so the transform and `guidance.get` must
 * send the same fields; `model_key` is passed through as given so a transform body is unchanged.
 */
export function promptSurfaceWireFields(
    runtime: PromptSurfaceRuntime | undefined,
    config: PromptSurfaceConfig | undefined,
    modelKey: string | null | undefined,
): {
    prompt_surface_preset: PromptSurfacePreset;
    prompt_surface_model_key: string | null | undefined;
    prompt_surface_config_identity: string;
    prompt_surface_tool_descriptions: Readonly<Record<string, string>>;
    prompt_surface_guidance_override: string | undefined;
} {
    const guidance = runtime?.resolveGuidance(config, modelKey ?? undefined);
    return {
        prompt_surface_preset: (guidance ?? resolvePromptSurface(config, modelKey ?? undefined))
            .preset,
        prompt_surface_model_key: modelKey,
        prompt_surface_config_identity: promptSurfaceConfigIdentity(config),
        prompt_surface_tool_descriptions: config?.tool_descriptions ?? {},
        prompt_surface_guidance_override: guidance?.primaryOverride,
    };
}

/** Each model-key epoch retains its preset selection and materialized override bytes. */
export function createPromptSurfaceGuidanceEpochCache(runtime: PromptSurfaceRuntime): {
    resolve: (
        sessionId: string,
        config: PromptSurfaceConfig | undefined,
        modelKey: string | undefined,
    ) => PromptSurfaceGuidanceSelection;
    clear: (sessionId: string) => void;
} {
    const epochs = new Map<string, GuidanceEpoch>();

    return {
        resolve(sessionId, config, modelKey) {
            const canonicalModelKey = modelKey ? piModelRefToCanonical(modelKey) : undefined;
            const configIdentity = promptSurfaceConfigIdentity(config);
            const cached = epochs.get(sessionId);
            if (
                cached &&
                cached.configIdentity === configIdentity &&
                cached.modelKey === canonicalModelKey
            ) {
                return cached.selection;
            }

            const selection = runtime.resolveGuidance(config, canonicalModelKey);
            epochs.set(sessionId, { configIdentity, modelKey: canonicalModelKey, selection });
            return selection;
        },
        clear(sessionId) {
            epochs.delete(sessionId);
        },
    };
}
