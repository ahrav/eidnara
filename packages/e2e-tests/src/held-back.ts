/**
 * Users of OpenCode whose session the daemon can hold back: it makes no call to the summarizer's provider for it, or
 * queues nothing of what is typed in it. Each says what its user gets. `release-checks/what-a-user-loses.md` tells who
 * they are, and `release-checks/what-a-user-loses.ts` runs each with the packages of a release.
 */

/** The user has the key of this one's provider. */
export const SUMMARIZER = "openai/gpt-4o-mini";
/** The user has no key of this one's provider. */
const KEYLESS = "anthropic/claude-haiku-4-5";

/** `summaries`: the daemon asks the summarizer's provider. `memory`: what the user types is queued to be read for it. */
export type Gets = "both" | "summaries" | "memory" | "nothing";

export interface HeldBack {
    readonly gets: Gets;
    /** Where a release before gave more: why it was taken away. */
    readonly chosen?: string;
    /** What OpenCode's file of stored credentials has. */
    readonly stored?: object;
    /** What the user's `opencode.json` has beside what each session of these checks has. */
    readonly config?: Record<string, unknown>;
    /** Eidnara's `history_summarizer`, where it is not {@link SUMMARIZER} alone. */
    readonly chain?: object;
}

export const made = (...parts: string[]): string => ["made", "up", ...parts].join("-");
const token = (claims: object): string =>
    ["e30", Buffer.from(JSON.stringify(claims)).toString("base64url"), "none"].join(".");
/** What an entry of OpenCode's configuration says of a provider at an address of its own, which no session calls. */
const ELSEWHERE = {
    options: { baseURL: "https://gateway.example/v1" },
    models: { "gpt-4o-mini": {} },
};
const LOCAL = { ollama: { npm: "@ai-sdk/openai-compatible", ...ELSEWHERE } };
const GATEWAY = "a gateway can serve that provider's models under another name";

export const HELD_BACK: Readonly<Record<string, HeldBack>> = {
    "the key in the environment and nothing else": { gets: "both" },
    "another key stored in OpenCode": {
        gets: "both",
        stored: { openai: { type: "api", key: made("stored") } },
    },
    "a ChatGPT sign-in stored in OpenCode": {
        gets: "both",
        stored: {
            openai: {
                type: "oauth",
                refresh: made("refresh"),
                access: token({ "https://api.openai.com/auth": { chatgpt_account_id: "a" } }),
                expires: Date.now() + 86_400_000,
                accountId: "a",
            },
        },
    },
    "the key named in OpenCode's configuration": {
        gets: "both",
        config: { provider: { openai: { options: { apiKey: "{env:OPENAI_API_KEY}" } } } },
    },
    "a model of the user's own under the provider": {
        gets: "both",
        config: { provider: { openai: { models: { "made-up-model": { name: "Made up" } } } } },
    },
    "the provider switched off": { gets: "both", config: { disabled_providers: ["openai"] } },
    "the provider switched off, and a local model too": {
        gets: "both",
        config: { enabled_providers: ["amazon-bedrock"], provider: LOCAL },
    },
    "the provider switched off beside a local model that is on": {
        gets: "nothing",
        chosen: GATEWAY,
        config: { disabled_providers: ["openai"], provider: LOCAL },
    },
    "the provider switched off beside a firm's gateway": {
        gets: "nothing",
        chosen: GATEWAY,
        config: {
            enabled_providers: ["corp", "amazon-bedrock"],
            provider: { corp: { npm: "@ai-sdk/openai", ...ELSEWHERE } },
        },
    },
    "the provider switched off with an entry of its own": {
        gets: "nothing",
        chosen: "OpenCode does not show what an entry says of a provider that it does not list",
        config: { disabled_providers: ["openai"], provider: { openai: { options: {} } } },
    },
    "the provider at another address": {
        gets: "nothing",
        config: { provider: { openai: { options: ELSEWHERE.options } } },
    },
    "a second model whose provider has no key": {
        gets: "both",
        chain: { model: SUMMARIZER, fallback_models: [KEYLESS] },
    },
    "a second model whose provider has no key, beside a local model": {
        gets: "both",
        chain: { model: SUMMARIZER, fallback_models: [KEYLESS] },
        config: { provider: LOCAL },
    },
    "one model, and no key for it": { gets: "memory", chain: { model: KEYLESS } },
};
