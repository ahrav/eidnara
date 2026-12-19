/**
 * `claimOncePerProcess` returns `true` when it acquires the claim for `key` on `globalThis`, and
 * `false` while the claim is held. Duplicate module instances using the same `globalThis` and `key`
 * share the claim.
 */
export function claimOncePerProcess(key: symbol): boolean {
    const globals = globalThis as Record<symbol, unknown>;
    if (globals[key] === true) return false;
    globals[key] = true;
    return true;
}

export function releaseProcessClaimForTests(key: symbol): void {
    delete (globalThis as Record<symbol, unknown>)[key];
}
