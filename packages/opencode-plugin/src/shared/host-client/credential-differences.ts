import { isRecord } from "../record-type-guard";
import { MODEL_EXECUTION_PROVIDERS } from "./credential-fingerprint";
import type {
    AddressDifference,
    AddressDifferences,
    CredentialDifference,
    CredentialDifferences,
    ModelExecutionProvider,
} from "./types";

const CREDENTIAL_WORDS: readonly CredentialDifference[] = [
    "differs",
    "absent_on_host",
    "absent_on_route",
];
const ADDRESS_WORDS: readonly AddressDifference[] = ["absent_on_route", "differs"];

/**
 * `credential_differences` of a `route.open` answer. `undefined` means that the host compared nothing,
 * which is not an agreement. A provider or a word this client does not know is left out.
 */
export const readCredentialDifferences = (value: unknown): CredentialDifferences | undefined =>
    readWords(value, CREDENTIAL_WORDS);

/** `address_differences` of a `route.open` answer, read as {@link readCredentialDifferences} reads its member. */
export const readAddressDifferences = (value: unknown): AddressDifferences | undefined =>
    readWords(value, ADDRESS_WORDS);

function readWords<Word extends string>(
    value: unknown,
    words: readonly Word[],
): Readonly<Partial<Record<ModelExecutionProvider, Word>>> | undefined {
    if (!isRecord(value)) return undefined;
    const read: Partial<Record<ModelExecutionProvider, Word>> = {};
    for (const provider of MODEL_EXECUTION_PROVIDERS) {
        const word = words.find((known) => known === value[provider]);
        if (word !== undefined) read[provider] = word;
    }
    return Object.freeze(read);
}
