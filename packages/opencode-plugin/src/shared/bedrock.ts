type Environment = Readonly<Record<string, string | undefined>>;

/** What the daemon says of an address without a plain form, as `NOT_SHOWN` of `crates/host-runtime/src/model_execution/bedrock.rs`. */
export const NOT_SHOWN = "not_shown";
/** A port is digits: where the host was forgotten, a password stands in its place. */
const SHOWN_FORM = /^https?:\/\/(?:[a-z0-9._-]+|\[[a-f0-9:.]+\])(?::\d{1,5})?$/;

/** How Pi reaches Bedrock, as the start envelope carries it: `BedrockSettings` of the same Rust file. */
export interface BedrockSettings {
    /** It can hold a password, so it reaches no log. */
    endpoint?: string;
    /** Pi speaks HTTP/1.1 there and not HTTP/2. */
    force_http1?: true;
}

/** What `env` sets for Pi's Bedrock calls, or `undefined` of nothing. */
export function bedrockSettings(env: Environment): BedrockSettings | undefined {
    const endpoint = bedrockEndpoint(env);
    const http1 = env.AWS_BEDROCK_FORCE_HTTP1 === "1";
    if (endpoint === undefined && !http1) return undefined;
    return {
        ...(endpoint === undefined ? {} : { endpoint }),
        ...(http1 ? { force_http1: true } : {}),
    };
}

/**
 * The address that Pi sends its Bedrock calls to under `env`, or `undefined` of the public one. The order is that of the
 * AWS SDK in Pi. The SDK asks the AWS config file last, and `endpoint_url` there is not read here.
 */
export function bedrockEndpoint(env: Environment): string | undefined {
    if (env.AWS_IGNORE_CONFIGURED_ENDPOINT_URLS === "true") return undefined;
    const address = env.AWS_ENDPOINT_URL_BEDROCK_RUNTIME || env.AWS_ENDPOINT_URL;
    if (!address) return undefined;
    const trimmed = address.trim();
    // The SDK takes an empty value for none and one of blanks for an address, so that call fails as Pi's own does.
    return trimmed.length > 0 ? trimmed : address;
}

/**
 * The address that a Pi with the environment `env` calls: `bedrockEndpoint`, or without one the FIPS host of the region
 * where `AWS_USE_FIPS_ENDPOINT` is `true`, the one value that the AWS SDK takes. The daemon is not started with that
 * setting. `use_fips_endpoint` in the AWS config file is not read here.
 */
export function calledEndpoint(env: Environment): string | undefined {
    const named = bedrockEndpoint(env);
    if (named !== undefined || env.AWS_USE_FIPS_ENDPOINT !== "true") return named;
    const region = env.AWS_REGION || env.AWS_DEFAULT_REGION || "us-east-1";
    return `https://bedrock-runtime-fips.${region}.amazonaws.com`;
}

/** Scheme, host and port. Check the raw authority as Rust's `plain_form` does before normalizing it. */
function shown(address: string): string {
    const schemeEnd = address.indexOf("://");
    if (schemeEnd < 0) return NOT_SHOWN;
    const rest = address.slice(schemeEnd + 3);
    const end = rest.search(/[/\\?#]/);
    // A delimiter before an @ can be part of the login; the prefix is not a host.
    if (end >= 0 && rest.slice(end).includes("@")) return NOT_SHOWN;
    const authority = end < 0 ? rest : rest.slice(0, end);
    const host = authority.slice(authority.lastIndexOf("@") + 1).replace(/:$/, "");
    const plain = `${address.slice(0, schemeEnd)}://${host}`;
    if (/[^\x20-\x7e]/.test(plain)) return NOT_SHOWN;
    const lower = plain.toLowerCase();
    if (!SHOWN_FORM.test(lower)) return NOT_SHOWN;
    try {
        // Keep the existing comparison of equivalent ports and host spellings.
        return new URL(lower).origin;
    } catch {
        return NOT_SHOWN;
    }
}

/** `shown`, or `null` for the public address of the region in `env`, written out. Another region's is another address. */
function shownIn(address: string, env: Environment): ShownEndpoint {
    const region = env.AWS_REGION ?? "";
    const china = region.startsWith("cn-") ? ".cn" : "";
    const host = shown(address);
    return host === `https://bedrock-runtime.${region}.amazonaws.com${china}` ? null : host;
}

/** The address in a `host.status` answer, or `undefined` of anything that is not in the daemon's closed form. */
export function parseShownEndpoint(value: unknown): string | undefined {
    if (typeof value !== "string") return undefined;
    return value === NOT_SHOWN || SHOWN_FORM.test(value) ? value : undefined;
}

/** Where the daemon's Bedrock calls through Pi go: `null` is the public address. */
export type ShownEndpoint = string | null;

/**
 * The two addresses in words, and whether they differ. Hosts are compared and not paths, since the daemon tells no more.
 * `undefined` where the daemon did not tell its own, and where neither side has one.
 */
function compared(
    daemon: ShownEndpoint | undefined,
    env: Environment,
): { there: string; here: string; differs: boolean } | undefined {
    const address = bedrockEndpoint(env);
    const here = address === undefined ? null : shownIn(address, env);
    if (daemon === undefined || (daemon === null && here === null)) return undefined;
    const named = (value: ShownEndpoint): string => {
        if (value === null) return "the public address of the region";
        return value === NOT_SHOWN ? "an address that cannot be shown safely" : value;
    };
    // `shown` takes the port off that the scheme implies, which the daemon leaves as the user wrote it.
    const there = daemon === null || daemon === NOT_SHOWN ? daemon : shownIn(daemon, env);
    const comparable = there === null || here === null || ![there, here].includes(NOT_SHOWN);
    return { there: named(daemon), here: named(here), differs: comparable && there !== here };
}

/**
 * What a doctor says where the daemon, or the terminal with the environment `shell`, has an address of its own, and
 * whether the two differ. `undefined` is nothing to say.
 */
export function bedrockEndpointReport(
    daemon: ShownEndpoint | undefined,
    shell: Environment,
): { text: string; differs: boolean } | undefined {
    const both = compared(daemon, shell);
    if (both === undefined) return undefined;
    const text = `Bedrock calls that the daemon makes through Pi go to ${both.there}.`;
    if (!both.differs) return { text, differs: false };
    return {
        text:
            `${text} The environment of this terminal names ${both.here}. The daemon keeps what it was started with. ` +
            "To give it this terminal's: close every harness, run `eidnara daemon stop`, and start again.",
        differs: true,
    };
}

/**
 * The address of Bedrock's that `session`, the environment of a Pi, names where the daemon does not call the same host, or
 * has not told yet or cannot show it: nobody can say then that it is the same. The daemon makes no Bedrock call for that
 * session. `undefined` where they agree, and where the session names none: the user has named the daemon's address to it,
 * so no text goes where they have named nothing.
 */
export function bedrockElsewhere(
    daemon: ShownEndpoint | undefined,
    session: Environment,
): string | undefined {
    const address = calledEndpoint(session);
    if (address === undefined || daemon === NOT_SHOWN) return address;
    const there = daemon == null ? daemon : shownIn(daemon, session);
    return there === shownIn(address, session) ? undefined : address;
}

/**
 * What follows for a Pi whose environments `sessions` name no address for Bedrock where the daemon has one. For one that
 * names another host than the daemon, the notice about its route says what it goes without (`credential-notice.ts`).
 */
export function bedrockBeyond(
    daemon: ShownEndpoint | undefined,
    sessions: readonly Environment[],
): string | undefined {
    if (sessions.some((session) => calledEndpoint(session) !== undefined)) return undefined;
    const both = compared(daemon, sessions[0] ?? {});
    if (!both?.differs) return undefined;
    return (
        `the daemon sends Pi's Bedrock calls to ${both.there} and this terminal names ${both.here}, ` +
        "so where a Bedrock model folds this session's history, its text goes to the daemon's address"
    );
}
