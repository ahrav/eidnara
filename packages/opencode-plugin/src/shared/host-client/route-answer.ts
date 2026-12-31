import { readAddressDifferences, readCredentialDifferences } from "./credential-differences";
import { MODEL_EXECUTION_PROVIDERS } from "./credential-fingerprint";
import { type RouteMemoryOff, readMemoryOff } from "./memory-off";
import type { AddressDifferences, CredentialDifferences, ModelExecutionProvider } from "./types";

/** What the host answers about a route beside its handle. The route is bound whatever it says. */
export interface RouteAnswer {
    /** How the route's credentials stand to the host's; absent where it compared none. */
    readonly credentialDifferences?: CredentialDifferences;
    /** The providers that neither the route nor the host has a credential for; absent where the host compared none. */
    readonly keyless?: readonly ModelExecutionProvider[];
    /** Why the host refuses every model call of the route's harness: it has no runner. Absent where it has one, or says nothing. */
    readonly harnessUnavailable?: string;
    /** How what the route states of its harness's addresses stands to what the host keeps; absent where it compared none. */
    readonly addressDifferences?: AddressDifferences;
    /** Absent where no file turned the route's memory off at its open, which does not say that memory is on. */
    readonly memoryOff?: RouteMemoryOff;
}

/** The form of the contract's `harness_unavailable` subreasons, so that one of a later host is read as well. */
const SUBREASON = /^[a-z][a-z_]{0,63}$/;

/**
 * What `answer` says to a route that claimed a credential for each provider in `claims`. The host names no provider that
 * both sides have none for, but it would name one that it has a credential for and the route claims none.
 */
export function readRouteAnswer(
    answer: Readonly<Record<string, unknown>>,
    claims: Readonly<Record<string, unknown>> = {},
): RouteAnswer {
    const differences = answer.credential_differences;
    const credentialDifferences = readCredentialDifferences(differences);
    const addressDifferences = readAddressDifferences(answer.address_differences);
    const reason = answer.harness_unavailable;
    const memoryOff = readMemoryOff(answer.memory_off);
    const isKeyless = (provider: string) =>
        !Object.hasOwn(claims, provider) && !Object.hasOwn(Object(differences), provider);
    return {
        ...(credentialDifferences === undefined
            ? {}
            : {
                  credentialDifferences,
                  keyless: Object.freeze(MODEL_EXECUTION_PROVIDERS.filter(isKeyless)),
              }),
        ...(addressDifferences === undefined ? {} : { addressDifferences }),
        ...(typeof reason === "string" && SUBREASON.test(reason)
            ? { harnessUnavailable: reason }
            : {}),
        ...(memoryOff && { memoryOff }),
    };
}
