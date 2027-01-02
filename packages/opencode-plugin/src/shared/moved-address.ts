import { NO_SUMMARIZER_ANSWER, SETUP_FOR_OPENCODE } from "./setup-answers";

/**
 * Where the user's harness sends the calls of a provider, for those that it does not send to the provider itself. A
 * person with a gateway has it so that no text goes past it. The daemon calls the provider itself, so a session claims
 * such a provider by `MOVED_CLAIM` (`source-claim.ts`), and the daemon makes no call for it and keeps no text of it.
 */
export type MovedAddresses = Readonly<Partial<Record<string, string>>>;

/** Stands for the addresses while the harness has not said where it sends its calls. */
export const UNKNOWN_ADDRESS = "unknown";

/** Stands for the address that a client library brings of its own, which the harness does not name. */
export const OTHER_LIBRARY = "another client library";

/** Stands for the address of a provider that neither the session nor the daemon has a credential for. */
export const NO_KEY = "no key on either side";

/**
 * The daemon's words for what a session stated, which stand for the address in the texts. This one is for a provider that
 * the session states none of: the daemon cannot tell where its harness calls it.
 */
export const UNSTATED_ADDRESS = "absent_on_route";

/** Stands for the address of a provider that the first session of the harness at this daemon calls elsewhere. */
export const OTHER_THAN_FIRST = "differs";

/**
 * Stands for the address of a Pi's variable while the daemon has not told its own. The session claims the provider as
 * moved then, since nobody can say that the two are the same, and no text says that they differ.
 */
export const NOT_TOLD = "not told by the daemon";

/** The addresses that the daemon does not call for a session, for a text about it. */
export type UnservedAddresses = MovedAddresses | typeof UNKNOWN_ADDRESS;

/**
 * Those of the `addresses` of a route of which the daemon answered in `differences` that it does not have the claim. A
 * daemon that has it, as in a test, made the calls, and no text says otherwise.
 */
export function unservedAddresses(
    addresses: MovedAddresses | undefined,
    differences: Readonly<Partial<Record<string, unknown>>> = {},
): UnservedAddresses {
    if (addresses === undefined) return UNKNOWN_ADDRESS;
    return Object.fromEntries(
        Object.entries(addresses).filter(([provider]) => Object.hasOwn(differences, provider)),
    );
}

/** By the providers that the daemon calls. This module imports nothing, since the installed TUI's types reach it. */
const CREDENTIALS: Readonly<Record<string, string>> = {
    anthropic: "ANTHROPIC_API_KEY",
    google: "GEMINI_API_KEY",
    openai: "OPENAI_API_KEY",
    "amazon-bedrock": "AWS credentials",
};

/** What holds the credential of `provider`, for the middle of a sentence. */
export const credentialName = (provider: string): string =>
    (Object.hasOwn(CREDENTIALS, provider) ? CREDENTIALS[provider] : undefined) ??
    `credential for ${provider}`;

/**
 * Why the daemon makes no call of `provider` for a session where neither has a credential for it, without a period. Who
 * is signed in inside the harness would wonder.
 */
export const keylessCause = (provider: string, host: string): string =>
    `Eidnara's daemon has no ${credentialName(provider)}, this session shows none, and a sign-in inside ${host} does not ` +
    "serve for its calls";

/** What helps there: first the way that keeps the model which the user chose. The other one says who gets the text by it. */
export const keylessRemedy = (
    provider: string,
    host: string,
    isNamedDaemon: boolean,
    isFirst = true,
): string =>
    `Set ${credentialName(provider)} where ${host} starts, ${restartStep(isNamedDaemon)}. ` +
    (isFirst
        ? "Or put a summarizer model first whose provider the daemon has a key for, which then gets this session's text."
        : `Or name no model of ${provider} in your configuration.`);

export function urlOf(address: string): URL | undefined {
    try {
        return new URL(address);
    } catch {
        return undefined;
    }
}

/** What a user of OpenCode can do where nothing folds the session and OpenCode's own compaction can be off. */
export const TYPE_COMPACT = "In a long session, type /compact.";

/** Behind a refusal for length where no summary of Eidnara's comes. OpenCode sends the whole conversation to be summarized, without the tools alone, so the model mostly refuses that as well. */
export const GO_BACK =
    "/compact sends nearly as much, so it is mostly refused as well. With /fork choose an earlier prompt and type /compact in " +
    "that new session, or start a new one.";

/**
 * The host in `address`. A slash in a password ends the host for a parser, so with an `@` behind it nothing is named. The
 * text is asked as it stands, since a parser drops each segment that a `..` follows, and the `@` with it.
 */
function shownHost(address: string): string | undefined {
    const [authority = ""] = /^[^:]*:[/\\]*[^/\\?#]*/.exec(address) ?? [];
    if (address.slice(authority.length).includes("@")) return undefined;
    return urlOf(address)?.host || undefined;
}

/** Whether `address` stands for a region of Bedrock that OpenCode's configuration names (`provider-address.ts`). */
const isRegion = (address: string): boolean => address.startsWith("region ");

/**
 * What a text says of a provider whose calls go to `address`, for the middle of a sentence and without a period. A user
 * part, a path and a query can each hold a key, so it names no more than the host. A region is named where it has the
 * form of one, since anything can stand in its place. With another client library the user named no address.
 */
export function movedCause(provider: string, address: string): string {
    if (address === UNSTATED_ADDRESS)
        return `Eidnara cannot tell that this session calls ${provider} at the provider's own address`;
    if (address === OTHER_THAN_FIRST)
        return (
            `this session calls ${provider} at another address than the first session that Eidnara's daemon had of this ` +
            "harness, and the daemon goes by the first one"
        );
    if (address === OTHER_LIBRARY) {
        return (
            `OpenCode calls ${provider} through another client library than the provider's own, and Eidnara's daemon does ` +
            "not use that library"
        );
    }
    const place = isRegion(address)
        ? /^region [a-z]{2}(?:-[a-z]+)+-\d{1,2}$/.test(address)
            ? address
            : "another region"
        : (shownHost(address) ?? "another address");
    return (
        `your configuration sends the calls to ${provider} to ${place}, and Eidnara's daemon does not use that ` +
        (isRegion(address) ? "region" : "address")
    );
}

/** How a daemon comes to a variable that is new where the harness starts, for the middle of a sentence. */
export const restartStep = (isNamedDaemon: boolean): string =>
    isNamedDaemon
        ? "and start the daemon that your host.connection_file names again, with the same variable"
        : "close every harness, run `eidnara daemon stop`, and start again";

/**
 * What helps there, for a provider at `address`, without a period at its end. A person with a gateway can have it so that
 * no text leaves beside it, so a way that sends none stands first: through the gateway, where the daemon can be told of
 * one, and else without a summarizer. Naming other models comes behind it and says who gets the text. That way takes
 * each model of the chain: the first one behind a gateway ends the chain, and a later one keeps the session's text out of
 * the queue of messages to learn from, so a person who has a second provider already reads what is amiss. Another region
 * of Bedrock is no such address: the daemon calls the one that `AWS_REGION` names as it starts, so it can have that one.
 * `eidnara daemon stop` ends the managed daemon and not one that `host.connection_file` names.
 */
export function movedRemedy(
    provider: string,
    address: string,
    isPi: boolean,
    isNamedDaemon: boolean,
): string {
    if (address === OTHER_THAN_FIRST)
        return isNamedDaemon
            ? "Restart the daemon that your host.connection_file names"
            : "Close every harness, run `eidnara daemon stop`, and start again";
    if (address === UNSTATED_ADDRESS) {
        return isPi
            ? `Start Pi with its extensions, and without one that makes the calls to ${provider} itself. Or, with them, name only models of other providers, which get the text`
            : `Name only models of other providers, which get the text. Or have OpenCode list ${provider} (\`disabled_providers\`, \`enabled_providers\`): then ${provider} gets it`;
    }
    const other =
        address === OTHER_LIBRARY
            ? "only models of providers called by their own library, which get the text"
            : "only models of providers that you call at their own address, which get the text";
    const restart = restartStep(isNamedDaemon);
    if (isRegion(address))
        return isNamedDaemon
            ? "Set AWS_REGION to that region for OpenCode and for the daemon that your host.connection_file names, and start both again"
            : `Set AWS_REGION to that region where OpenCode starts, ${restart}`;
    if (!isPi)
        return `In ${SETUP_FOR_OPENCODE} answer \`${NO_SUMMARIZER_ANSWER}\`. Or name ${other}`;
    const off = `answer \`${NO_SUMMARIZER_ANSWER}\`, and Pi compacts by itself unless you turned that off in its own settings`;
    if (provider !== "amazon-bedrock")
        return `In \`eidnara setup --harness pi\` ${off}. Or name ${other}`;
    return (
        "Name that address in AWS_ENDPOINT_URL_BEDROCK_RUNTIME where Pi starts, with no @ behind its host and in place " +
        `of AWS_USE_FIPS_ENDPOINT, ${restart}. Or run \`eidnara setup --harness pi\` and name ${other}. Or ${off}`
    );
}
