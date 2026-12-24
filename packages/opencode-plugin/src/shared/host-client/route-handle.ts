import type { CredentialDifferences } from "./types";

const connectionToken = new WeakMap<RouteHandle, object>();

/**
 * Handles constructed with `new RouteHandle` never pass `belongsToConnection`.
 */
export class RouteHandle {
    readonly channel: number;
    readonly epoch: number;
    /** The host's comparison of the route's credentials with its own; absent if the host compared none. */
    readonly credentialDifferences?: CredentialDifferences;

    constructor(channel: number, epoch: number, credentialDifferences?: CredentialDifferences) {
        if (!Number.isInteger(channel) || channel <= 0 || channel > 0xffff) {
            throw new RangeError(`route channel must be an integer in 1..65535, got ${channel}`);
        }
        if (!Number.isInteger(epoch) || epoch <= 0 || epoch > 0xffff_ffff) {
            throw new RangeError(`route epoch must be an integer in 1..4294967295, got ${epoch}`);
        }
        this.channel = channel;
        this.epoch = epoch;
        if (credentialDifferences) this.credentialDifferences = credentialDifferences;
        Object.freeze(this);
    }
}

export function createRouteHandle(
    channel: number,
    epoch: number,
    token: object,
    credentialDifferences?: CredentialDifferences,
): RouteHandle {
    const handle = new RouteHandle(channel, epoch, credentialDifferences);
    connectionToken.set(handle, token);
    return handle;
}

export class StaleRouteHandleError extends Error {
    readonly code = "stale_route_handle";

    constructor(readonly handle: RouteHandle) {
        super(
            `route handle (${handle.channel}, ${handle.epoch}) is not live on the current connection`,
        );
        this.name = "StaleRouteHandleError";
    }
}

export function newConnectionToken(): object {
    return Object.freeze({});
}

/** True when `handle` was created for the connection identified by `token`. */
export function belongsToConnection(handle: RouteHandle, token: object): boolean {
    const owner = connectionToken.get(handle);
    // An unregistered handle has no owner; it must not match a nullish token.
    return owner !== undefined && owner === token;
}

/* */
export function assertBelongsToConnection(handle: RouteHandle, token: object): void {
    if (!belongsToConnection(handle, token)) {
        throw new StaleRouteHandleError(handle);
    }
}
