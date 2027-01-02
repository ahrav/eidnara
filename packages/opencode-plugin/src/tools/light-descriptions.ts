import { EIDNARA_MEMORY_DESCRIPTION, WRITTEN_MEMORY_NOTE } from "./eidnara-memory/constants";
import { LABELED_RESULT_NOTE, STORED_TEXT_NOTE } from "./eidnara-search/constants";

export const EIDNARA_REDUCE_LIGHT_DESCRIPTION = `For eidnara_reduce users, mark spent §N§ outputs discardable; release is QUEUED, not immediate, so content stays visible until space is needed. Newest tags stay protected until they age out. Released content becomes a placeholder; recover it only by rerunning the source or recovery tool, so mark only genuinely finished material. Mark analyzed, redundant, persisted, or merely confirmatory outputs; keep user messages, unresolved errors, unextracted evidence, and exact wording. NEVER blanket-mark a large range: review every tag first.`;

const UNTIL_A_PAUSE =
    "A marked output stays in your requests until the session has paused for longer than the provider's cache lifetime; the next request behind such a pause leaves it out. While a summary that Eidnara made of this session still stands, a full context window releases it too, as soon as the next request.";

/**
 * Either description of `eidnara_reduce` for a session without summaries, where a full window alone releases nothing
 * unless a summary that Eidnara made of the session still stands.
 */
export const untilAPause = (description: string): string =>
    description
        .replace(/It stays fully visible to you until context space .*? if not\./, UNTIL_A_PAUSE)
        .replace(", so content stays visible until space is needed.", `. ${UNTIL_A_PAUSE}`);

export const EIDNARA_NOTE_LIGHT_DESCRIPTION = `For eidnara_note users, write saves, read lists, update changes, and dismiss retires future session notes. In \`<new-notes>\` the characters \`&\`, \`<\` and \`>\` are shown as \`&amp;\`, \`&lt;\` and \`&gt;\`; write them plainly in an \`update\`. No evaluator ships with this plugin: Rust refuses writes and updates that set or change surface_condition unless an external host registered a live evaluator. A scheduled-wake integration may accept a conditioned write as a plain note with scheduling guidance; conditioned updates remain refused.`;

export const EIDNARA_MEMORY_LIGHT_DESCRIPTION = `For eidnara_memory users, create one durable project claim with category and content; revise, archive, or merge claims by opaque object id, or get up to twenty object ids. No token is passed; revise and merge return the survivor's id. list remains memory_classifier-only, so primary agents must NEVER assume bulk-list access. ${WRITTEN_MEMORY_NOTE}`;

/**
 * What `full` has gained by configuration: the words on an action that is allowed, and on a memory kept for one person.
 * The light description is given them too.
 */
export const addedToMemory = (full: string): string =>
    full.startsWith(EIDNARA_MEMORY_DESCRIPTION)
        ? full.slice(EIDNARA_MEMORY_DESCRIPTION.length)
        : "";

export const EIDNARA_SEARCH_LIGHT_DESCRIPTION = `For eidnara_search users, search the project's durable memories served by the memory daemon, including rejected-approach warnings, and the summaries of this session, also those that have left your context. A query that is entirely memory object ids (\`mem_<32hex>\`) resolves those memories directly; other queries rank by text. ${LABELED_RESULT_NOTE} ${STORED_TEXT_NOTE} A lagging or absent daemon is reported in the result.`;
