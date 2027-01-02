import { existsSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { projectConfigDisabled } from "@eidnara/opencode/shared/conflict-detector";
import { parseConfigJsonc, readJsoncBytes } from "@eidnara/opencode/shared/jsonc-parser";
import { openCodeConfigDirs } from "@eidnara/opencode/shared/opencode-config-dir";
import { isRecord } from "@eidnara/opencode/shared/record-type-guard";
import {
    matchesPluginEntry,
    openCodePlugin,
    PLUGIN_NAME,
    type PluginKind,
    type PluginState,
    pluginSpec,
} from "../adapters/opencode";
import { absoluteHomeDir } from "./paths";

/** An entry that names Eidnara's plugin. One by the package name has no `root`, and OpenCode would fetch it. */
export interface OurEntry {
    readonly spec: string;
    readonly root?: string;
    readonly state: PluginState;
}

/** The `plugin` list of a configuration that OpenCode reads. */
export interface PluginList {
    /** The file by its absolute path, or the variable that holds the text. */
    readonly source: string;
    readonly kind: PluginKind;
    /** Why OpenCode loads no entry: the text does not parse, the value is no list, or an entry has another form. */
    readonly fault?: "text" | "value" | "entry";
    /** Set for a file of a project, which says nothing of the others: of the working directory or of one above it. */
    readonly project?: "here" | "above";
    readonly entries: readonly OurEntry[];
}

/** OpenCode takes a text, or an array of a text and an object of options. */
export function isPluginEntry(it: unknown): boolean {
    if (!Array.isArray(it)) return typeof it === "string";
    return it.length === 2 && typeof it[0] === "string" && isRecord(it[1]);
}

/** OpenCode goes on without a file that is not there or that it may not read. */
const NO_FILE = new Set(["ENOENT", "ENOTDIR", "EACCES", "EPERM"]);

function userDirectories(): ReturnType<typeof openCodeConfigDirs> {
    try {
        return openCodeConfigDirs();
    } catch {
        // Without a home the project's files and the variables are left.
        return {};
    }
}

function pluginListOf(
    list: Pick<PluginList, "source" | "kind" | "project">,
    baseDir: string,
    read: () => string,
): PluginList[] {
    let plugin: unknown;
    try {
        const text = read();
        if (text === "") return [];
        const config = parseConfigJsonc<unknown>(text);
        plugin = isRecord(config) ? config.plugin : null;
    } catch (error) {
        if (NO_FILE.has((error as NodeJS.ErrnoException).code ?? "")) return [];
        return [{ ...list, fault: "text", entries: [] }];
    }
    if (plugin === undefined) return [];
    if (!Array.isArray(plugin)) return [{ ...list, fault: "value", entries: [] }];
    const fault = plugin.every(isPluginEntry) ? undefined : "entry";
    const entries = plugin.flatMap((entry: unknown): OurEntry[] => {
        const spec = pluginSpec(entry) ?? "";
        if (matchesPluginEntry(entry, PLUGIN_NAME)) return [{ spec, state: "unknown" }];
        const found = openCodePlugin(entry, baseDir, list.kind);
        return found ? [{ spec, ...found }] : [];
    });
    return [{ ...list, fault, entries }];
}

/**
 * The lists of every configuration that OpenCode 1.19.6 reads when it starts in `cwd`, for the server and for the
 * sidebar. Of a project it reads the server's from `cwd` up to the checkout's root, and the sidebar's up to the top.
 * Managed, organization and remote configurations and the modules of a `plugin` directory are not looked at.
 */
export function openCodePluginLists(cwd: string): PluginList[] {
    const above = [resolve(cwd)];
    while (dirname(above[0]) !== above[0]) above.unshift(dirname(above[0]));
    const checkout = above.map((at) => existsSync(join(at, ".git"))).lastIndexOf(true);
    const { own, again, named } = userDirectories();
    const home = join(absoluteHomeDir() ?? "/", ".opencode");
    const person = own ?? again ?? named ?? "";
    const everywhere = [own, again, named, home];
    const lists: PluginList[] = [];
    for (const [kind, name, project, variable] of [
        ["server", "opencode", above.slice(Math.max(checkout, 0)), process.env.OPENCODE_CONFIG],
        ["tui", "tui", above, process.env.OPENCODE_TUI_CONFIG],
    ] as const) {
        const inProject: string[] = project.flatMap((at) => [at, join(at, ".opencode")]);
        const files = [
            kind === "server" && person && join(person, "config.json"),
            ...[own, again, ...(projectConfigDisabled() ? [] : inProject), home, named].flatMap(
                (at) => at && [join(at, `${name}.json`), join(at, `${name}.jsonc`)],
            ),
        ].flatMap((file) => (file ? [resolve(file)] : []));
        const given = variable ? [resolve(variable)] : [];
        for (const source of new Set([...files, ...given])) {
            const at = inProject.indexOf(given.includes(source) ? "" : dirname(source));
            const isOfAll = at < 0 || everywhere.includes(inProject[at]);
            const place = at < inProject.length - 2 ? "above" : "here";
            const project = isOfAll ? undefined : place;
            const read = () => readJsoncBytes(source);
            lists.push(...pluginListOf({ source, kind, project }, dirname(source), read));
        }
    }
    const inline = process.env.OPENCODE_CONFIG_CONTENT ?? "";
    const variable = { source: "OPENCODE_CONFIG_CONTENT", kind: "server" } as const;
    lists.push(...pluginListOf(variable, resolve(cwd), () => inline));
    // Of the person's own directory OpenCode takes the last list alone. A variable that names it makes OpenCode read the
    // two files of today once more, and unite those, and one that names a file makes it read that one again.
    const has = (name: string) => lists.some(({ source }) => source === join(person, name));
    const replaced = [
        (has("opencode.json") || has("opencode.jsonc")) && join(person, "config.json"),
        own !== undefined && has("opencode.jsonc") && join(person, "opencode.json"),
    ];
    const reread = resolve(process.env.OPENCODE_CONFIG || "/");
    const isReplaced = ({ kind, source }: PluginList) =>
        kind === "server" && source !== reread && replaced.includes(source);
    return lists.map((list) => (isReplaced(list) ? { ...list, entries: [] } : list));
}

/** The entries of the lists of a kind that OpenCode does not refuse. */
export function takenEntries(lists: readonly PluginList[], kind: PluginKind) {
    return lists.flatMap((list) =>
        list.kind === kind && list.fault === undefined ? list.entries : [],
    );
}

/**
 * The file of the project in `cwd` that holds the last entry by which OpenCode loads Eidnara, where none that loads it
 * stands in a file for every project. OpenCode's compaction is turned off there, since in the user's file the word would
 * hold in the other projects too, where nobody folds then. An entry above `cwd` has no say: setup adds the user's own
 * beside it, and doctor turns nothing off by it.
 */
export function projectFileOfPlugin(cwd: string): string | undefined {
    const holding = openCodePluginLists(cwd).filter(
        (list) =>
            list.project !== "above" &&
            takenEntries([list], "server").some(({ state }) => state === "loads"),
    );
    return holding.every(({ project }) => project === "here") ? holding.at(-1)?.source : undefined;
}
