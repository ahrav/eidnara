/**
 * A table of mounts as Linux writes it: `/`, where programs run, and a mount at `root` with `options`. The kernel
 * writes a space, a tab, a line's end and a backslash of a path by its octal number.
 */
export function mountTable(root: string, options: string): string {
    const at = root.replace(
        /[ \t\n\\]/g,
        (char) => `\\${char.charCodeAt(0).toString(8).padStart(3, "0")}`,
    );
    return `/dev/root / ext4 rw 0 0\n/dev/data ${at} ext4 ${options} 0 0\n`;
}

/** What a user reads of a data root on which no program may run, by hand. `quoted` is its path as a shell takes it. */
export const noProgramRuns = (quoted: string): string =>
    "Eidnara's daemon cannot run from its data root: its file system runs no program or is unsupported. " +
    "Set XDG_DATA_HOME, for the harness and `eidnara`, to a local-disk directory where programs run. " +
    "First copy what the old one holds, or memories and OpenCode's sessions stay behind " +
    `(README: "Another \`XDG_DATA_HOME\`"). Data root: ${quoted}.`;

/** What a user reads where the table of mounts did not tell on what file system the data root is, by hand. */
export const mountNotTold = (quoted: string): string =>
    "Eidnara starts no daemon on its data root: the table of mounts, /proc/self/mounts, did not tell what file system " +
    `it is on. Where this process cannot read that table, another data root does not help. Data root: ${quoted}.`;
