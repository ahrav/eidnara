import { closeSync, openSync } from "node:fs";
import { join } from "node:path";

/** Names the directory in which the processes of one run claim their ports. */
export const PORT_CLAIMS_ENV = "EIDNARA_E2E_PORT_CLAIMS";

const claimedHere = new Set<number>();

/**
 * Whether `port` is this call's to use. A picked port stays unbound until its `opencode serve` binds it, so a spawn at the
 * same time, in this process or in another of the run, could otherwise pick it again and reach the other's server.
 */
export function claimPort(port: number, claims = process.env[PORT_CLAIMS_ENV]): boolean {
    if (claimedHere.has(port)) return false;
    if (claims) {
        try {
            closeSync(openSync(join(claims, `port-${port}`), "wx"));
        } catch (error) {
            if ((error as NodeJS.ErrnoException).code === "EEXIST") return false;
            throw error;
        }
    }
    claimedHere.add(port);
    return true;
}
