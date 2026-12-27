import {
    HostClient,
    type HostClientOptions,
    isConnectTransient,
} from "@eidnara/opencode/shared/host-client";

/** The most setups of one {@link dialDaemon}. */
export const DIAL_TRIES = 5;
const PAUSE_MS = 250;

/**
 * `HostClient.connect` for a test. Where many daemons and harnesses start at once, the setup of a connection can take
 * longer than the time that the client gives it, and the product's transport dials again then. No request goes out ahead
 * of a setup, so it is made again here too, each time within that same bound. What does not pass by itself is thrown at
 * once.
 */
export async function dialDaemon(options: HostClientOptions): Promise<HostClient> {
    for (let tries = 1; ; tries += 1) {
        try {
            return await HostClient.connect(options);
        } catch (error) {
            if (tries === DIAL_TRIES || !isConnectTransient(error)) throw error;
            await Bun.sleep(PAUSE_MS);
        }
    }
}
