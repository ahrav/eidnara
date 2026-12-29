/**
 *
 *
 *   canonical              Pi
 *   --------------------   --------------------
 *   openai/<model>         openai-codex/<model>
 *   google/<model>         google/<model>
 *
 * A Pi `google-antigravity/<model>` ref stays as written when Pi is asked for a model, since that provider exists in
 * Pi only where an extension registers it, and reads as `google/<model>` in the canonical form.
 *
 * `remapProviderPrefix` translates only the prefix before the first slash.
 * `remapProviderPrefix` preserves suffixes containing additional slashes byte-for-byte.
 * Scoped or otherwise unknown provider prefixes are identities.
 *
 */

const CANONICAL_TO_PI_PROVIDER: Readonly<Record<string, string>> = {
    openai: "openai-codex",
};

const PI_TO_CANONICAL_PROVIDER: Readonly<Record<string, string>> = {
    "openai-codex": "openai",
    "google-antigravity": "google",
};

/**
 * Own-property lookups keep `constructor/model` and `toString/model` unchanged.
 * */
function remapProviderPrefix(ref: string, map: Readonly<Record<string, string>>): string {
    if (typeof ref !== "string") return ref;
    const slash = ref.indexOf("/");
    if (slash <= 0) return ref;
    const provider = ref.slice(0, slash);
    if (!Object.hasOwn(map, provider)) return ref;
    return `${map[provider]}${ref.slice(slash)}`;
}

/**
 * */
export function piModelRefToCanonical(ref: string): string {
    return remapProviderPrefix(ref, PI_TO_CANONICAL_PROVIDER);
}

/**
 * `resolveModelRefForPi` resolves both `openai/<model>` and `openai-codex/<model>` to `openai-codex/<model>`, and
 * returns `google/<model>` and `google-antigravity/<model>` unchanged.
 * */
export function resolveModelRefForPi(ref: string): string {
    return remapProviderPrefix(ref, CANONICAL_TO_PI_PROVIDER);
}

/**
 * `modelRefLookupOrder` places the raw input after the canonical candidate when they differ, then every other
 * spelling that Pi has of the provider, since a config can name a model by any of them.
 * `modelRefLookupOrder` returns one candidate for unknown provider prefixes and for a name without one.
 */
export function modelRefLookupOrder(ref: string): string[] {
    const canonical = piModelRefToCanonical(ref);
    const slash = canonical.indexOf("/");
    if (slash <= 0) return [ref];
    const spellings = Object.entries(PI_TO_CANONICAL_PROVIDER)
        .filter(([, provider]) => provider === canonical.slice(0, slash))
        .map(([spelling]) => `${spelling}${canonical.slice(slash)}`);
    return [...new Set([canonical, ref, ...spellings])];
}
