import { lstatSync, readlinkSync, statSync } from "node:fs";
import { dirname, resolve } from "node:path";

import { type JSONVisitor, visit } from "jsonc-parser";

import { parseConfigJsonc, parseJsoncTree, repeatedKeyPaths } from "../shared/jsonc-parser";
import { isRecord } from "../shared/record-type-guard";
import { readRegularFileBytesSync } from "../shared/regular-file";
import { CHOOSE_MODEL_ANSWER } from "../shared/setup-answers";
import { deadLink, MAX_CONFIG_TIER_BYTES } from "./config-paths";
import { modelName } from "./model-name";
import { redactConfigIssuePath } from "./schema/issue-path";

export { findTierFile, isMissingTier, leadsNowhere } from "./config-paths";

export type ConfigAdmission = { status: "admitted" } | { status: "unresolved"; reason: string };

const CHAIN_MODEL_KEYS = ["module_model", "model"] as const;
const CHAIN_FALLBACK_KEYS = ["module_fallback_models", "fallback_models"] as const;
const AUTHORITY_BLOCKS: readonly string[] = ["history_summarizer", "compaction"];

export function hasVariableReference(text: string): boolean {
    return text.includes("{env:") || text.includes("{file:");
}

export function literalChainModel(value: unknown): string | undefined {
    if (typeof value !== "string") return undefined;
    const model = modelName(value);
    return model === "" || hasVariableReference(model) ? undefined : model;
}

/** The user's own word against the summarizer, as every notice of it names the key. */
export const SUMMARIZER_DISABLED = "history_summarizer.disable is true";
export const SUMMARIZER_DISABLED_NOTICE = `${SUMMARIZER_DISABLED}: no history is folded, no memory is taken from new messages, and none is reviewed. The harness's own compaction may be off as well.`;

/** The two keys of `block` that name the first model of its chain and the others. */
function chainKeys(block: Record<string, unknown>): [first: string, others: string] {
    return literalChainModel(block.module_model) !== undefined
        ? ["module_model", "module_fallback_models"]
        : ["model", "fallback_models"];
}

/** The models that a loaded `history_summarizer` names, each with the key that names it; none where its `disable` is true. */
export function summarizerChainByKey(block: unknown): Map<string, string> {
    const chain = new Map<string, string>();
    if (!isRecord(block) || block.disable === true) return chain;
    const [first, others] = chainKeys(block);
    const rest = block[others];
    const values = [
        [first, block[first]] as const,
        ...(Array.isArray(rest) ? rest : [rest]).map((value) => [others, value] as const),
    ];
    for (const [key, value] of values) {
        const model = literalChainModel(value);
        if (model !== undefined && !chain.has(model)) chain.set(model, key);
    }
    return chain;
}

/** The models of {@link summarizerChainByKey}, in the order in which they are asked. */
export const normalizeSummarizerChain = (block: unknown): string[] => [
    ...summarizerChainByKey(block).keys(),
];

/** Whether `block` names a model that counts once its `disable` is out. */
export const namesModel = (block: unknown): boolean =>
    isRecord(block) && normalizeSummarizerChain({ ...block, disable: false }).length > 0;

/** Why `block` leaves the chain empty; `undefined` where it names a model. */
export function emptyChainCause(block: unknown): string | undefined {
    if (normalizeSummarizerChain(block).length > 0) return undefined;
    return isRecord(block) && block.disable === true
        ? SUMMARIZER_DISABLED
        : "no summarizer model is configured";
}

function writtenTierRejections(written: unknown): string[] {
    if (!isRecord(written)) return ["the user tier is not a JSON object"];
    const rejections: string[] = [];
    const blockKeys = AUTHORITY_BLOCKS.flatMap((block) => {
        const value = written[block];
        return isRecord(value) ? Object.keys(value) : [];
    });
    if ([...Object.keys(written), ...blockKeys].some(hasVariableReference)) {
        rejections.push("a user-tier key holds a {env:} or {file:} reference");
    }
    for (const block of AUTHORITY_BLOCKS) {
        if (block in written && !isRecord(written[block])) {
            rejections.push(`${block} in the user tier is not an object`);
        }
    }
    const compaction = written.compaction;
    for (const key of ["enabled", "edits"]) {
        if (isRecord(compaction) && key in compaction && typeof compaction[key] !== "boolean") {
            rejections.push(`compaction.${key} is not a literal boolean`);
        }
    }
    const summarizer = written.history_summarizer;
    if (!isRecord(summarizer)) return rejections;
    if ("disable" in summarizer && typeof summarizer.disable !== "boolean") {
        rejections.push("history_summarizer.disable is not a literal boolean");
    }
    for (const key of CHAIN_MODEL_KEYS) {
        if (key in summarizer && typeof summarizer[key] !== "string") {
            rejections.push(`history_summarizer.${key} is not a string`);
        }
    }
    for (const key of CHAIN_FALLBACK_KEYS) {
        const value = summarizer[key];
        const valid =
            value === undefined ||
            typeof value === "string" ||
            (Array.isArray(value) && value.every((item) => typeof item === "string"));
        if (!valid) {
            rejections.push(`history_summarizer.${key} is not a string or an array of strings`);
        }
    }
    return rejections;
}

const CHAIN_KEYS: readonly string[] = [...CHAIN_MODEL_KEYS, ...CHAIN_FALLBACK_KEYS];
// `model_reference` in `crates/daemon/src/config.rs` reads these keys and
// `memory.statement_reading.model` from the written file and ignores a value that holds a
// reference, so the loader leaves such a value unset as well.
const REVIEWER_MODEL_KEYS: readonly string[] = ["model", "stage1_model", "classifier"];
// Each mode key with its schema default, which is the value the daemon keeps for a reference.
const REVIEWER_MODE_DEFAULTS: ReadonlyMap<string, string> = new Map([
    ["apply", "contest"],
    ["review", "session"],
]);

interface ExcludedValue {
    offset: number;
    length: number;
    /** Absent where the key's own check gives it. */
    warning?: string;
    /** The literal written in the value's place: empty for a model key, the default for a mode key. */
    replacement: string;
}

/** The written model values the loader leaves unset before variable substitution, each with its warning. */
function excludedModelValues(rawText: string): ExcludedValue[] {
    const spans: ExcludedValue[] = [];
    visit(rawText, {
        onLiteralValue: (value, offset, length, _line, _column, pathSupplier) => {
            if (typeof value !== "string") return;
            const [block, key, index, ...rest] = pathSupplier();
            const chainValue =
                block === "history_summarizer" &&
                CHAIN_KEYS.includes(String(key)) &&
                (index === undefined || typeof index === "number") &&
                rest.length === 0;
            if (chainValue && literalChainModel(value) === undefined) {
                spans.push({
                    offset,
                    length,
                    warning: `Ignoring a history_summarizer.${String(key)} value: summarizer chain keys take a literal, non-blank model id without {env:} or {file:} references.`,
                    replacement: "",
                });
            }
            // `takeUnreadTransientTools` judges the text as written, and gives the one warning on this block.
            if (block === "retention" && hasVariableReference(value)) {
                spans.push({ offset, length, replacement: "" });
            }
            const reviewerModel =
                block === "memory_reviewer" &&
                REVIEWER_MODEL_KEYS.includes(String(key)) &&
                index === undefined;
            if (reviewerModel && hasVariableReference(value)) {
                spans.push({
                    offset,
                    length,
                    warning: `Ignoring a memory_reviewer.${String(key)} value: the key takes a literal provider/model reference without {env:} or {file:} references.`,
                    replacement: "",
                });
            }
            // The daemon reads both modes as literals and keeps its default for a value that holds a reference, so the loader writes that default in the value's place.
            const modeDefault =
                block === "memory_reviewer" && index === undefined
                    ? REVIEWER_MODE_DEFAULTS.get(String(key))
                    : undefined;
            if (modeDefault !== undefined && hasVariableReference(value)) {
                spans.push({
                    offset,
                    length,
                    warning: `Ignoring a memory_reviewer.${String(key)} value: the key takes a literal mode without {env:} or {file:} references.`,
                    replacement: modeDefault,
                });
            }
            const readingModel =
                block === "memory" &&
                key === "statement_reading" &&
                index === "model" &&
                rest.length === 0;
            if (readingModel && hasVariableReference(value)) {
                spans.push({
                    offset,
                    length,
                    warning:
                        "Ignoring a memory.statement_reading.model value: the key takes a literal provider/model reference without {env:} or {file:} references.",
                    replacement: "",
                });
            }
        },
    });
    return spans;
}

/**
 * The text of a tier file as the plugins use it, and why the daemon refuses the whole file, if it does: it takes UTF-8
 * alone, and it follows no symbolic link in the place of a project's file (`FinalLink` in
 * `crates/daemon/src/config.rs`). The refusal withdraws the fold authority and, where the user's `principal` holds a U+FFFD, the
 * whole load (`lostPrincipal`). Else the other settings stay in force here, so a switch that the file turns off is off in
 * the plugin. `unreadBeside` is the line on an `eidnara.json` beside an `eidnara.jsonc` that is not refused so,
 * `undefined` where `unreadBesideLine` finds both names to lead to one file. The loaders drop it where the text gives no JSON object
 * as it is written: memory is off whole then, and the load says so.
 */
export function readTierFile(
    path: string,
    tier: "user" | "project",
): { rawText: string; rejections: string[]; unreadBeside?: string } {
    const bytes = readTierBytes(path, tier);
    const rejections: string[] = [];
    try {
        new TextDecoder("utf-8", { fatal: true }).decode(bytes);
    } catch {
        rejections.push("not valid UTF-8, so Eidnara's daemon does not read it");
    }
    if (tier === "project" && lstatSync(path).isSymbolicLink()) {
        rejections.push(
            "a symbolic link in the place of a project's file, so Eidnara's daemon does not read it",
        );
    }
    const unreadBeside = rejections.length === 0 ? unreadBesideLine(path) : undefined;
    return { rawText: bytes.toString("utf8"), rejections, unreadBeside };
}

/** A file behind a link without a target does not read; the error says which link that is and what to do. */
function readTierBytes(path: string, tier: "user" | "project"): Buffer {
    try {
        return readRegularFileBytesSync(path, MAX_CONFIG_TIER_BYTES);
    } catch (error) {
        const absent = (error as NodeJS.ErrnoException).code === "ENOENT";
        const link = absent ? deadLink(path) : undefined;
        if (link === undefined) throw error;
        // The daemon follows no link in the place of a project's file, so a mended one would be refused too.
        const mend =
            tier === "project" && link === path ? "Put the file itself in its place" : "Mend it";
        const sentence = `ENOENT: the link ${link} has no target. ${mend}, or remove it if this file is to set nothing`;
        throw Object.assign(new Error(sentence), { code: "ENOENT" });
    }
}

/**
 * The line where anything stands at the `eidnara.json`, a link that leads nowhere too, unless both names lead to one file: its
 * settings are in force then. A look that fails refuses nothing. None follows a link of the `eidnara.json`, whose target can be on a
 * disk that does not answer: the text of each link is compared by name, as it is written where a `..` or a last `/` or `/.` leaves
 * the name to the disk, and not at all where it is no UTF-8. So names that meet by a further link or by such a text can keep the line.
 * Where no name is in force, `takeNameWarnings` opens the user's `eidnara.json` behind this line where it is no link, looks whether
 * it writes a `principal`, and takes nothing else.
 */
function unreadBesideLine(path: string): string | undefined {
    if (!path.endsWith(".jsonc")) return undefined;
    const beside = path.slice(0, -1);
    try {
        const entry = lstatSync(beside, { bigint: true });
        const read = statSync(path, { bigint: true });
        const names = linkedNames(beside);
        if (entry.dev === read.dev && entry.ino === read.ino) return undefined;
        if (linkedNames(path).some((name) => names.includes(name))) return undefined;
        return `${path}: the eidnara.json beside it is not read. Move what it sets into this file.`;
    } catch {
        return undefined;
    }
}

function linkedNames(path: string): string[] {
    try {
        const text = readlinkSync(path);
        if (text.includes("\uFFFD")) return [path];
        return [path, /(^|\/)\.\.(\/|$)|\/\.?$/.test(text) ? text : resolve(dirname(path), text)];
    } catch {
        return [path];
    }
}

/** So many repeated keys of a file are told of, as at the daemon (`TOLD_REPEATS`). A project's file can hold any number. */
const TOLD_REPEATS = 8;

/** Whoever writes a second "memory" to turn one switch off loses the first, or is not heard where theirs stands ahead. */
function repeatedKeyWarnings(rawText: string): string[] {
    const keys = repeatedKeyPaths(parseJsoncTree(rawText)).map((path) =>
        redactConfigIssuePath(path).join("."),
    );
    return [...new Set(keys)]
        .slice(0, TOLD_REPEATS)
        .map(
            (key) =>
                `${key} stands more than once. Only the last one counts, and nothing of the others does.`,
        );
}

/** Throws where the text is no JSONC, as its parse behind this does. */
export function screenProjectTier(rawText: string): ReturnType<typeof screenUserTier> {
    return { text: rawText, unread: false, rejections: [], warnings: repeatedKeyWarnings(rawText) };
}

/** What the daemon's JSON reader takes. Its own test and the loaders' go by `__fixtures__/tier-nesting.json`. */
const MAX_TIER_NESTING = 127;

/**
 * Throws for a tier with more open containers than the daemon reads. A parse recurses in each of them, so this stands
 * ahead of the first one and ends at the first container past the bound. OpenCode's own files have no such bound.
 *
 * A user's tier is counted a second time behind the replacement of its tokens, since a token outside a string can bring
 * containers with it. The parser takes such a token's first brace for a container ahead of that: `tokenBraces`, 1 where a
 * token can stand, lets it pass there, and the second count has the exact bound.
 */
export function checkNesting(tierText: string, tokenBraces = 0): void {
    const opens: JSONVisitor["onObjectBegin"] = (_offset, _length, _line, _column, path) => {
        // The path of a container has one part for each container around it.
        if (path().length >= MAX_TIER_NESTING + tokenBraces)
            throw new Error(`nested deeper than ${MAX_TIER_NESTING} levels`);
    };
    visit(tierText, { onObjectBegin: opens, onArrayBegin: opens });
}

export function screenUserTier(rawText: string): {
    text: string;
    /** Whether `rawText` is no JSONC as it is written. The daemon replaces no token, so it reads nothing of such a file. */
    unread: boolean;
    rejections: string[];
    warnings: string[];
} {
    let written: unknown;
    try {
        written = parseConfigJsonc(rawText);
    } catch {
        return {
            text: rawText,
            unread: true,
            rejections: ["the user tier is not valid JSONC before variable substitution"],
            warnings: [],
        };
    }
    let text = rawText;
    const warnings = repeatedKeyWarnings(rawText);
    for (const { offset, length, warning, replacement } of excludedModelValues(rawText).reverse()) {
        text = `${text.slice(0, offset)}${JSON.stringify(replacement)}${text.slice(offset + length)}`;
        if (warning !== undefined) warnings.push(warning);
    }
    return { text, unread: false, rejections: writtenTierRejections(written), warnings };
}

export function rejectedAuthorityKeys(paths: readonly (readonly PropertyKey[])[]): string[] {
    return paths
        .filter((path) => path.length === 2 && AUTHORITY_BLOCKS.includes(String(path[0])))
        .map((path) => `a prototype-pollution key inside ${String(path[0])}`);
}

/** A refused tier still contributes its settings outside `AUTHORITY_BLOCKS`. */
export function withoutAuthorityBlocks(written: Record<string, unknown>): Record<string, unknown> {
    return Object.fromEntries(
        Object.entries(written).filter(([key]) => !AUTHORITY_BLOCKS.includes(key)),
    );
}

/**
 * What a loader says of a configuration that the daemon refuses. The hosts show it at the start, and doctor among the
 * warnings. The reason comes last, since a host cuts a long text. It promises nothing of the host's own compaction, which
 * setup turns off in OpenCode.
 */
export function unresolvedConfigurationWarning(reason: string): string {
    return (
        "configuration unresolved. While it is refused, Eidnara folds no new session, and a folded one may get no new " +
        "summary; its daemon can go by older settings or the defaults. If the file gives no JSON object, memory can be off for " +
        `new sessions. (${reason})`
    );
}

/** The plugin withdraws its own fold authority alone. The daemon keeps the one that a session has already. */
export function withdrawUnresolvedFoldAuthority(
    config: { compaction?: { enabled?: boolean; edits?: boolean } },
    admission: ConfigAdmission,
): string[] {
    if (admission.status === "admitted") return [];
    config.compaction = { ...config.compaction, enabled: false, edits: false };
    return [unresolvedConfigurationWarning(admission.reason)];
}

export type FoldAuthority =
    | { kind: "eidnara"; reason: string }
    | { kind: "native"; reason: string; disabled?: true }
    | { kind: "unresolved"; reason: string };

export function foldAuthorityOf(load: {
    config: { enabled?: unknown; compaction?: unknown; history_summarizer?: unknown };
    admission: ConfigAdmission;
}): FoldAuthority {
    if (load.admission.status === "unresolved") {
        return { kind: "unresolved", reason: load.admission.reason };
    }
    if (load.config.enabled === false) {
        return { kind: "native", reason: "Eidnara is disabled (`enabled: false`)", disabled: true };
    }
    const cause = emptyChainCause(load.config.history_summarizer);
    if (cause === SUMMARIZER_DISABLED) {
        return {
            kind: "native",
            reason: `${cause}: no memory is taken from new messages or reviewed either, and OpenCode's own compaction may be off as well`,
            disabled: true,
        };
    }
    if (cause !== undefined) return { kind: "native", reason: cause };
    if (isRecord(load.config.compaction) && load.config.compaction.enabled === false) {
        return { kind: "native", reason: "compaction.enabled is false" };
    }
    const chain = normalizeSummarizerChain(load.config.history_summarizer);
    return { kind: "eidnara", reason: `summarizer chain: ${chain.join(", ")}` };
}

/**
 * Why Eidnara compacts nothing, as both harnesses say it, and `undefined` where it does. A refusal's reason holds the
 * file's path, and these texts reach the log and Pi's session, so the path stays with the doctor, the notice at the
 * start and the status' section "Fold Authority". The reason of a summarizer that is turned off names OpenCode, so here
 * its key stands alone.
 */
export function compactionOffText({ kind, reason }: FoldAuthority): string | undefined {
    if (kind === "eidnara") return undefined;
    if (kind === "unresolved") return "the configuration is refused; see `eidnara doctor`";
    if (reason.startsWith(SUMMARIZER_DISABLED)) return SUMMARIZER_DISABLED;
    if (reason !== emptyChainCause({})) return reason;
    return `${reason}; run \`eidnara setup\`, answer \`${CHOOSE_MODEL_ANSWER}\`, and restart`;
}

export function describeFoldAuthority(authority: FoldAuthority): string {
    switch (authority.kind) {
        case "eidnara":
            return `Eidnara folds (${authority.reason})`;
        case "native":
            return authority.disabled
                ? `Eidnara does not fold (${authority.reason})`
                : `OpenCode's native compaction folds (${authority.reason})`;
        case "unresolved":
            return `unresolved (${authority.reason})`;
    }
}
