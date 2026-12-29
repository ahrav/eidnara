/** What Cerebras answers, with status 429, where a quota of tokens for a minute is used up. */
const text = "Tokens per minute limit exceeded - too many tokens processed.";

/** The same as OpenCode keeps it on an error, which it names `ContextOverflowError` for its words. */
export const QUOTA_REFUSAL = {
    message: text,
    responseBody: JSON.stringify({
        message: text,
        type: "too_many_tokens_error",
        param: "quota",
        code: "token_quota_exceeded",
    }),
};
