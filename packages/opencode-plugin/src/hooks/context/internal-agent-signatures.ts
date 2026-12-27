/**
 * Opening lines of OpenCode's built-in prompts (the title and summary agents, and a
 * compaction agent with a prompt that 1.19.6 does not have); a system prompt that
 * starts with one belongs to OpenCode, not to a user agent.
 */
export const INTERNAL_OPENCODE_AGENT_SIGNATURES: readonly string[] = [
    "You are a title generator. You output ONLY a thread title.",
    "Summarize what was done in this conversation. Write like a pull request description.",
    "You are an anchored context summarization assistant for coding sessions.",
];

/**
 * Opening line of OpenCode 1.19.6's compaction agent. It is told from a user agent in a subagent's session
 * alone; the summary of the user's own session has Eidnara's guidance in its prompt.
 */
export const SUBAGENT_SUMMARY_SIGNATURE = "You are a context summarization agent.";

/**
 * Opening lines of this plugin's hidden-agent prompts and of the daemon's compaction prompt.
 * Matching is by substring, so each entry is a whole product-specific sentence.
 */
export const EIDNARA_INTERNAL_AGENT_SIGNATURES: readonly string[] = [
    "You are HistorySummarizer — the hippocampus of a long-running coding agent.",
    // CONTEXT_RESEARCHER_SYSTEM_PROMPT
    "You are ContextResearcher, a focused memory-retrieval subagent for an AI coding assistant.",
];
