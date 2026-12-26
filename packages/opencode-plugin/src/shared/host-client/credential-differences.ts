import { isRecord } from "../record-type-guard";
import { MODEL_EXECUTION_PROVIDERS } from "./credential-fingerprint";
import type { CredentialDifference, CredentialDifferences, ModelExecutionProvider } from "./types";

const WORDS: ReadonlySet<unknown> = new Set<CredentialDifference>([
    "differs",
    "absent_on_host",
    "absent_on_route",
]);

/**
 * `credential_differences` of a `route.open` answer. `undefined` means that the host compared nothing,
 * which is not an agreement. A provider or a word this client does not know is left out.
 */
export function readCredentialDifferences(value: unknown): CredentialDifferences | undefined {
    if (!isRecord(value)) return undefined;
    const read: Partial<Record<ModelExecutionProvider, CredentialDifference>> = {};
    for (const provider of MODEL_EXECUTION_PROVIDERS) {
        const word = value[provider];
        if (WORDS.has(word)) read[provider] = word as CredentialDifference;
    }
    return Object.freeze(read);
}
