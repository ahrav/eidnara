/**
 * `resolveConnectionOrigin` uses configuration inputs, not resolved paths;
 * any configured path, including a canonical path, is `explicit`.
 */

export type ConnectionOrigin = "managed-default" | "explicit" | "injected";

export interface ConnectionOriginInput {
    connectionFile?: string | undefined;
    injected?: boolean;
}

export function resolveConnectionOrigin(input: ConnectionOriginInput): ConnectionOrigin {
    if (input.injected) return "injected";
    if (input.connectionFile !== undefined) return "explicit";
    return "managed-default";
}

/**
 * Tells one daemon's state from another's. It tags the key so the managed default (`undefined`, may demand-start) never
 * shares a state with an explicit empty path (`""`, never demand-starts), as `resolveConnectionOrigin` does. The note of
 * a session's deletion keeps the key on disk, so another spelling of it strands the notes that stand.
 */
export function connectionFileKey(connectionFile: string | undefined): string {
    return connectionFile === undefined ? "managed-default" : `explicit:${connectionFile}`;
}

export function mayDemandStart(origin: ConnectionOrigin): boolean {
    return origin === "managed-default";
}
