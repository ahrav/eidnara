import { isAbsolute } from "node:path";
import type { NativeNetworkSettings } from "./native-launcher";

/** The proxy variables in both cases, as `PROXY_VARIABLES` of `crates/host-runtime/src/model_execution/network.rs`. */
export const PROXY_VARIABLES = [
    "HTTPS_PROXY",
    "https_proxy",
    "HTTP_PROXY",
    "http_proxy",
    "ALL_PROXY",
    "all_proxy",
    "NO_PROXY",
    "no_proxy",
] as const;

/** The variable that names a file of certificates to trust beside the usual roots. */
export const EXTRA_CA_VARIABLE = "NODE_EXTRA_CA_CERTS";

/** The launcher refuses a longer value (`network.rs` `MAX_VALUE_BYTES`). */
const MAX_VALUE_BYTES = 4 * 1024;
export const MAX_BYPASS_BYTES = 16 * 1024;

export function isProxyBypass(name: string): boolean {
    return name === "NO_PROXY" || name === "no_proxy";
}

type Environment = Readonly<Record<string, string | undefined>>;

/**
 * The network settings of `env` that go to the daemon with a start, or `undefined` of none. A setting that does not fit
 * is named with its reason and stops no start. `NODE_TLS_REJECT_UNAUTHORIZED` and `NODE_OPTIONS` are never handed on: one
 * turns the check of a certificate off, the other loads code.
 */
export function networkSettings(env: Environment): NativeNetworkSettings | undefined {
    const variables: Record<string, string> = {};
    const leftOut: NonNullable<NativeNetworkSettings["left_out"]> = {};
    for (const name of PROXY_VARIABLES) {
        const value = env[name];
        if (value === undefined) continue;
        const limit = isProxyBypass(name) ? MAX_BYPASS_BYTES : MAX_VALUE_BYTES;
        if (Buffer.byteLength(value) > limit) leftOut[name] = "value_too_long";
        else variables[name] = value;
    }
    const file = env[EXTRA_CA_VARIABLE];
    if (file && !isAbsolute(file)) leftOut[EXTRA_CA_VARIABLE] = "path_not_absolute";
    else if (file && Buffer.byteLength(file) > MAX_VALUE_BYTES)
        leftOut[EXTRA_CA_VARIABLE] = "value_too_long";
    const settings: NativeNetworkSettings = {
        ...(Object.keys(variables).length === 0 ? {} : { variables }),
        ...(file && !leftOut[EXTRA_CA_VARIABLE] ? { extra_ca_file: file } : {}),
        ...(Object.keys(leftOut).length === 0 ? {} : { left_out: leftOut }),
    };
    return Object.keys(settings).length === 0 ? undefined : settings;
}
