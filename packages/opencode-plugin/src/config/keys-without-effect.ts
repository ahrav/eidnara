import { isDeepStrictEqual } from "node:util";
import { isRecord } from "../shared/record-type-guard";
import { EidnaraConfigSchema } from "./schema/eidnara";

/**
 * The settings that the schema accepts and that nothing reads, each by its path; a block stands for all that it
 * holds. The schema's own text says so of each. They stay in it, since it refuses a key that it does not know: the
 * plugins would then not start on a file that has one, and the daemon, which holds the same schema, would read no
 * model from it. A setting that gets a reader leaves this list.
 */
export const KEYS_WITHOUT_EFFECT: readonly string[] = [
    "disabled_hooks",
    "history_summarizer.temperature",
    "history_summarizer.top_p",
    "history_summarizer.prompt",
    "history_summarizer.tools",
    "history_summarizer.description",
    "history_summarizer.mode",
    "history_summarizer.color",
    "history_summarizer.maxSteps",
    "history_summarizer.permission",
    "history_summarizer.maxTokens",
    "history_summarizer.variant",
    "history_summarizer.thinking_level",
    "history_summarizer.disallowed_tools",
    "history_summarizer_timeout_ms",
    "commit_cluster_trigger",
    "sqlite",
    "storage",
    "shadow_embedding",
    "fail_closed_blocking",
    "memory.retrieval_count_promotion_threshold",
    "memory.git_commit_indexing",
];

const at = (document: unknown, path: string): unknown =>
    path
        .split(".")
        .reduce<unknown>((value, key) => (isRecord(value) ? value[key] : undefined), document);

function holdsDefault(value: unknown, byDefault: unknown): boolean {
    return isRecord(value) && isRecord(byDefault)
        ? Object.entries(value).every(([key, entry]) => holdsDefault(entry, byDefault[key]))
        : isDeepStrictEqual(value, byDefault);
}

/**
 * What the doctor says of the settings without effect in `document`, the user's own file; `undefined` where it has
 * none. One that holds its default is left out: `eidnara doctor --force` of an earlier release wrote every default
 * into a missing file, and nobody expects anything from such a key.
 */
export function keysWithoutEffectText(document: unknown): string | undefined {
    const defaults = EidnaraConfigSchema.parse({});
    const found = KEYS_WITHOUT_EFFECT.filter((path) => {
        const value = at(document, path);
        return value !== undefined && !holdsDefault(value, at(defaults, path));
    });
    if (found.length === 0) return undefined;
    return `These keys in your configuration have no effect: ${found.join(", ")}.`;
}
