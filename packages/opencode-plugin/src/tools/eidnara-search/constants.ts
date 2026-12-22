export const EIDNARA_SEARCH_TOOL_NAME = "eidnara_search";

/** What the renderer's `trust=[labeled]` tag says of a result. The full and the light description both carry it. */
export const LABELED_RESULT_NOTE = `A result tagged \`trust=[labeled]\` is kept for search and has no line of its own in \`<project-memory>\`: it was never approved for that block, or was later replaced, ended, disputed or marked stale. The tag does not say who wrote the result: a labeled result can hold the user's own words.`;

export const EIDNARA_SEARCH_DESCRIPTION = `Your long-term recall for this project — search the project's durable memories, not just what's currently visible.

Reach for it when something feels familiar but isn't in view: "did we solve this before?", "what did we reject?", "what's our convention or rule for X?". Rejected-approach memories are searchable warnings. A query that is entirely memory object ids (\`mem_<32hex>\`) resolves those memories directly; a numeric id is ordinary search text.

${LABELED_RESULT_NOTE}

Source: memory — project memories served by the memory daemon; a lagging or absent daemon is reported in the result.`;
