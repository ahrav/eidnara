import { existsSync, realpathSync } from "node:fs";
import { homedir } from "node:os";
import { dirname, join, resolve, sep } from "node:path";
import { fileURLToPath } from "node:url";

import { writeFileAtomicSync } from "./atomic-file";
import {
    asStringArray,
    type ConflictResult,
    DCP_PACKAGE_NAMES,
    extractPluginName,
    matchesPackageName,
    OMO_CONFLICTING_HOOKS,
    omoConfigCandidatePaths,
    openCodeConfigLayerPaths,
    projectOpenCodeConfigPaths,
    readInlineConfig,
} from "./conflict-detector";
import {
    appendJsoncArrayValues,
    isEditableJsonc,
    removeJsoncArrayEntries,
    setJsoncValue,
} from "./jsonc-edit";
import { parseConfigJsonc, readJsoncBytes } from "./jsonc-parser";
import { isRecord } from "./record-type-guard";

const PLUGIN_NAME = "@eidnara/opencode";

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
function readConfig(filePath: string): JsonConfigDocument | null {
    try {
        const target = realpathSync(filePath);
        const text = readJsoncBytes(target);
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

/** A truncated `opencode.json` stops OpenCode from starting, so a partial write must never land on the destination path. */
function writeConfig(target: string, text: string): void {
    writeFileAtomicSync(target, text);
}

/** Returns parseable layers in the same lowest-to-highest precedence order the host merges them. */
function readOpenCodeLayers(directory: string): JsonConfigDocument[] {
    const layers: JsonConfigDocument[] = [];
    for (const configPath of openCodeConfigLayerPaths(directory)) {
        const document = readConfig(configPath);
        if (document) layers.push(document);
    }
    return layers;
}

/** Whether `entry` of `file` leads to Eidnara's package, this install or another. One by the package's name leads nowhere. */
function namesEidnara(entry: unknown, file: string): boolean {
    const name = extractPluginName(entry) ?? "";
    try {
        const path = name.startsWith("file://")
            ? fileURLToPath(name)
            : name.replace(/^~(?=[\\/])/, homedir());
        let at = realpathSync(resolve(dirname(file), path));
        while (!existsSync(join(at, "package.json")) && dirname(at) !== at) at = dirname(at);
        return name !== "" && readConfig(join(at, "package.json"))?.config.name === PLUGIN_NAME;
    } catch {
        return false;
    }
}

/**
 * For the dialog inside OpenCode: where the files that the repair reads name Eidnara. `projectFile` is the project's last
 * one that does, and OpenCode's compaction is turned off there, whatever the user's own file names. Without an answer
 * nothing may be turned off, since nobody folds then. The command line goes by OpenCode's own rules for an entry instead.
 */
export function placeOfPlugin(directory: string): { projectFile?: string } | undefined {
    const inline = { path: join(directory, "OPENCODE_CONFIG_CONTENT"), config: readInlineConfig() };
    const holding = [...readOpenCodeLayers(directory), inline].filter(
        ({ path, config }) =>
            Array.isArray(config?.plugin) && config.plugin.some((it) => namesEidnara(it, path)),
    );
    const ofProject: readonly string[] = projectOpenCodeConfigPaths(directory);
    const projectFile = holding.filter(({ path }) => ofProject.includes(path)).at(-1)?.path;
    return holding.length > 0 ? { projectFile } : undefined;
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
 * With `projectFile`, which alone names Eidnara, compaction is turned off there and not in the user's file, whose word
 * the other projects go by. A later file of the same project is repaired where it stands, and one ahead of the project's,
 * such as that of `OPENCODE_CONFIG_DIR`, is left and the conflict with it.
 */
function compactionRepairTarget(
    layers: JsonConfigDocument[],
    key: CompactionKey,
    value: boolean,
    ofProject: readonly string[],
    projectFile?: string,
): JsonConfigDocument | null {
    const near = value ? undefined : layers.find(({ path }) => path === projectFile);
    for (let index = layers.length - 1; index >= 0; index -= 1) {
        const layer = layers[index];
        if (!layer) continue;
        const compaction = layer.config.compaction;
        if (isRecord(compaction) && typeof compaction[key] === "boolean") {
            if (compaction[key] === value) return null;
            const isAbove = near !== undefined && index > layers.indexOf(near);
            if (isAbove && !ofProject.includes(layer.path)) return null;
            const target = isAbove ? layer : (near ?? layer);
            return target.editable ? target : null;
        }
    }
    if (HOST_COMPACTION_DEFAULTS[key] === value) return null;
    return (near ? [near] : layers).filter((layer) => layer.editable).at(-1) ?? null;
}

/**
 * Uneditable layers can leave conflicts unresolved; callers re-run `detectConflicts` to report
 * remaining conflicts.
 */
export function fixConflicts(
    directory: string,
    repair: Pick<ConflictResult, "conflicts" | "compactionPatch">,
    projectFile?: string,
): string[] {
    const { conflicts, compactionPatch } = repair;
    const ofProject = projectOpenCodeConfigPaths(directory);
    const actions: string[] = [];
    const updatedCompactionKeys = new Map<CompactionKey, boolean>();
    let removedDcpPlugin = false;
    let disabledOmoHooks = false;

    const patchKeys = (["auto", "prune"] as const).filter(
        (key) => compactionPatch[key] !== undefined,
    );

    if (patchKeys.length > 0 || conflicts.dcpPlugin) {
        const layers = readOpenCodeLayers(directory);
        // Pending text per resolved target so the compaction and DCP edits to one file compose,
        // including when two layer paths are symlinks to the same file.
        const pending = new Map<string, string>();

        for (const key of patchKeys) {
            const value = compactionPatch[key] as boolean;
            const target = compactionRepairTarget(layers, key, value, ofProject, projectFile);
            if (!target) continue;
            const text = pending.get(target.target) ?? target.text;
            // A missing or non-object `compaction` is replaced by a block of this key alone: the other can be another file's.
            const fresh = !isRecord(target.config.compaction) && !pending.has(target.target);
            const path = fresh ? ["compaction"] : ["compaction", key];
            pending.set(target.target, setJsoncValue(text, path, fresh ? { [key]: value } : value));
            updatedCompactionKeys.set(key, value);
        }

        if (conflicts.dcpPlugin) {
            for (const layer of layers) {
                if (!layer.editable) continue;
                const text = pending.get(layer.target) ?? layer.text;
                const result = removeJsoncArrayEntries(text, ["plugin"], (entry) => {
                    const name = extractPluginName(entry);
                    return name ? matchesPackageName(name, DCP_PACKAGE_NAMES) : false;
                });
                if (result.removed) {
                    pending.set(layer.target, result.text);
                    removedDcpPlugin = true;
                }
            }
        }

        for (const [target, text] of pending) {
            writeConfig(target, text);
        }
    }

    const hooksToDisable = (
        Object.entries(OMO_CONFLICTING_HOOKS) as Array<[keyof typeof OMO_CONFLICTING_HOOKS, string]>
    )
        .filter(([conflictKey]) => conflicts[conflictKey])
        .map(([, hook]) => hook);

    if (hooksToDisable.length > 0) {
        for (const candidate of omoConfigCandidatePaths(directory)) {
            const document = readConfig(candidate.path);
            if (!document || !document.editable) {
                continue;
            }

            const block = candidate.unified ? document.config["[opencode]"] : document.config;
            const target = isRecord(block) ? block : {};
            const disabledHooks = new Set(asStringArray(target.disabled_hooks));
            const hooksToAdd = hooksToDisable.filter((hook) => !disabledHooks.has(hook));
            if (hooksToAdd.length === 0) {
                continue;
            }

            const hooksPath = candidate.unified
                ? ["[opencode]", "disabled_hooks"]
                : ["disabled_hooks"];
            // `setJsoncValue` cannot add a child to a primitive or array node.
            const replaceBlock = candidate.unified && block !== undefined && !isRecord(block);
            const text = replaceBlock
                ? setJsoncValue(document.text, ["[opencode]"], { disabled_hooks: hooksToAdd })
                : Array.isArray(target.disabled_hooks)
                  ? appendJsoncArrayValues(document.text, hooksPath, hooksToAdd)
                  : setJsoncValue(document.text, hooksPath, hooksToAdd);
            writeConfig(document.target, text);
            disabledOmoHooks = true;
        }
    }

    const auto = updatedCompactionKeys.get("auto");
    if (auto !== undefined) {
        actions.push(auto ? "Enabled auto-compaction" : "Disabled auto-compaction");
    }

    const prune = updatedCompactionKeys.get("prune");
    if (prune !== undefined) {
        actions.push(prune ? "Enabled prune" : "Disabled prune");
    }

    if (removedDcpPlugin) {
        actions.push("Removed opencode-dcp plugin");
    }

    if (disabledOmoHooks) {
        actions.push("Disabled conflicting oh-my-opencode hooks");
    }

    return actions;
}
