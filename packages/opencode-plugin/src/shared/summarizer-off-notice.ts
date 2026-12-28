import { existsSync, mkdirSync } from "node:fs";
import { dirname, join } from "node:path";
import { isCompactionEnabled } from "../config/agent-disable";
import { normalizeSummarizerChain, SUMMARIZER_DISABLED } from "../config/fold-authority";
import { writeFileAtomicSync } from "./atomic-file";
import { getEidnaraStorageDir } from "./data-path";
import { getHarness } from "./harness";
import { log } from "./logger";
import {
    isSummarizerTurnedOff,
    MESSAGES_WAIT_WHILE_OFF,
    memoryAutoCaptureEnabled,
} from "./memory-capture";
import { KEEP_ANSWER, SETUP_FOR_OPENCODE } from "./setup-answers";

type NoticeConfig = Parameters<typeof memoryAutoCaptureEnabled>[0] &
    Parameters<typeof isCompactionEnabled>[0] & {
        enabled?: boolean;
        memory_reviewer?: { enabled?: boolean; model?: string };
    };

/**
 * What `history_summarizer.disable: true` ends for a user whose file names a model as well, or one for the review alone. Releases up to
 * `eidnara-2026.12.27.2` did not read the key, so an old one ends the summaries with the update. `undefined` where it
 * ends nothing.
 */
export function summarizerOffNotice(config: NoticeConfig): string | undefined {
    if (config.enabled === false || !isSummarizerTurnedOff(config)) return undefined;
    const block = config.history_summarizer as Record<string, unknown>;
    const history_summarizer = { ...block, disable: false };
    const hasChain = normalizeSummarizerChain(history_summarizer).length > 0;
    const { memory, memory_reviewer: reviewer } = config;
    const reviewed = reviewer?.enabled && memory?.enabled !== false;
    const off = [
        ...(isCompactionEnabled({ ...config, history_summarizer })
            ? ["summarizes no session"]
            : []),
        ...(hasChain && memoryAutoCaptureEnabled(config)
            ? ["takes no memory from new messages"]
            : []),
        ...(reviewed && (hasChain || reviewer.model) ? ["reviews no memory"] : []),
    ];
    if (off.length === 0) return undefined;
    const all = [off.slice(0, -1).join(", "), off.at(-1)].filter(Boolean).join(" and ");
    const isPi = getHarness() === "pi";
    const compacts = isPi
        ? "Pi compacts by itself unless you turned that off in its own settings."
        : `OpenCode's own compaction stays off where setup turned it off: run ${SETUP_FOR_OPENCODE} and answer \`${KEEP_ANSWER}\`, or type /compact in a long session.`;
    return (
        `${SUMMARIZER_DISABLED} in your eidnara.jsonc. Earlier releases did not read that key, and this one does: ` +
        `Eidnara ${all}. ${compacts} ` +
        (memoryAutoCaptureEnabled(config) ? `${MESSAGES_WAIT_WHILE_OFF} ` : "") +
        `To have the summarizer back, take the key out and restart ${isPi ? "Pi" : "OpenCode"}.` +
        (reviewed && reviewer.model
            ? " To have the review alone, take the summarizer's models out in place of the key."
            : "")
    );
}

/** The files of the notices that this process has shown, or is showing. */
const told = new Set<string>();

/**
 * Hands `notice` to `show` once for a user and harness, whatever is started later: a file in Eidnara's storage says that
 * it was shown, as the answer does. It is not where `show` answers false or throws, and then a later call tries again.
 * Where the file cannot be written, the next process shows the notice once more.
 */
export function tellSummarizerOff(
    notice: string | undefined,
    show: (notice: string) => boolean,
): boolean {
    if (notice === undefined) return false;
    const file = join(getEidnaraStorageDir(), "notices", `summarizer-off-${getHarness()}`);
    if (told.has(file) || existsSync(file) || !show(notice)) return false;
    told.add(file);
    try {
        mkdirSync(dirname(file), { recursive: true, mode: 0o700 });
        writeFileAtomicSync(file, "");
    } catch (error) {
        log(
            `[eidnara] notice not recorded as shown: ${error instanceof Error ? error.name : typeof error}`,
        );
    }
    return true;
}
