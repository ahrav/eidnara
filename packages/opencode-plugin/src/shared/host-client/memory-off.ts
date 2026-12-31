import { isRecord } from "../record-type-guard";

const CAUSES = ["switch", "unread_file"] as const;
const TIERS = ["user", "project", "checkout_root"] as const;

/**
 * Reads `memory_off` of the answer to a `route.open`: the configuration file that turned the route's memory off as it
 * opened. A value of another form is an absent member. A cause or a tier that this client does not know is `undefined`, and
 * the memory is off all the same.
 */
export function readMemoryOff(value: unknown) {
    const { cause, tier, file } = isRecord(value) ? value : {};
    if (typeof cause !== "string" || typeof tier !== "string" || typeof file !== "string")
        return undefined;
    return {
        cause: CAUSES.find((known) => known === cause) ?? "other",
        tier: TIERS.find((known) => known === tier),
        unread: cause === "unread_file",
        // The host's word, in the form in which a text may show it.
        shownPath: file.slice(0, 64).replace(/[^\w.-]/g, "?"),
    };
}

export type RouteMemoryOff = Readonly<NonNullable<ReturnType<typeof readMemoryOff>>>;
