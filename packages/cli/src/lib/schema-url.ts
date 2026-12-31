/**
 * The address that setup and doctor write into the `$schema` line of the user configuration.
 *
 * `main` runs ahead of every release, so its schema can describe what an installed release does not
 * do. A build made from a release's tag therefore names the schema at that tag, and every other
 * build names the one on `main`.
 */

const OWN_SCHEMA_URL =
    /^https:\/\/raw\.githubusercontent\.com\/ahrav\/eidnara\/[^/]+\/assets\/eidnara\.schema\.json$/;

/** A release's tag, as `eidnara-2026.12.29` or `eidnara-2026.12.28.4`. */
const RELEASE_TAG = /^eidnara-\d{4}\.\d{2}\.\d{2}(\.\d+)?$/;

// The package's build script defines this as the release tag that the checkout stands at, or as
// `main`. Nothing defines it where the sources run unbundled, as under `bun test`.
declare const __EIDNARA_BUILD_REF__: string | undefined;

/** The ref that this build was made from, as the build script found it. */
export function buildRef(): string | undefined {
    return typeof __EIDNARA_BUILD_REF__ === "string" ? __EIDNARA_BUILD_REF__ : undefined;
}

/** The address of the schema for a build made from `ref`: the tag's for a release tag, else `main`'s. */
export function schemaUrl(ref: string | undefined): string {
    const at = ref !== undefined && RELEASE_TAG.test(ref) ? ref : "main";
    return `https://raw.githubusercontent.com/ahrav/eidnara/${at}/assets/eidnara.schema.json`;
}

/**
 * The `$schema` value that setup writes over `existing`, or `undefined` where the line stays as it
 * is. A file without the line gets this build's address. A line that names Eidnara's schema at
 * another ref was written by another build and follows this one. Any other value is the user's.
 */
export function schemaLine(existing: unknown, ref: string | undefined): string | undefined {
    const own = schemaUrl(ref);
    if (!existing) return own;
    if (typeof existing === "string" && existing !== own && OWN_SCHEMA_URL.test(existing))
        return own;
    return undefined;
}
