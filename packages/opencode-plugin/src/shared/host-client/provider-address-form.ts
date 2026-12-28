import { MODEL_EXECUTION_PROVIDERS } from "./credential-fingerprint";

/**
 * The entry of a provider that the harness calls at the provider's own address, or does not call, since its configuration
 * only switches it off or the user has no credential for it. Of Bedrock it says that the harness's own configuration names
 * no other address than its environment does.
 */
export const NOT_MOVED = "not_moved";

const VISIBLE = /^[!-~]{1,4096}$/;
const ADDRESS =
    /^https?:\/\/(?:[a-z0-9._-]+|\[[0-9a-f:.]+\])(?::(?<port>[1-9]\d{0,4}))?(?:\/[^@?#\\]*)?$/;

/**
 * Whether a caller may state `value` for `provider` in `identity.provider_addresses`, as Section 7.1 of
 * `docs/host-wire-protocol.md` has it and `is_entry` of `crates/host-runtime/src/model_execution/provider_address.rs`
 * checks it. An address can hold a key in its path, so no error and no log holds one.
 */
export function isProviderAddress(provider: string, value: string): boolean {
    if (!MODEL_EXECUTION_PROVIDERS.some((known) => known === provider)) return false;
    if (value === NOT_MOVED) return true;
    if (provider === "amazon-bedrock" || !VISIBLE.test(value)) return false;
    const address = ADDRESS.exec(value);
    return address !== null && Number(address.groups?.port ?? 1) <= 65_535;
}
