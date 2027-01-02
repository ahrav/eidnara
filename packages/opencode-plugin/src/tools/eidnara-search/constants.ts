export const EIDNARA_SEARCH_TOOL_NAME = "eidnara_search";

/** `memory` is the project memories served by the memory daemon, `session` the summaries it stores of this session. */
export const SEARCH_SOURCES = ["memory", "session"] as const;

export const LIMIT_DESCRIPTION =
    "Maximum results to return, summaries of this session among them (default: 10 memories and 3 summaries)";

/** What the renderer's `trust=[labeled]` and `trust=[stale]` tags and its `source=eidnara_memory` field say of a result. The full and the light description both carry it. */
export const LABELED_RESULT_NOTE = `A result tagged \`trust=[labeled]\` is kept for search and has no line of its own in \`<project-memory>\`: it was never approved for that block, or was later replaced, ended, disputed or marked stale. The tag does not say who wrote the result: a labeled result can hold the user's own words. \`source=eidnara_memory\` in a result's header says that the result is recorded as a note that an agent wrote with the memory tool, whatever its first words say. A result tagged \`trust=[stale]\` is a rule that was marked stale: it no longer holds, so do not follow it.`;

/** What tells stored text in a result from the tool's own words. The full and the light description both carry it. */
export const STORED_TEXT_NOTE =
    "Stored text stands as it is stored between `<stored>` and `</stored>`, or between `<stored-2>` and `</stored-2>` and so on where the memories or the summaries in an answer hold such marks themselves. Every line that opens outside the marks opens with words of this tool.";

/** What a row of the plugin's own scan says of its label. */
export const LABELED_ROW_NOTE = "(kept for search; no line of its own in <project-memory>)";

/** What such a row says instead where the daemon named it as marked stale. */
export const STALE_ROW_NOTE = "(marked stale: it no longer holds)";

export const EIDNARA_SEARCH_DESCRIPTION = `Your long-term recall for this project — search the project's durable memories and the summaries of this session, not just what's currently visible.

Reach for it when something feels familiar but isn't in view: "did we solve this before?", "what did we reject?", "what's our convention or rule for X?". Rejected-approach memories are searchable warnings. A query that is entirely memory object ids (\`mem_<32hex>\`) resolves those memories directly; a numeric id is ordinary search text.

${LABELED_RESULT_NOTE} ${STORED_TEXT_NOTE}

Sources: memory — project memories served by the memory daemon; session — summaries of this session's earlier messages, also those that have left your context. A lagging or absent daemon is reported in the result.`;
