/** The socket that the fixture binds in its data root. */
export const CONTROL_FILE = "direct-host-control.sock";
/** The most bytes of a data root, since a Unix socket's address takes 107. */
export const ROOT_LIMIT = 107 - `/${CONTROL_FILE}`.length;

/** Throws where the fixture cannot bind its control socket in `dataDir`: it would end before it is ready. */
export function requireShortRoot(dataDir: string): void {
    const bytes = Buffer.byteLength(dataDir);
    if (bytes > ROOT_LIMIT) {
        const limit = `over the ${ROOT_LIMIT} at which the fixture's control socket binds`;
        throw new Error(
            `the data root ${dataDir} has ${bytes} bytes, ${limit}: name a shorter TMPDIR`,
        );
    }
}
