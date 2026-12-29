/** The files that the daemon may open at once, and the more that it needs to serve every session that it admits. */
export interface OpenFilesShortage {
    readonly limit: number;
    readonly needed: number;
}

/** `shared_memory.open_files` of `host.status`, which the daemon sends only where its limit is below what it needs. */
export function parseOpenFiles(value: unknown): OpenFilesShortage | null {
    if (value === null || typeof value !== "object" || Array.isArray(value)) return null;
    const { limit, needed, ...others } = value as Record<string, unknown>;
    if (Object.keys(others).length > 0) return null;
    if (!Number.isSafeInteger(limit) || !Number.isSafeInteger(needed)) return null;
    const files = { limit: limit as number, needed: needed as number };
    return files.limit >= 0 && files.limit < files.needed ? files : null;
}

/** What a doctor says of a daemon that may open too few files. */
export function openFilesText({ limit, needed }: OpenFilesShortage): string {
    return `The daemon may open ${limit} files at once and needs ${needed} to serve every session that it admits, so it can refuse one before that. Raise the hard limit on open files (\`ulimit -Hn\`) for the shell that starts it, then run \`eidnara daemon restart\`.`;
}
