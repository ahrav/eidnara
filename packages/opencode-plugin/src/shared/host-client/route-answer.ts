import { readCredentialDifferences } from "./credential-differences";
import type { CredentialDifferences } from "./types";

/** What the host answers about a route beside its handle. The route is bound whatever it says. */
export interface RouteAnswer {
    /** How the route's credentials stand to the host's; absent where it compared none. */
    readonly credentialDifferences?: CredentialDifferences;
    /** Why the host refuses every model call of the route's harness: it has no runner. Absent where it has one, or says nothing. */
    readonly harnessUnavailable?: string;
}

/** The form of the contract's `harness_unavailable` subreasons, so that one of a later host is read as well. */
const SUBREASON = /^[a-z][a-z_]{0,63}$/;

export function readRouteAnswer(answer: Readonly<Record<string, unknown>>): RouteAnswer {
    const credentialDifferences = readCredentialDifferences(answer.credential_differences);
    const reason = answer.harness_unavailable;
    return {
        ...(credentialDifferences === undefined ? {} : { credentialDifferences }),
        ...(typeof reason === "string" && SUBREASON.test(reason)
            ? { harnessUnavailable: reason }
            : {}),
    };
}
