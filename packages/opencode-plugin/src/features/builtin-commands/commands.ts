import { MEMORY_MARK_COMMAND, MEMORY_MARK_DESCRIPTION } from "../../shared/memory-mark-command";
import { RECOMP_DESCRIPTION } from "../../shared/recomp-command";
import type { BuiltinCommandConfig } from "./types";

/** One more than the longest array JavaScript has, so no typed line has a word of this number. */
const NO_WORD = 2 ** 32;

/**
 * The template of a command whose hook answers it. OpenCode appends a command's arguments to a
 * template that has no placeholder, then runs each `` !`command` `` and reads each `@file` of the
 * whole, before any hook sees it. A placeholder is filled with the typed word of its number, and
 * with nothing where there is none. This one asks for a word that cannot exist, so what a user
 * types reaches the hook alone.
 */
const handledTemplate = (command: string): string => `${command} $${NO_WORD}`;

/** `compactionOff` says why Eidnara compacts nothing, where it does not. */
export function getEidnaraBuiltinCommands(compactionOff?: string): BuiltinCommandConfig {
    const compactionEnabled = compactionOff === undefined;
    const unavailableInCompactionOff = (command: string) =>
        `Unavailable (${compactionOff}): /${command} manages compacted history.`;

    return {
        "eidnara-status": {
            template: handledTemplate("eidnara-status"),
            description: "Show Eidnara status, pending queue, cache TTL, and debug info",
        },
        "eidnara-recomp": {
            template: handledTemplate("eidnara-recomp"),
            description: compactionEnabled
                ? RECOMP_DESCRIPTION
                : unavailableInCompactionOff("eidnara-recomp"),
        },
        "eidnara-wrapup": {
            template: handledTemplate("eidnara-wrapup"),
            description: compactionEnabled
                ? "Compact older live history while keeping the newest messages raw"
                : unavailableInCompactionOff("eidnara-wrapup"),
        },
        "eidnara-flush": {
            template: handledTemplate("eidnara-flush"),
            description: compactionEnabled
                ? "Force-process all pending Eidnara operations immediately"
                : unavailableInCompactionOff("eidnara-flush"),
        },
        "eidnara-aug": {
            template: handledTemplate("eidnara-aug"),
            description:
                "Augment your prompt with project memory context via context_researcher agent",
        },
        [MEMORY_MARK_COMMAND]: {
            template: handledTemplate(MEMORY_MARK_COMMAND),
            description: MEMORY_MARK_DESCRIPTION,
        },
    };
}
