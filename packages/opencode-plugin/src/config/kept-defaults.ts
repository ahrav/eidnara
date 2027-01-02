import { parseConfigJsonc } from "../shared/jsonc-parser";
import { isRecord } from "../shared/record-type-guard";
import {
    eidnaraProjectConfigBasePath,
    eidnaraUserConfigBasePath,
    findTierFile,
    resolveEidnaraUserConfigPath,
} from "./config-paths";
import { readTierFile } from "./fold-authority";
import { keepsEarlierDefaults } from "./schema/earlier-defaults";
import { shownFilePath } from "./schema/eidnara";

/** What was on by default up to `eidnara-2026.12.29`. */
const ONCE_ON = {
    "memory.auto_search.enabled": "the search hint",
    temporal_awareness: "the time markers",
    "todowrite.enabled": "Pi's to-do list",
} as const;

type OnceOn = keyof typeof ONCE_ON;

/** Whether `tier` has a word on `key`. A block of another form is a word on all that stands in it. */
function names(tier: unknown, key: string): boolean {
    let at = tier;
    for (const name of key.split(".")) {
        if (!isRecord(at)) return true;
        if (!Object.hasOwn(at, name)) return false;
        at = at[name];
    }
    return true;
}

function written(base: string | undefined, tier: "user" | "project"): unknown {
    try {
        const path = base === undefined ? undefined : findTierFile(base);
        return path === undefined ? {} : parseConfigJsonc(readTierFile(path, tier).rawText);
    } catch {
        return {};
    }
}

/** What is on in the project at `root` since this installation stood before, and no settings file names it. */
function keptDefaults(root: string): OnceOn[] {
    if (!keepsEarlierDefaults()) return [];
    const tiers = [
        written(eidnaraUserConfigBasePath(), "user"),
        written(eidnaraProjectConfigBasePath(root), "project"),
    ];
    return (Object.keys(ONCE_ON) as OnceOn[]).filter(
        (key) => !tiers.some((tier) => names(tier, key)),
    );
}

const usersFile = (): string => {
    const path = resolveEidnaraUserConfigPath();
    return path === undefined ? "your eidnara.jsonc" : shownFilePath(path);
};

/** The line that turns `key` off, as it stands in a file without the block. */
const lineOff = (key: string): string =>
    key
        .split(".")
        .reduceRight<string>((value, name) => `{ "${name}": ${value} }`, "false")
        .slice(2, -2);

/** One line of the doctor for each of them: its value, why, and what turns it off. */
export function keptDefaultsLines(root: string): string[] {
    return keptDefaults(root).map(
        (key) =>
            `${key} is true (${ONCE_ON[key]}): no settings file names it, and Eidnara ran here before this became off in a new installation. To turn it off, put \`${lineOff(key)}\` into ${usersFile()}`,
    );
}

/** What the user is told once, or `undefined` where her files name each of them. */
export function keptDefaultsNotice(root: string): string | undefined {
    const kept = keptDefaults(root);
    if (kept.length === 0) return undefined;
    const features = kept.map((key) => ONCE_ON[key]);
    const listed = [features.slice(0, -1).join(", "), features.at(-1)]
        .filter(Boolean)
        .join(" and ");
    return (
        `In a new installation ${listed} ${kept.length === 1 ? "is" : "are"} off from this release on. Eidnara ran here before, ` +
        `so nothing changes for you. To turn one off, set it to false in ${usersFile()}: ${kept.join(", ")}. ` +
        "`eidnara doctor` has the line for each."
    );
}
