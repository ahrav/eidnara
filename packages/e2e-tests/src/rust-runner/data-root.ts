/** A Unix socket's address takes 107 bytes, and the fixture binds `direct-host-control.sock` in its data root. */
const ROOT_LIMIT = 107 - "/direct-host-control.sock".length;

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
