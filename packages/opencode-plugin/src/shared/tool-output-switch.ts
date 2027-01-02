import { activeReviewer, type activeReviewer as Reviewer } from "./asked-models";

type SwitchConfig = Parameters<typeof Reviewer>[0] & {
    enabled?: boolean;
    memory?: { enabled?: boolean };
    principal?: unknown;
    source_capture?: { enabled: boolean };
};

/**
 * Whether an agent can look up what tools printed in sessions of the project: `on` by the user's own
 * `source_capture.enabled`, and `off` where that switch alone keeps it from it. Neither where Eidnara or memory is off or
 * the session names its person, and where a review has the results stored without that switch. The daemon asks the file for
 * itself at each search.
 */
export function toolOutputSwitch(config: SwitchConfig): "on" | "off" | undefined {
    const isShut =
        config.enabled === false ||
        config.memory?.enabled === false ||
        config.principal !== undefined;
    if (isShut) return undefined;
    if (config.source_capture?.enabled) return "on";
    return activeReviewer(config) ? undefined : "off";
}

/** What a user is told once whose switch is on: earlier releases stored the results, and no agent could look them up. */
export function toolOutputNotice(config: SwitchConfig): string | undefined {
    if (toolOutputSwitch(config) !== "on") return undefined;
    return "Your agent can now look up what tools printed in this project in the last 30 days, since `source_capture.enabled` is on in your eidnara.jsonc. What it finds goes to the provider of the session that asks, which can be another one than that of the session in which the tool ran. To end this, set `source_capture.enabled` to false there. To keep one tool out of it, name that tool in `retention.transient_tools`.";
}
