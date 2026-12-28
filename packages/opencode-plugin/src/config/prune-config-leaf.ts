function isPlainObject(value: unknown): value is Record<string, unknown> {
    return typeof value === "object" && value !== null && !Array.isArray(value);
}

/**
 * Removes each path of `relativePaths` from one copy of `block`, in order. A path removes its leaf,
 * or the first existing segment whose value fails `isPlainObject`. `removed` holds one entry per
 * path: the removed prefix, or `null` if the path is empty or traversal reaches a missing key.
 * Keys may contain dots, so a removed prefix stays segmented.
 *
 * `pruneConfigLeaves` copies `block` once. Paths that traverse the same prefix reuse the copy at
 * that prefix, and `block` and its nested objects stay unchanged.
 */
export function pruneConfigLeaves(
    block: Record<string, unknown>,
    relativePaths: readonly (readonly PropertyKey[])[],
): { block: Record<string, unknown>; removed: (PropertyKey[] | null)[] } {
    const result: Record<string, unknown> = { ...block };
    const copies = new Set<Record<string, unknown>>([result]);
    const removed = relativePaths.map((path) => pruneCopiedLeaf(result, path, copies));
    return { block: result, removed };
}

/** Said of a setting that lost an entry to {@link dropFailedEntries}. */
export const ENTRY_DROPPED =
    "a field is missing or wrong that has no default, so what held it counts as not set. The rest of the file counts as it stands.";

/**
 * `patched` without each entry that `issues` still name behind the pruning: the field that was pruned is one that its entry
 * cannot do without, as `connection_file` in `host` and `template` in a command. `keys` are the settings that lost one.
 */
export function dropFailedEntries(
    patched: Record<string, unknown>,
    issues: readonly { readonly path: readonly PropertyKey[] }[],
): { patched: Record<string, unknown>; keys: string[] } {
    const { block, removed } = pruneConfigLeaves(
        patched,
        // A setting that takes one of several forms is named itself, and not the field that is missing.
        issues.map(({ path }) => path.slice(0, Math.max(1, path.length - 1))),
    );
    return {
        patched: block,
        keys: [...new Set(removed.flatMap((path) => path?.slice(0, 1) ?? []))].map(String),
    };
}

/** `copies` tracks objects owned by the result; `pruneCopiedLeaf` mutates only members of `copies`. */
function pruneCopiedLeaf(
    root: Record<string, unknown>,
    relativePath: readonly PropertyKey[],
    copies: Set<Record<string, unknown>>,
): PropertyKey[] | null {
    if (relativePath.length === 0) return null;
    let cursor = root;
    for (let i = 0; i < relativePath.length - 1; i++) {
        const seg = String(relativePath[i]);
        const child = cursor[seg];
        if (!isPlainObject(child)) {
            if (!(seg in cursor)) return null;
            delete cursor[seg];
            return relativePath.slice(0, i + 1);
        }
        let copy = child;
        if (!copies.has(child)) {
            copy = { ...child };
            copies.add(copy);
            cursor[seg] = copy;
        }
        cursor = copy;
    }
    const leaf = String(relativePath[relativePath.length - 1]);
    if (!(leaf in cursor)) return null;
    delete cursor[leaf];
    return [...relativePath];
}
