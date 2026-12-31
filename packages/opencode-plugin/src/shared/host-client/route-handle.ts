import type { RouteMemoryOff } from "./memory-off";
import type { RouteAnswer } from "./route-answer";
import type { AddressDifferences, CredentialDifferences, ModelExecutionProvider } from "./types";

const connectionToken = new WeakMap<RouteHandle, object>();

/**
 * Handles constructed with `new RouteHandle` never pass `belongsToConnection`.
 */
export class RouteHandle implements RouteAnswer {
    readonly channel: number;
    readonly epoch: number;
    /** The host's comparison of the route's credentials with its own; absent if the host compared none. */
    readonly credentialDifferences?: CredentialDifferences;
    /** The providers that neither the route nor the host has a credential for; absent if the host compared none. */
    readonly keyless?: readonly ModelExecutionProvider[];
    /** Why the host has no runner for the route's harness; absent where it said nothing of that. */
    readonly harnessUnavailable?: string;
    /** The host's comparison of what the route states of its harness's addresses with what it keeps; absent if it compared none. */
    readonly addressDifferences?: AddressDifferences;
    /** The file that turned the route's memory off at its open; absent where the host named none. */
    readonly memoryOff?: RouteMemoryOff;

    constructor(channel: number, epoch: number, answer: RouteAnswer = {}) {
        if (!Number.isInteger(channel) || channel <= 0 || channel > 0xffff) {
            throw new RangeError(`route channel must be an integer in 1..65535, got ${channel}`);
        }
        if (!Number.isInteger(epoch) || epoch <= 0 || epoch > 0xffff_ffff) {
            throw new RangeError(`route epoch must be an integer in 1..4294967295, got ${epoch}`);
        }
        this.channel = channel;
        this.epoch = epoch;
        const { credentialDifferences, keyless, harnessUnavailable, addressDifferences } = answer;
        if (answer.memoryOff) this.memoryOff = answer.memoryOff;
        if (credentialDifferences) this.credentialDifferences = credentialDifferences;
        if (keyless) this.keyless = keyless;
        if (addressDifferences) this.addressDifferences = addressDifferences;
        if (harnessUnavailable) this.harnessUnavailable = harnessUnavailable;
        Object.freeze(this);
    }
}

export function createRouteHandle(
    channel: number,
    epoch: number,
    token: object,
    answer?: RouteAnswer,
): RouteHandle {
    const handle = new RouteHandle(channel, epoch, answer);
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
