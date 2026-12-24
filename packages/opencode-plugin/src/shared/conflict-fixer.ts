import { existsSync, realpathSync } from "node:fs";
import { resolve } from "node:path";

import { writeFileAtomicSync } from "./atomic-file";
import {
    asStringArray,
    type CompactionPatch,
    type ConflictResult,
    DCP_PACKAGE_NAMES,
    extractPluginName,
    matchesPackageName,
    OMO_CONFLICTING_HOOKS,
    omoConfigCandidatePaths,
    openCodeConfigLayerPaths,
} from "./conflict-detector";
import {
    appendJsoncArrayValues,
    isEditableJsonc,
    removeJsoncArrayEntries,
    setJsoncValue,
} from "./jsonc-edit";
import { parseConfigJsonc, readJsoncBytes } from "./jsonc-parser";
import { isRecord } from "./record-type-guard";

type JsonObject = Record<string, unknown>;

interface JsonConfigDocument {
    path: string;
    /** The physical file behind `path` after every symlink, in the path and in its ancestors, is resolved; aliases of one file compose here. */
    target: string;
    config: JsonObject;
    text: string;
    /** `false` when the editor refuses the document; the layer still counts toward precedence. */
    editable: boolean;
}

/**
 * `config` is parsed the way the detector parses it, so a layer the editor refuses still reports the value the host uses.
 * The resolved target serves both read and write, preventing a retargeted link from receiving the previous target's edited snapshot.
 * A FIFO or device is refused before the read so a blocking open cannot hang the fixer.
 * A fatal decoder rejects malformed UTF-8 rather than rewriting the file with U+FFFD.
 */
function readConfig(
    filePath: string,
    planned: ReadonlyMap<string, string>,
): JsonConfigDocument | null {
    try {
        const target = existsSync(filePath) ? realpathSync.native(filePath) : resolve(filePath);
        const text = planned.get(target) ?? readJsoncBytes(target);
        const parsed = parseConfigJsonc<unknown>(text);
        if (!isRecord(parsed)) return null;
        return {
            path: filePath,
            target,
            config: parsed,
            text,
            editable: isEditableJsonc(text),
        };
    } catch {
        return null;
    }
}

export function collectOmoConfigPaths(directory: string): string[] {
    return omoConfigCandidatePaths(directory).map((candidate) => candidate.path);
}

type CompactionKey = "auto" | "prune";

const HOST_COMPACTION_DEFAULTS: Record<CompactionKey, boolean> = { auto: true, prune: false };

/**
 * Picks the layer whose value the host uses for one compaction key: the highest-precedence
 * layer that sets it to a boolean, or the highest-precedence editable layer when no layer sets
 * it and the host default differs from `value`. Returns `null` when the winning layer already
 * holds `value` or when a read-only winning layer takes precedence over editable layers. A
 * repair target requires an editable layer.
 */
function compactionRepairTarget(
    layers: JsonConfigDocument[],
    key: CompactionKey,
    value: boolean,
): JsonConfigDocument | null {
    for (let index = layers.length - 1; index >= 0; index -= 1) {
        const layer = layers[index];
        if (!layer) continue;
        const compaction = layer.config.compaction;
        if (isRecord(compaction) && typeof compaction[key] === "boolean") {
            return compaction[key] === value || !layer.editable ? null : layer;
        }
    }
    if (HOST_COMPACTION_DEFAULTS[key] === value) return null;
    return layers.filter((layer) => layer.editable).at(-1) ?? null;
}

/** What to repair: the conflicts that are set, and the values for `compaction`. */
export interface ConflictRepair {
    conflicts: Partial<ConflictResult["conflicts"]>;
    compactionPatch: CompactionPatch;
}

export interface ConflictEdit {
    /** The configured path, for a message. */
    path: string;
    /** The text that the edit was made from. */
    from: string;
    text: string;
    /** The edit sets `compaction.auto`, and with it whether OpenCode folds. */
    setsAuto: boolean;
}

export interface ConflictEdits {
    /** By the physical path of each file. */
    edits: ReadonlyMap<string, ConflictEdit>;
    /** What the edits do, one line each. */
    actions: string[];
}

/**
 * What a repair would write. It writes nothing. `planned` holds the texts, by physical path, that the
 * caller is about to write, so an edit of one of those files is made on top of its new text.
 *
 * Uneditable layers can leave conflicts unresolved; callers re-run `detectConflicts` to report
 * remaining conflicts.
 */
export function planConflictEdits(
    directory: string,
    { conflicts, compactionPatch }: ConflictRepair,
    planned: ReadonlyMap<string, string> = new Map(),
): ConflictEdits {
    const edits = new Map<string, ConflictEdit>();
    const actions: string[] = [];
    // The compaction and DCP edits to one file compose, also when two layer paths are links to it.
    const edit = (
        { path, target, text: from }: JsonConfigDocument,
        change: (text: string) => string,
        setsAuto = false,
    ): void => {
        const earlier = edits.get(target) ?? { path, from, text: from, setsAuto: false };
        edits.set(target, {
            ...earlier,
            text: change(earlier.text),
            setsAuto: setsAuto || earlier.setsAuto,
        });
    };

    const patchKeys = (["auto", "prune"] as const).filter(
        (key) => compactionPatch[key] !== undefined,
    );
    const updated = new Set<CompactionKey>();
    if (patchKeys.length > 0 || conflicts.dcpPlugin) {
        const layers = openCodeConfigLayerPaths(directory).flatMap(
            (path) => readConfig(path, planned) ?? [],
        );
        for (const key of patchKeys) {
            const value = compactionPatch[key] === true;
            const target = compactionRepairTarget(layers, key, value);
            if (!target) continue;
            // A non-object `compaction` requires whole-block replacement to apply the patched keys.
            const inPlace = isRecord(target.config.compaction);
            const written = inPlace ? [key] : patchKeys;
            edit(
                target,
                (text) =>
                    inPlace
                        ? setJsoncValue(text, ["compaction", key], value)
                        : setJsoncValue(text, ["compaction"], compactionPatch),
                written.includes("auto"),
            );
            for (const each of written) updated.add(each);
        }
        if (updated.has("auto")) {
            actions.push(
                compactionPatch.auto ? "Enabled auto-compaction" : "Disabled auto-compaction",
            );
        }
        if (updated.has("prune")) {
            actions.push(compactionPatch.prune ? "Enabled prune" : "Disabled prune");
        }

        if (conflicts.dcpPlugin) {
            const holders = layers.filter(
                ({ config, editable }) =>
                    editable && Array.isArray(config.plugin) && config.plugin.some(isDcpEntry),
            );
            for (const layer of holders) {
                edit(layer, (text) => removeJsoncArrayEntries(text, ["plugin"], isDcpEntry).text);
            }
            if (holders.length > 0) actions.push("Removed opencode-dcp plugin");
        }
    }

    const hooks = Object.entries(OMO_CONFLICTING_HOOKS)
        .filter(([conflict]) => conflicts[conflict as keyof typeof OMO_CONFLICTING_HOOKS])
        .map(([, hook]) => hook);
    if (hooks.length > 0) {
        let disabled = false;
        for (const { path, unified } of omoConfigCandidatePaths(directory)) {
            const document = readConfig(path, planned);
            if (!document?.editable || edits.has(document.target)) continue;
            const text = disableOmoHooks(document, unified, hooks);
            if (text === null) continue;
            edit(document, () => text);
            disabled = true;
        }
        if (disabled) actions.push("Disabled conflicting oh-my-opencode hooks");
    }
    return { edits, actions };
}

function isDcpEntry(entry: unknown): boolean {
    const name = extractPluginName(entry);
    return name !== null && matchesPackageName(name, DCP_PACKAGE_NAMES);
}

/** The text with `hooks` among its disabled ones, or `null` where they are there already. */
function disableOmoHooks(
    { config, text }: JsonConfigDocument,
    unified: boolean,
    hooks: readonly string[],
): string | null {
    const block = unified ? config["[opencode]"] : config;
    const target = isRecord(block) ? block : {};
    const disabledHooks = new Set(asStringArray(target.disabled_hooks));
    const hooksToAdd = hooks.filter((hook) => !disabledHooks.has(hook));
    if (hooksToAdd.length === 0) return null;
    // `setJsoncValue` cannot add a child to a primitive or array node.
    if (unified && block !== undefined && !isRecord(block)) {
        return setJsoncValue(text, ["[opencode]"], { disabled_hooks: hooksToAdd });
    }
    const hooksPath = unified ? ["[opencode]", "disabled_hooks"] : ["disabled_hooks"];
    return Array.isArray(target.disabled_hooks)
        ? appendJsoncArrayValues(text, hooksPath, hooksToAdd)
        : setJsoncValue(text, hooksPath, hooksToAdd);
}

/**
 * Writes the edits of {@link planConflictEdits}, each file once. The edit that turns OpenCode's
 * compaction off is the last one, and the one that turns it on is the first, so OpenCode folds where a
 * run ends between two writes. A truncated `opencode.json` stops OpenCode from starting, so no write is
 * partial.
 */
export function fixConflicts(directory: string, repair: ConflictRepair): string[] {
    const { edits, actions } = planConflictEdits(directory, repair);
    const first = repair.compactionPatch.auto === true;
    const ordered = [...edits].sort(
        ([, a], [, b]) => Number(b.setsAuto === first) - Number(a.setsAuto === first),
    );
    for (const [target, { text }] of ordered) writeFileAtomicSync(target, text);
    return actions;
}

/** Turns off the hooks of oh-my-opencode that overlap with Eidnara. */
export const OMO_HOOKS_REPAIR: ConflictRepair = {
    conflicts: {
        omoPreemptiveCompaction: true,
        omoContextWindowMonitor: true,
        omoAnthropicRecovery: true,
    },
    compactionPatch: {},
};
