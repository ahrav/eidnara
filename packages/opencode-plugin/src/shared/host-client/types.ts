import type { AwsSourceSelection } from "./aws-source";
import type { Deadline } from "./deadline";
/**
 *
 * The wire-protocol definitions come from `docs/host-wire-protocol.md`.
 */

/**
 * The caller supplies this route identity on `route.open`.
 * `BindIdentity` only scopes routes; it grants no authority.
 */
export interface BindIdentity {
    project_root: string;
    harness: string;
    session: string;
    /** The principal on whose behalf the route is opened. A claim: it grants nothing and selects which records the route serves. */
    principal?: string;
    credential_fingerprints?: CredentialFingerprints;
}

/** The only keys `identity.credential_fingerprints` may carry on the wire. */
export type ModelExecutionProvider = "anthropic" | "google" | "openai" | "amazon-bedrock";

/** Partial because `docs/host-wire-protocol.md` reads an absent provider as no claim, not a denied one. */
export type CredentialFingerprints = Readonly<Partial<Record<ModelExecutionProvider, string>>>;

/**
 * Where the harness sends the calls of each provider that the route states one for: `not_moved`, or an address. An absent
 * provider is one of which the route says nothing.
 */
export type ProviderAddresses = Readonly<Partial<Record<ModelExecutionProvider, string>>>;

/** How the credential that a route claims for a provider differs from the host's credential. */
export type CredentialDifference = "differs" | "absent_on_host" | "absent_on_route";

/** The providers for which a route and the host do not hold the same credential. An empty object means that no provider differs. */
export type CredentialDifferences = Readonly<
    Partial<Record<ModelExecutionProvider, CredentialDifference>>
>;

/** How a route's entry for a provider stands to the one that the host keeps for the route's harness. */
export type AddressDifference = "absent_on_route" | "differs";

/** The providers for which a route's entry is missing or is not the kept one. An empty object does not say that the host keeps one. */
export type AddressDifferences = Readonly<
    Partial<Record<ModelExecutionProvider, AddressDifference>>
>;

/** `RouteTarget` serializes with `kind` as its snake_case tag. */
export type RouteTarget =
    | { kind: "tool_provider"; module_id: string }
    | { kind: "management_surface"; module_id: string }
    | { kind: "internal_service"; module_id: string; service_id: string };

/* */
export type ManagedRouteKind = "management_surface" | "tool_provider";

/* */
export interface ConsumerIdentity {
    module_id: string;
    launch_nonce: string;
}

/**
 * `CatalogEntry` represents one tagged `catalog.list` response entry.
 */
export interface CatalogEntry {
    module_id: string;
    module_version: string;
    roles: unknown[];
    control_ops: string[];
}

export interface CatalogSnapshot {
    generation: number;
    hostOps: string[];
    modules: CatalogEntry[];
}

export interface HostStatusSnapshot {
    health: "ok" | "degraded" | "failing";
    metrics: Record<string, unknown>;
    /** The host's wire word; absent where the answer names none that is well formed. */
    wireDigest?: string;
    /** Ring diagnostics when the host reports them; absent on hosts that do not. */
    sharedMemory?: Record<string, unknown>;
}

/** One project of `host.projects` (wire doc 7.24). A client of the daemon chose `path` and the names in `waiting`. */
export interface StoredProject {
    digest: string;
    /** Absent where the stores hold no session root of the digest; `directory` stands beside it alone. */
    path?: string;
    directory?: "present" | "absent";
    /** What is stored: neither what a session's list shows nor what a block can read. */
    memories: number;
    /** The memories that a retirement ended with no successor, as an agent's archive does, and whose text the store still keeps. Absent where there is none. */
    retired?: number;
    waiting: Readonly<Record<string, number>>;
}

export type HostProjectsSnapshot =
    | { state: "unavailable" }
    | { state: "available"; projects: StoredProject[]; more: number };

/**
 * `AuthenticatedPeer` retains handshake-authenticated identity separately from connection-file metadata.
 * Connection-file `daemon_ver` and `pid` are untrusted metadata.
 *
 * `daemonId` is non-null because every consumer authorizes against it as a fencing identity.
 * A connection whose handshake produces no daemon ID has no authenticated peer.
 * `HostClient.authenticated` reports null instead of a partial record when the handshake produces no daemon ID.
 */
export interface AuthenticatedPeer {
    daemonVer: string;
    daemonId: Uint8Array;
    proof: "current";
}

/**
 */
export function sameDaemonId(
    left: Uint8Array | null | undefined,
    right: Uint8Array | null | undefined,
): boolean {
    if (left === null || left === undefined || right === null || right === undefined) return false;
    if (left.length !== right.length) return false;
    return left.every((byte, index) => byte === right[index]);
}

export interface PublicationDiagnostics {
    daemonVer: string;
    pid: number;
}

/**
 * `Priority` uses flags bits 1–2.
 * enum transform.
 */
export const Priority = {
    Passive: 0,
    Interactive: 1,
    Background: 2,
} as const;
export type Priority = (typeof Priority)[keyof typeof Priority];

/** `AdmissionClass` uses flags bits 4–5. */
export const AdmissionClass = {
    Normal: 0,
    Expedite: 1,
    Sheddable: 2,
} as const;
export type AdmissionClass = (typeof AdmissionClass)[keyof typeof AdmissionClass];

/* */
export interface ConnectOptions {
    connectionFile: string;
    handshakeTimeoutMs?: number;
    /** `ConnectOptions.identity` supplies the default identity for managed `call()` and permits per-call overrides. */
    identity?: BindIdentity;
    /** `ConnectOptions.targetKind` defaults to `management_surface`. */
    targetKind?: ManagedRouteKind;
    /** `credentialSource` contains current provider rows; only connection-keyed fingerprints leave the client. */
    credentialSource?: Record<string, string | undefined>;
    /** The owner's captured AWS source; absent selects the environment mode. */
    awsSource?: AwsSourceSelection;
}

/* */
export interface RequestOptions {
    priority?: Priority;
    admissionClass?: AdmissionClass;
    timeoutMs?: number;
    /** The body is written ahead of this end or not at all. A caller gives an end that comes before that of `timeoutMs`, which then bounds the wait for the answer alone. A body that was not written is reported at the end of `timeoutMs`; a caller that wants to hear of it at this end aborts then. */
    sendBy?: Deadline;
    /** The facade attaches `HostCallError.cleanup` when this signal aborts the request. */
    signal?: AbortSignal;
    /** When `expectedDaemonId` is set, the client rejects before publication unless it matches the active authenticated daemon ID. */
    expectedDaemonId?: Uint8Array;
    /**
     * `exactIntegers` decodes the response with `parseExactJson`: an integer lexeme past the safe
     * range arrives as a `bigint` or refuses the body. Absent, the body decodes as `JSON.parse`
     * does, which module payloads forwarded to OpenCode require since `JSON.stringify` rejects a `bigint`.
     */
    exactIntegers?: boolean;
}

/* */
export interface ManagedCallOptions extends RequestOptions {
    /** `ManagedCallOptions.identity` overrides the per-client identity for this `route.open` call. */
    identity?: BindIdentity;
    /** `ManagedCallOptions.targetKind` defaults to `management_surface`. */
    targetKind?: ManagedRouteKind;
}
