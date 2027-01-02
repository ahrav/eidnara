/**
 * Adapts `HostModuleTransport` to `KernelTransport` and creates per-session
 * clients that share a transport and token cache per connection file.
 */

import type { MemoryOffSource } from "../../config/project-security";
import { realPathOrSelf } from "../../config/variable";
import { HostCallError, isHostCallError } from "../../shared/host-client";
import { lstatConnectionPublication } from "../../shared/host-lifecycle/paths";
import {
    ConnectionIdentityChangedError,
    KernelClient,
    type KernelClientResolver,
    type KernelTransport,
    type KernelTransportCall,
    LaneFullError,
    StoreLifecycleError,
    type StoreLifecycleReason,
    TokenCache,
    type TokenStore,
} from "../../shared/kernel-client";
import { isRecord } from "../../shared/record-type-guard";
import {
    HostModuleTransport,
    isLaneFull,
    isModuleTransportGenerationChangedResult,
} from "./module-transport";
import type { KernelMethod } from "./module-wire";

const KERNEL_METHODS: ReadonlySet<string> = new Set<KernelMethod>([
    "kernel.read",
    "kernel.chain",
    "kernel.commit",
    "kernel.eligibility.batch",
    "kernel.egress.decide",
    "kernel.artifact.ingest.begin",
    "kernel.artifact.ingest.page",
    "kernel.artifact.ingest.finish",
    "retrieval.query",
    "review.candidates",
]);

function isKernelMethod(method: string): method is KernelMethod {
    return KERNEL_METHODS.has(method);
}

/** Both the lifecycle manager's `storage_*` demand-start codes and the daemon's terminal `store_unavailable` application error (a storage-dependent request while the store is still opening) name a store that is reachable but not serving. */
const STORE_LIFECYCLE_REASONS: Readonly<Record<string, StoreLifecycleReason>> = {
    storage_starting: "store_starting",
    storage_unavailable: "store_unavailable",
    store_unavailable: "store_unavailable",
};

function storeLifecycleReason(error: unknown): StoreLifecycleReason | undefined {
    return isRecord(error) && typeof error.code === "string"
        ? STORE_LIFECYCLE_REASONS[error.code]
        : undefined;
}

/** A demand-start-capable transport is reachable with no connection file because `call` starts its daemon; every other origin keeps the synchronous stat that answers `daemon_absent` before any dial. The daemon dispatches on the method encoded in the body, so `call` refuses a body whose `method` differs from the checked one; otherwise a permitted `args.method` could carry a non-kernel body to a destructive handler. The connection identity is the module's generation: a body built under an older one is refused before any send, the same generation is handed to the module as `expectedGeneration` so it re-checks after lane admission and route settlement, and the module's own proven-not-sent replay is disabled with `generationSensitive`; a body carrying one daemon's tokens is therefore never delivered to its successor. */
export function createKernelTransport(transport: HostModuleTransport): KernelTransport {
    const connectionIdentity = (): string => String(transport.generation);
    return {
        connectionFileExists: () => {
            if (transport.canDemandStart()) return true;
            const file = transport.connectionFilePath;
            return file !== null && lstatConnectionPublication(file) !== null;
        },
        connectionIdentity,
        personOf: (...session) => transport.personOf(...session),
        async call(args: KernelTransportCall): Promise<unknown> {
            if (!isKernelMethod(args.method)) {
                throw new Error(`kernel transport refuses non-kernel method ${args.method}`);
            }
            if (!isRecord(args.body) || args.body.method !== args.method) {
                throw new Error(
                    `kernel transport refuses a body whose encoded method is not ${args.method}`,
                );
            }
            const expectedGeneration =
                args.connectionIdentity === undefined
                    ? transport.generation
                    : Number(args.connectionIdentity);
            if (expectedGeneration !== transport.generation) {
                throw new ConnectionIdentityChangedError();
            }
            let result: unknown;
            try {
                result = await transport.call({
                    sessionId: args.sessionId,
                    projectRoot: args.projectRoot,
                    method: args.method,
                    body: args.body,
                    generationSensitive: true,
                    expectedGeneration,
                    expectedPerson: args.expectedPerson,
                    ...(args.signal ? { signal: args.signal } : {}),
                    ...(args.timeoutMs === undefined ? {} : { timeoutMs: args.timeoutMs }),
                });
            } catch (error) {
                const reason = storeLifecycleReason(error);
                if (reason !== undefined) throw new StoreLifecycleError(reason);
                if (isLaneFull(error)) throw new LaneFullError();
                throw error;
            }
            if (isModuleTransportGenerationChangedResult(result)) {
                throw new ConnectionIdentityChangedError();
            }
            return result;
        },
        async ensureRoute(args): Promise<void> {
            transport.forgetRoute(args.sessionId, args.projectRoot);
        },
    };
}

/** The configuration slice the factory reads; `EidnaraConfig` satisfies it. */
export interface KernelClientConfig {
    memory?: { enabled?: boolean };
    /** The files that turned memory off, which a plugin's loader adds and no configuration file sets. It moves no switch. */
    memoryOffSources?: readonly MemoryOffSource[];
    host?: { connection_file?: string };
    /**
     * The scope as the plugin's loader left it, `"session"` wherever the daemon counts it so, beside the list. A list that
     * reads and names no tool holds to no session's end; one that cannot be read is every tool, and is not here.
     */
    retention?: { transient_scope?: string; transient_tools?: readonly string[] };
}

interface SharedKernelState {
    module: HostModuleTransport;
    adapter: KernelTransport;
    /** Process-unique per state, so the identity a client's view reports also changes when this state is evicted and a replacement's fresh module starts its generations from zero. */
    epoch: number;
    tokens: TokenCache;
    /** The `module.generation` the tokens were minted under; a later generation means the connection was invalidated, so the daemon behind the connection file may differ and the tokens are discarded. */
    tokenGeneration: number;
    /** Calls that have selected this state's adapter and not yet settled. A state with active calls is never evicted: it must stay the live state for its connection file until they settle, so the tokens in their responses land in the cache of the state that served them and a session close can still reach its routes. */
    activeCalls: number;
    /** What clients hold: views that resolve to the live state for this connection file on every use, so a client that outlives this state's eviction follows the map to its replacement — its transport never redials the evicted `module`, and its tokens are never carried from one daemon to the next. */
    transport: KernelTransport;
    tokenStore: TokenStore;
    /** The set orders project roots from least to most recently resolved and bounds per-project token buckets. */
    tokenProjectOrder: Set<string>;
}

/** Cap on project roots whose token buckets the shared cache retains per connection file; resolving a client past the cap evicts the least-recently-resolved root's tokens. */
export const MAX_TOKEN_CACHE_PROJECTS = 32;

/** Cap on connection files whose shared transports the process retains: a long-lived host that `/cd`s across projects with distinct `connection_file` values would otherwise accumulate one live transport — socket, token cache, route cache — per daemon configuration forever. Resolving a client past the cap disconnects and drops the least-recently-resolved idle state; a state with calls in flight is skipped, so the map exceeds the cap only by the number of connection files busy at that moment and is trimmed again on the next resolution. A client resolved before its state's eviction reaches the replacement state through its views on its next use. */
export const MAX_CONNECTION_FILE_STATES = 8;

/** Every kernel operation resolves a client for its project root first; client resolution order therefore tracks token-cache access order. */
function touchTokenProject(shared: SharedKernelState, projectRoot: string): void {
    shared.tokenProjectOrder.delete(projectRoot);
    shared.tokenProjectOrder.add(projectRoot);
    while (shared.tokenProjectOrder.size > MAX_TOKEN_CACHE_PROJECTS) {
        const oldest: string | undefined = shared.tokenProjectOrder.values().next().value;
        if (oldest === undefined) break;
        shared.tokenProjectOrder.delete(oldest);
        shared.tokens.dropProject(oldest);
    }
}

/** The state's tokens, emptied first if the transport's connection generation moved since they were minted. */
function currentTokens(shared: SharedKernelState): TokenCache {
    const generation = shared.module.generation;
    if (generation !== shared.tokenGeneration) {
        for (const projectRoot of shared.tokenProjectOrder) shared.tokens.dropProject(projectRoot);
        shared.tokenProjectOrder.clear();
        shared.tokenGeneration = generation;
    }
    return shared.tokens;
}

const sharedByConnectionFile = new Map<string, SharedKernelState>();

/** Drops and disconnects the least-recently-resolved idle states until the map is within the cap. A state with calls in flight is skipped and stays the live state for its key, and so is `keep`, the state the caller is resolving right now: with every other state busy it would otherwise be the only candidate and be dropped before its first call. */
function trimSharedStates(keep: SharedKernelState): void {
    if (sharedByConnectionFile.size <= MAX_CONNECTION_FILE_STATES) return;
    for (const [key, shared] of sharedByConnectionFile) {
        if (shared === keep || shared.activeCalls > 0) continue;
        sharedByConnectionFile.delete(key);
        shared.module.disconnect();
        if (sharedByConnectionFile.size <= MAX_CONNECTION_FILE_STATES) return;
    }
}

/** Tags the key so the managed default (`undefined`, may demand-start) never shares a state with an explicit empty path (`""`, never demand-starts); `resolveConnectionOrigin` distinguishes them by presence, not value. */
function connectionFileKey(connectionFile: string | undefined): string {
    return connectionFile === undefined ? "managed-default" : `explicit:${connectionFile}`;
}

/** The live state for a connection file, created if its previous state was evicted, or first asked for by a client that reads memory as off; a hit does not count as a resolution, so recency still tracks `createKernelClient` for a client that reads memory as on, and one that reads it as off moves no place. */
function liveState(connectionFile: string | undefined): SharedKernelState {
    return (
        sharedByConnectionFile.get(connectionFileKey(connectionFile)) ?? sharedState(connectionFile)
    );
}

function viewIdentity(state: SharedKernelState): string {
    return `${state.epoch}:${state.adapter.connectionIdentity?.() ?? ""}`;
}

function liveTransport(connectionFile: string | undefined): KernelTransport {
    return {
        connectionFileExists: () => liveState(connectionFile).adapter.connectionFileExists(),
        connectionIdentity: () => viewIdentity(liveState(connectionFile)),
        personOf: (...session) => liveState(connectionFile).adapter.personOf?.(...session),
        async call(args) {
            // The view's identity wraps the adapter's; the adapter compares against its own, so the wrapper is checked here and stripped before delegation.
            const state = liveState(connectionFile);
            let delegated = args;
            if (args.connectionIdentity !== undefined) {
                const [epoch, ...rest] = args.connectionIdentity.split(":");
                if (Number(epoch) !== state.epoch) throw new ConnectionIdentityChangedError();
                delegated = { ...args, connectionIdentity: rest.join(":") };
            }
            state.activeCalls += 1;
            try {
                return await state.adapter.call(delegated);
            } finally {
                state.activeCalls -= 1;
            }
        },
        ensureRoute: (args) => liveState(connectionFile).adapter.ensureRoute(args),
    };
}

/** Every access goes through `currentTokens`, so tokens minted before a reconnect are gone before they can be read or written past. A write that names the connection identity it was served under is dropped when that identity is no longer the live one, so a response from a connection that has since been replaced cannot seed the replacement's cache. Writes touch the project first, so a bucket a retained client fills in a replacement state is tracked by `tokenProjectOrder` and stays subject to `MAX_TOKEN_CACHE_PROJECTS`. */
function liveTokenStore(connectionFile: string | undefined): TokenStore {
    const readable = (): TokenCache => currentTokens(liveState(connectionFile));
    const writable = (root: string, identity: string | undefined): TokenCache | undefined => {
        const state = liveState(connectionFile);
        if (identity !== undefined && identity !== viewIdentity(state)) return undefined;
        const tokens = currentTokens(state);
        touchTokenProject(state, root);
        return tokens;
    };
    return {
        remember: (root, rows, knownAsOf, identity) =>
            writable(root, identity)?.remember(root, rows, knownAsOf, identity),
        rememberTokens: (root, tokens, knownAsOf, identity) =>
            writable(root, identity)?.rememberTokens(root, tokens, knownAsOf, identity),
        get: (root, objectId, identity) => readable().get(root, objectId, identity),
        knownAsOfFor: (root) => readable().knownAsOfFor(root),
        dropProject: (root) => {
            const state = liveState(connectionFile);
            currentTokens(state).dropProject(root);
            state.tokenProjectOrder.delete(root);
        },
        size: (root) => readable().size(root),
    };
}

/** One fenced store per caller-owned cache and connection file, so every client resolved over the same cache shares the store and its record of the connection the tokens were minted under. */
const fencedStores = new WeakMap<TokenCache, Map<string, TokenStore>>();

/** A caller-owned cache fenced to the live connection for `connectionFile` by the same rule as the shared cache: every access first compares the live state's epoch and connection generation with the ones the cache was last used under and empties it when either moved, and a write naming a connection identity that is no longer live is dropped. The caller bounds the cache's project set; the shared cache's `MAX_TOKEN_CACHE_PROJECTS` does not apply to it. */
function fencedTokenStore(connectionFile: string | undefined, cache: TokenCache): TokenStore {
    const key = connectionFileKey(connectionFile);
    let byConnection = fencedStores.get(cache);
    if (!byConnection) {
        byConnection = new Map();
        fencedStores.set(cache, byConnection);
    }
    const existing = byConnection.get(key);
    if (existing) return existing;
    let mintedUnder: { epoch: number; generation: number } | undefined;
    const current = (): TokenCache => {
        const state = liveState(connectionFile);
        const generation = state.module.generation;
        if (
            mintedUnder === undefined ||
            mintedUnder.epoch !== state.epoch ||
            mintedUnder.generation !== generation
        ) {
            cache.clear();
            mintedUnder = { epoch: state.epoch, generation };
        }
        return cache;
    };
    const writable = (identity: string | undefined): TokenCache | undefined => {
        if (identity !== undefined && identity !== viewIdentity(liveState(connectionFile))) {
            return undefined;
        }
        return current();
    };
    const store: TokenStore = {
        remember: (root, rows, knownAsOf, identity) =>
            writable(identity)?.remember(root, rows, knownAsOf, identity),
        rememberTokens: (root, tokens, knownAsOf, identity) =>
            writable(identity)?.rememberTokens(root, tokens, knownAsOf, identity),
        get: (root, objectId, identity) => current().get(root, objectId, identity),
        knownAsOfFor: (root) => current().knownAsOfFor(root),
        dropProject: (root) => current().dropProject(root),
        size: (root) => current().size(root),
    };
    byConnection.set(key, store);
    return store;
}

let nextSharedStateEpoch = 0;

function sharedState(connectionFile: string | undefined): SharedKernelState {
    const key = connectionFileKey(connectionFile);
    let shared = sharedByConnectionFile.get(key);
    if (shared) {
        // Map insertion order doubles as recency order, so a hit re-inserts its entry.
        sharedByConnectionFile.delete(key);
        sharedByConnectionFile.set(key, shared);
        return shared;
    }
    const module = new HostModuleTransport(connectionFile);
    nextSharedStateEpoch += 1;
    shared = {
        module,
        adapter: createKernelTransport(module),
        epoch: nextSharedStateEpoch,
        tokens: new TokenCache(),
        tokenGeneration: module.generation,
        activeCalls: 0,
        transport: liveTransport(connectionFile),
        tokenStore: liveTokenStore(connectionFile),
        tokenProjectOrder: new Set(),
    };
    sharedByConnectionFile.set(key, shared);
    trimSharedStates(shared);
    return shared;
}

interface KernelClientIdentity {
    sessionId: string;
    projectRoot: string;
    config: KernelClientConfig;
    /** Aborted at the end of the plugin instance or Pi runtime that the client works for. */
    lifetime?: AbortSignal;
}

/**
 * `transport` for the clients of one plugin instance or Pi runtime. Once `lifetime` is aborted, none of their calls
 * begins, one that waits sends nothing, and one that was sent is cancelled as by its caller. An operation that was under
 * way asks a second time by itself, and would dial behind the sweep over the connections, or go on over the connection of
 * another instance. The transport stays open for that instance.
 */
function within(lifetime: AbortSignal, transport: KernelTransport): KernelTransport {
    const run = async <Args extends { signal?: AbortSignal }, Answer>(
        begin: (args: Args) => Promise<Answer>,
        args: Args,
    ): Promise<Answer> => {
        try {
            lifetime.throwIfAborted();
            const signal = AbortSignal.any(args.signal ? [lifetime, args.signal] : [lifetime]);
            return await begin({ ...args, signal });
        } catch (error) {
            // A `HostCallError` says whether the request was sent. Behind any other failure the daemon has not run it.
            if (!lifetime.aborted || isHostCallError(error)) throw error;
            throw new HostCallError(
                "not_sent",
                "the plugin instance of this call has ended",
                "session_closed",
            );
        }
    };
    const connectionIdentity = transport.connectionIdentity?.bind(transport);
    return {
        connectionFileExists: () => !lifetime.aborted && transport.connectionFileExists(),
        ...(connectionIdentity && {
            connectionIdentity: () => (lifetime.aborted ? "ended" : connectionIdentity()),
        }),
        personOf: (...of) => (lifetime.aborted ? undefined : transport.personOf?.(...of)),
        call: (args) => run((bounded) => transport.call(bounded), args),
        ensureRoute: (args) => run((bounded) => transport.ensureRoute(bounded), args),
    };
}

/** A client either shares the process-wide transport for its connection file, or brings its own transport. A token's `known_as_of` is a position in one daemon's event sequence, so a cache must not outlive the daemon its tokens came from: on the shared transport, explicit `tokens` are a caller-owned cache the client keeps apart from the shared one (a forked session that must not inherit its parent's positions), and the factory fences it to the live connection exactly as it fences the shared cache. On a custom transport the caller owns the fencing; without `tokens` each client gets a fresh cache, and passing `tokens` keeps mutation-token continuity across clients on that transport. */
export type CreateKernelClientArgs = KernelClientIdentity & {
    transport?: KernelTransport;
    tokens?: TokenCache;
};

/** Applies `memory.enabled` to every client. Enabled clients for the same connection file share a transport (one dial, one route cache) and a token cache (tokens are keyed by project, not session), and take the root the transport canonicalizes, so a symlinked and a resolved spelling of one project derive the same operation keys and token bucket as the route they are bound to. A client that reads memory as off takes the root in the same form, and keeps no token. */
export function createKernelClient(args: CreateKernelClientArgs): KernelClient {
    const enabled = args.config.memory?.enabled !== false;
    // The state of an ended instance's client would take the place of one that a live instance has.
    const shared =
        args.transport || !enabled || args.lifetime?.aborted
            ? null
            : sharedState(args.config.host?.connection_file);
    const projectRoot = args.transport
        ? args.projectRoot
        : (shared?.module.canonicalRoot(args.projectRoot) ?? realPathOrSelf(args.projectRoot));
    if (shared) {
        currentTokens(shared);
        touchTokenProject(shared, projectRoot);
    }
    const tokens: TokenStore =
        shared && args.tokens
            ? fencedTokenStore(args.config.host?.connection_file, args.tokens)
            : ((enabled ? args.tokens : undefined) ?? shared?.tokenStore ?? new TokenCache());
    // A client that reads memory as off takes a shared state, and can evict one, once one of these needs it, and not here:
    // a call of the user's list or a mark, the agent's `create`, which asks whom the session's route names ahead of its
    // commit, and the status's line on whom the session's memory commands read as.
    const transport =
        args.transport ?? shared?.transport ?? liveTransport(args.config.host?.connection_file);
    return new KernelClient({
        transport: args.lifetime ? within(args.lifetime, transport) : transport,
        tokens,
        enabled,
        memoryOffSources: args.config.memoryOffSources,
        toTheEnd:
            args.config.retention?.transient_scope === "session" &&
            args.config.retention.transient_tools?.length !== 0,
        sessionId: args.sessionId,
        projectRoot,
    });
}

/** Binds one configuration so consumers resolve clients by session and project root alone. */
export function kernelClientResolver(
    config: KernelClientConfig,
    lifetime?: AbortSignal,
): KernelClientResolver {
    return ({ sessionId, projectRoot }) =>
        createKernelClient({ sessionId, projectRoot, config, lifetime });
}

/** Releases every route the shared transport for `config` holds for `sessionId`. Each session's first call opens a host route per project root, and the host's route capacity is finite and shared across connections, so a long-lived process that serves many sessions must release them at session end rather than at connection teardown. A connection file with no live shared state has no routes to release. */
export function closeKernelSession(config: KernelClientConfig, sessionId: string): void {
    sharedByConnectionFile
        .get(connectionFileKey(config.host?.connection_file))
        ?.module.closeSession(sessionId);
}

/** Ends the calls that run or wait over the kernel transports of the process, and lets go of their connections. The end of the last plugin instance calls it ahead of the sweep over the connections, which knows nothing of a call that has none yet. The transports stay for the clients of the next instance. That a client of an ended instance begins no other call is up to its `lifetime`. */
export function disconnectKernelTransports(): void {
    for (const { module } of sharedByConnectionFile.values()) module.disconnect();
}

/** Disconnects every shared transport and drops the shared token caches between test cases; a test that dialed would otherwise leave its socket and route cache to the next one. */
export function resetKernelClientsForTest(): void {
    for (const shared of sharedByConnectionFile.values()) shared.module.disconnect();
    sharedByConnectionFile.clear();
}

/** `sharedByConnectionFile` orders live connection-file states from least to most recently resolved. */
export function sharedConnectionFilesForTest(): string[] {
    return [...sharedByConnectionFile.keys()];
}

/** Returns live shared state for `config`, or `undefined` when no client has taken it. */
export function sharedStateForTest(
    config: KernelClientConfig,
): Pick<SharedKernelState, "module" | "transport"> | undefined {
    const shared = sharedByConnectionFile.get(connectionFileKey(config.host?.connection_file));
    return shared ? { module: shared.module, transport: shared.transport } : undefined;
}
