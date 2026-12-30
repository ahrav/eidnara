import { dirname } from "node:path";
import { eidnaraUserConfigBasePath, homeFault } from "@eidnara/opencode/config/config-paths";
import { checkNesting, leadsNowhere, readTierFile } from "@eidnara/opencode/config/fold-authority";
import { type ShownSettings, shownSettings } from "@eidnara/opencode/config/schema/shown-settings";
import { parseConfigJsonc } from "@eidnara/opencode/shared/jsonc-parser";
import { isRecord } from "@eidnara/opencode/shared/record-type-guard";
import { NO_TARGET } from "./paths";

/**
 * Why the plugins take nothing from a configuration file of Eidnara: it cannot be opened or read, or it is larger than
 * they read, or it holds no valid JSONC object or one nested deeper than they read.
 */
export type TierRefusal = "unreadable" | "syntax";

export const NO_SETTINGS: ShownSettings = { settings: [], unknown: 0 };

interface TierReading {
    /** The object in the file, with each secret that it holds, so it is masked for whatever shows it. */
    readonly written: Readonly<Record<string, unknown>>;
    /** What a public report can tell of `written`. */
    readonly shown: ShownSettings;
    readonly refusal?: TierRefusal;
    /** The reason of `refusal`, with the path. */
    readonly parseError?: string;
}

const EMPTY: TierReading = { written: {}, shown: NO_SETTINGS };

function refused(path: string, refusal: TierRefusal, error: unknown): TierReading {
    const reason = error instanceof Error ? error.message : String(error);
    return { ...EMPTY, refusal, parseError: `${path}: ${reason}` };
}

/**
 * The configuration file of Eidnara at `path`, by the limits of the plugins' loaders, as it is written: ahead of what
 * stands for a variable, of the defaults and of the other tier.
 */
export function readConfigurationTier(path: string, tier: "user" | "project"): TierReading {
    // What stands at `path` then is no file of the user's that a reader reads.
    const fault = tier === "user" ? homeFault() : undefined;
    if (fault) return { ...EMPTY, refusal: "unreadable", parseError: fault.sentence };
    // A link came or went since `path` was made, so the home leads to another place by now, and no reader reads this one.
    const base = tier === "user" ? eidnaraUserConfigBasePath() : undefined;
    if (base !== undefined && dirname(base) !== dirname(path))
        return refused(path, "unreadable", "the configuration home leads elsewhere by now");
    let text: string;
    try {
        text = readTierFile(path, tier).rawText;
    } catch (error) {
        if ((error as NodeJS.ErrnoException).code !== "ENOENT")
            return refused(path, "unreadable", error);
        return leadsNowhere(path)
            ? { ...EMPTY, refusal: "unreadable", parseError: NO_TARGET }
            : EMPTY;
    }
    try {
        checkNesting(text);
        const written = parseConfigJsonc(text);
        if (!isRecord(written)) throw new Error("the top level is no JSON object");
        return { written, shown: shownSettings(written) };
    } catch (error) {
        return refused(path, "syntax", error);
    }
}
