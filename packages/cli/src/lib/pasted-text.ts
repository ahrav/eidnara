import {
    type ConfigAdmission,
    type EidnaraPluginConfig,
    loadUserTierConfigText,
} from "@eidnara/opencode/config";
import {
    eidnaraUserConfigBasePath,
    MAX_CONFIG_TIER_BYTES,
} from "@eidnara/opencode/config/config-paths";
import { emptyChainCause, normalizeSummarizerChain } from "@eidnara/opencode/config/fold-authority";
import { memorySwitchIn } from "@eidnara/opencode/config/project-security";
import {
    StatementReadingModelSchema,
    shownFilePath,
} from "@eidnara/opencode/config/schema/eidnara";
import { getEidnaraStorageDir } from "@eidnara/opencode/shared/data-path";
import { detectConfigFile, parseConfigJsonc } from "@eidnara/opencode/shared/jsonc-parser";
import { memoryAutoCaptureEnabled } from "@eidnara/opencode/shared/memory-capture";
import { isRecord } from "@eidnara/opencode/shared/record-type-guard";
import { readRegularFileSync } from "@eidnara/opencode/shared/regular-file";
import { readConfigurationTier } from "./configuration-tier";
import type { PromptIO } from "./prompts";
import type { UserConfig } from "./user-config";

const KEY = "memory.pasted_text.enabled";
/** Whose word each line is: a daemon that runs can have read other files, and doctor does not ask it. */
const BY_THE_FILES = "Pasted blocks, by the files that doctor reads:";

type Settings = Pick<EidnaraPluginConfig, "enabled" | "memory" | "host"> & {
    /** Read by the chain rule alone, which takes any shape. */
    history_summarizer?: unknown;
};

/**
 * What `document` holds at the key as it is written, since the daemon expands no `{env:}` and no `{file:}`;
 * or `misshapen`, the parent of the key that is there and is no object.
 */
function writtenKey(document: unknown): { value?: unknown; misshapen?: string } {
    const memory = isRecord(document) ? document.memory : undefined;
    if (memory !== undefined && !isRecord(memory)) return { misshapen: "memory" };
    const block = memory?.pasted_text;
    if (block !== undefined && !isRecord(block)) return { misshapen: "memory.pasted_text" };
    return { value: block?.enabled };
}

/**
 * What doctor says of the memory switches that the file at `path` turns off as it is written, and `undefined` where it
 * turns off none. It tells what the file holds and not what counts in the end.
 */
export function describeSwitchesOff(path: string, tier: "user" | "project"): string | undefined {
    const { written } = readConfigurationTier(path, tier);
    const memory = isRecord(written.memory) ? written.memory : {};
    const inject = isRecord(memory.auto_inject) ? memory.auto_inject : {};
    const switches = {
        "memory.enabled": memory.enabled,
        "memory.auto_inject.enabled": inject.enabled,
        "memory.auto_promote": memory.auto_promote,
        "memory.auto_capture": memory.auto_capture,
    };
    const off = Object.entries(switches).filter(([, value]) => value === false);
    return off.length === 0
        ? undefined
        : `Memory switches: ${shownFilePath(path)} holds ${off.map(([key]) => `${key}: false`).join(" and ")}.`;
}

/**
 * What both doctors say where one of `files` writes `memory.enabled: false`: each such file, in their order, and what
 * follows for a session. It goes by the files alone, and one that is not read whole says nothing here.
 */
export function describeMemoryOff(
    files: readonly { path: string; label: "user" | "project" }[],
): string | undefined {
    const off = files.filter(
        ({ path, label }) =>
            memorySwitchIn(readConfigurationTier(path, label).written, "enabled") === false,
    );
    if (off.length === 0) return undefined;
    const named = off.map(({ path }) => shownFilePath(path)).join(" and in ");
    return `Memory is off for this project: memory.enabled is false in ${named}. A new session here is given no project memory and stores none.`;
}

/**
 * What OpenCode's doctor says of the project's file that it looked for at `base`: that none is there, or what the one at
 * `path` writes of the memory switch. Below a checkout's root there are two of them, and no word here says which one decides.
 */
export function describeProjectFile(base: string, path: string | undefined): string {
    if (path === undefined)
        return `No project Eidnara config found at ${shownFilePath(`${base}.jsonc`)}`;
    const { written, refusal } = readConfigurationTier(path, "project");
    const value = memorySwitchIn(written, "enabled");
    const said =
        refusal !== undefined
            ? "is not read whole, so doctor cannot say what it writes of memory.enabled"
            : typeof value === "boolean"
              ? `writes memory.enabled: ${value}`
              : "writes neither true nor false at memory.enabled";
    return `Project file ${shownFilePath(path)} ${said}.`;
}

/**
 * The user's word on the key as the daemon reads it, from the user's own file. A missing file says no.
 */
function writtenConsent(): { readonly on: boolean } | { readonly unreadable: string } {
    const base = eidnaraUserConfigBasePath();
    const found = base === undefined ? undefined : detectConfigFile(base);
    if (found === undefined || found.format === "none") return { on: false };
    try {
        const text = readRegularFileSync(found.path, MAX_CONFIG_TIER_BYTES);
        return { on: writtenKey(parseConfigJsonc(text)).value === true };
    } catch {
        return { unreadable: shownFilePath(found.path) };
    }
}

/**
 * Why a new message gives the daemon no pasted block, whatever the key says. It takes one only from a
 * message that capture sends, once a model has read that message; it asks the first model of the chain,
 * and none behind a first one that it cannot use. What was read before can still be kept.
 */
function obstacle(config: Settings): string | undefined {
    if (config.enabled === false) return "enabled is false";
    if (!memoryAutoCaptureEnabled(config)) {
        return "memory.enabled, memory.auto_promote or memory.auto_capture is false";
    }
    const cause = emptyChainCause(config.history_summarizer);
    if (cause !== undefined) return cause;
    const [model] = normalizeSummarizerChain(config.history_summarizer);
    return StatementReadingModelSchema.safeParse(model).success
        ? undefined
        : "the first summarizer model is no provider/model reference that the daemon can use";
}

/**
 * What `eidnara doctor` says of the key, by the files at its own paths. `inHarness` is what the
 * harness's own settings put in the way, as far as doctor reads them.
 */
export function describePastedText(
    loaded: { config: Settings; admission: ConfigAdmission } | undefined,
    inHarness?: string,
): string {
    if (loaded === undefined || loaded.admission.status === "unresolved") {
        return `${BY_THE_FILES} cannot tell: the Eidnara config does not load.`;
    }
    const consent = writtenConsent();
    if ("unreadable" in consent) {
        return `${BY_THE_FILES} no new one is kept: the daemon does not read ${consent.unreadable}.`;
    }
    const reason = obstacle(loaded.config) ?? inHarness;
    if (consent.on) {
        return reason === undefined
            ? `${BY_THE_FILES} ${KEY} is true, so fenced blocks of new messages can be kept for search.`
            : `${BY_THE_FILES} ${KEY} is true, but new messages give none: ${reason}.`;
    }
    const hint =
        reason === undefined
            ? `With ${KEY}: true in your user configuration, fenced blocks of new messages can be kept for search`
            : `${KEY} is not true in your user configuration, and new messages would give none: ${reason}`;
    return `${BY_THE_FILES} no new one is kept. ${hint}. One that was kept before stays.`;
}

/** Where the daemon of this configuration keeps what it stores. */
function storesDirectory(config: Settings): string {
    if (config.host?.connection_file !== undefined)
        return "the data directory of the daemon that host.connection_file names";
    try {
        return shownFilePath(getEidnaraStorageDir());
    } catch {
        return "Eidnara's data directory";
    }
}

/**
 * Setup's question, behind the summarizer. A yes is consent to keep the user's text word for word and
 * without an end, so Enter is no. Both answers are written, and a key that is in the file is not asked
 * about again. `undefined` leaves the file as it is: for such a key, where a parent of the key is no
 * object, where no block would be kept whatever the answer, without a terminal, and where the loaders
 * refuse the file, also by its size. The caller writes the answer into `user` alone. `model` is the
 * summarizer model that this run writes, `null` where it removes the chain; without one the chain of
 * the file counts.
 */
export async function askPastedText(
    io: Pick<PromptIO, "confirm" | "interactive" | "log">,
    user: UserConfig,
    model: string | null | undefined,
): Promise<boolean | undefined> {
    // What stands in the file is said first, also of a file that the loaders refuse: the summarizer that this run writes
    // can be what cures it.
    const file = shownFilePath(user.path);
    const { value, misshapen } = writtenKey(user.document);
    if (misshapen !== undefined) {
        io.log.message(
            `Pasted blocks: ${misshapen} in ${file} is no object, so setup does not ask about them and leaves it as it is. Correct ${misshapen}, then run setup again.`,
        );
        return undefined;
    }
    if (value !== undefined) {
        io.log.message(
            `Pasted blocks: ${KEY} is ${value === true ? "on" : "off"} in ${file}, and setup leaves it so. \`eidnara doctor\` says whether they can be kept.`,
        );
        return undefined;
    }
    const text = user.text ?? "{}";
    if (Buffer.byteLength(text) > MAX_CONFIG_TIER_BYTES) return undefined;
    const { config, admission } = loadUserTierConfigText(user.path, text);
    if (admission.status === "unresolved") return undefined;
    const history_summarizer = model === null ? undefined : { model };
    const planned = model === undefined ? config : { ...config, history_summarizer };
    if (obstacle(planned) !== undefined || io.interactive === false) return undefined;
    io.log.message(
        [
            "Eidnara can keep the fenced blocks (```) of your messages, such as a pasted log, so that a later session can find them.",
            "Kept: at most four blocks a message, and of each up to 1,024 bytes together with the paragraph before it. A block with no paragraph before it is not kept. A yes can also keep blocks of messages that you sent already and that Eidnara has not finished with.",
            "Secrets: known ones are taken out first. Others can remain.",
            `To turn it off: set ${KEY} to false in ${file}. No new block is kept then, and none is erased. A save that is under way can still finish. A message that asks not to keep a block does not stop this.${
                config.host?.connection_file === undefined
                    ? ""
                    : " The daemon that host.connection_file names goes by the user file of its own environment: your answer, and a later false, count only if that is this file."
            }`,
            "Who reads one: no block goes to the agent by itself. It gets one by a search, or by its id. The list of memories shows how each one starts. Where Pi ran with `--mode json`, the answer with that list stands in the session's file, and goes along when that session is shared or exported. If you turn on memory review, its model can read one as well.",
            `Where: in ${storesDirectory(config)}. Your answer holds for all projects, in OpenCode and in Pi. A block is found in its own project alone. It stays without an end, also when its session is deleted; Eidnara's README says what you can erase and how, under Erasing one memory.`,
            "In our tests on long projects, where every paste had a fence, about 8 of 10 questions about earlier sessions were answered right with it, and about 7 of 10 without.",
        ].join("\n  • "),
    );
    return io.confirm("Keep pasted blocks for later search?", false);
}

/** Puts the answer into `config`, the user's document that setup is about to write, and in place of no other value. */
export function setPastedText(config: Record<string, unknown>, keep: boolean | undefined): void {
    if (keep === undefined || writtenKey(config).misshapen !== undefined) return;
    const memory = isRecord(config.memory) ? config.memory : {};
    const block = isRecord(memory.pasted_text) ? memory.pasted_text : {};
    block.enabled = keep;
    memory.pasted_text = block;
    config.memory = memory;
}
