import { createHash, createHmac } from "node:crypto";
import hostRelease from "../../../../../release/host-release.json";
import type { AwsProfileSource, AwsSourceSelection } from "./aws-source";
import { MODEL_EXECUTION_PROVIDERS, providerRowEntries } from "./credential-fingerprint";
import type { CredentialFingerprints, ModelExecutionProvider } from "./types";

export const SOURCE_CLAIM_DOMAIN: string = hostRelease.credential_fingerprint.domain;
export const SOURCE_CLAIM_CANONICALIZATION: string =
    hostRelease.credential_fingerprint.canonicalization;
const SOURCE_CLAIM_VERSION_DOMAIN = "eidnara-host-route-source-claims-v1";
const SOURCE_CLAIM_DIGEST_DOMAIN = "eidnara-capture-mark-v1";

const PROFILE_PROVIDER: ModelExecutionProvider = "amazon-bedrock";

export type ClaimSource =
    | { readonly kind: "env"; readonly entries: readonly (readonly [string, string])[] }
    | { readonly kind: "aws_profile"; readonly profile: AwsProfileSource };

/**
 * The claim for a provider that the harness calls at another address than the provider's own, or of which it has not
 * said where it calls it. A host calls the provider itself. No HMAC gives this value, so every host answers that the
 * session's credential differs, makes no call for it and keeps no text of it for one.
 */
export const MOVED_CLAIM = "0".repeat(64);

function field(value: string): string {
    return `${Buffer.byteLength(value)}:${value}`;
}

export function sourceClaimPreimage(
    harness: "opencode" | "pi",
    provider: ModelExecutionProvider,
    source: ClaimSource,
): string {
    let message =
        field(SOURCE_CLAIM_CANONICALIZATION) +
        field(harness) +
        field(provider) +
        field(source.kind);
    if (source.kind === "env") {
        for (const [name, value] of source.entries) {
            message += field(name) + field(String(Buffer.byteLength(value))) + field(value);
        }
    } else {
        const { profile, region, config_file, credentials_file, sso_cache_root } = source.profile;
        for (const part of [profile, region, config_file, credentials_file, sso_cache_root]) {
            message += field(part);
        }
    }
    return message;
}

function claimSource(
    provider: ModelExecutionProvider,
    env: Readonly<Record<string, string | undefined>>,
    selection: AwsSourceSelection,
): ClaimSource | undefined {
    if (provider === PROFILE_PROVIDER && selection.mode === "profile") {
        return { kind: "aws_profile", profile: selection.source };
    }
    const entries = providerRowEntries(provider, env);
    return entries === undefined ? undefined : { kind: "env", entries };
}

/** What the claim of each provider is made of; `null` for one of `moved`, whose claim is {@link MOVED_CLAIM}. */
function preimages(
    harness: "opencode" | "pi",
    env: Readonly<Record<string, string | undefined>>,
    selection: AwsSourceSelection,
    moved: readonly string[],
): [ModelExecutionProvider, string | null][] {
    const out: [ModelExecutionProvider, string | null][] = [];
    for (const provider of MODEL_EXECUTION_PROVIDERS) {
        // Also without a key, which the gateway alone can have: a session that claims nothing leaves its text.
        if (moved.includes(provider)) {
            out.push([provider, null]);
            continue;
        }
        const source = claimSource(provider, env, selection);
        if (source !== undefined)
            out.push([provider, sourceClaimPreimage(harness, provider, source)]);
    }
    return out;
}

export function sourceClaims(
    connectionKey: Uint8Array,
    harness: "opencode" | "pi",
    env: Readonly<Record<string, string | undefined>>,
    selection: AwsSourceSelection,
    moved: readonly string[] = [],
): CredentialFingerprints {
    if (connectionKey.byteLength !== 32) {
        throw new TypeError("connection key must be exactly 32 bytes");
    }
    const derivedKey = createHmac("sha256", connectionKey).update(SOURCE_CLAIM_DOMAIN).digest();
    const claims: Partial<Record<ModelExecutionProvider, string>> = {};
    for (const [provider, message] of preimages(harness, env, selection, moved)) {
        claims[provider] =
            message === null
                ? MOVED_CLAIM
                : createHmac("sha256", derivedKey).update(message).digest("hex");
    }
    return Object.freeze(claims);
}

export function sourceClaimVersion(
    harness: "opencode" | "pi",
    env: Readonly<Record<string, string | undefined>>,
    selection: AwsSourceSelection,
    moved: readonly string[] = [],
): string {
    const hash = createHash("sha256").update(field(SOURCE_CLAIM_VERSION_DOMAIN));
    for (const [provider, message] of preimages(harness, env, selection, moved)) {
        hash.update(field(provider) + field(message ?? MOVED_CLAIM));
    }
    return hash.digest("hex");
}

/**
 * What the claims of the harness are made of, and the name of the `person` whom its routes name, in one HMAC under a random
 * `salt`. Unlike {@link sourceClaimVersion} it may stand on a disk: nobody can compare it with one of another salt. A
 * provider counts by its credential also where the harness calls it elsewhere, which it may not have said by then.
 */
export function sourceClaimDigest(
    salt: Uint8Array,
    harness: "opencode" | "pi",
    env: Readonly<Record<string, string | undefined>>,
    selection: AwsSourceSelection,
    person: string | undefined,
): string {
    const hmac = createHmac("sha256", salt).update(field(SOURCE_CLAIM_DIGEST_DOMAIN));
    hmac.update(field(person ?? ""));
    for (const [provider, message] of preimages(harness, env, selection, []))
        hmac.update(field(provider) + field(message ?? MOVED_CLAIM));
    return hmac.digest("hex");
}
