import { spyOn } from "bun:test";
import { mkdirSync, realpathSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { getOpenCodeConfigPaths } from "@eidnara/opencode/shared/opencode-config-dir";
import * as opencodeAdapter from "../../adapters/opencode";

const MODULES = { server: "dist/index.js", tui: "dist/tui.js" } as const;

/** Lays a plugin's package as a release ships it, with the modules of the named kinds. */
export function layPlugin(
    directory: string,
    kinds: readonly (keyof typeof MODULES)[] = ["server", "tui"],
    name = "@eidnara/opencode",
): string {
    mkdirSync(join(directory, "dist"), { recursive: true });
    const exports = { ".": `./${MODULES.server}`, "./tui": { import: `./${MODULES.tui}` } };
    const manifest = { name, main: MODULES.server, exports };
    writeFileSync(join(directory, "package.json"), JSON.stringify(manifest));
    for (const kind of kinds) writeFileSync(join(directory, MODULES[kind]), "");
    return directory;
}

export interface OpenCodeLayer {
    readonly name: string;
    readonly kind: "server" | "tui";
    readonly source: string;
    readonly project?: "here" | "above";
    put(text: string): void;
    take(): void;
}

/**
 * The places where OpenCode 1.19.6 looks for a `plugin` list when it starts in `cwd`, a directory below a checkout's
 * root. `HOME` and `XDG_CONFIG_HOME` are set ahead, and the test gives the variables back.
 */
export function openCodeLayers(home: string): { cwd: string; layers: OpenCodeLayer[] } {
    const repo = join(home, "work", "repo");
    const cwd = join(repo, "sub");
    mkdirSync(join(repo, ".git"), { recursive: true });
    mkdirSync(cwd);
    const own = getOpenCodeConfigPaths({ binary: "opencode" }).configDir;
    const named = join(home, "named");
    const at = (kind: "server" | "tui", name: string, source: string, variable?: string) => ({
        name: `${kind}: ${name}`,
        kind,
        source,
        project: source.startsWith(cwd)
            ? ("here" as const)
            : source.startsWith(join(home, "work"))
              ? ("above" as const)
              : undefined,
        put(text: string) {
            if (variable === "OPENCODE_CONFIG_DIR") process.env[variable] = dirname(source);
            else if (variable !== undefined) process.env[variable] = source;
            mkdirSync(dirname(source), { recursive: true });
            writeFileSync(source, text);
        },
        take() {
            if (variable !== undefined) delete process.env[variable];
            rmSync(source);
        },
    });
    const layers: OpenCodeLayer[] = [
        at("server", "the person's config.json", join(own, "config.json")),
        at("server", "OPENCODE_CONFIG", join(home, "custom.json"), "OPENCODE_CONFIG"),
        at("tui", "OPENCODE_TUI_CONFIG", join(home, "side.json"), "OPENCODE_TUI_CONFIG"),
        at("tui", "above the checkout", join(home, "work", "tui.json")),
        {
            name: "server: OPENCODE_CONFIG_CONTENT",
            kind: "server",
            source: "OPENCODE_CONFIG_CONTENT",
            project: undefined,
            put: (text) => void (process.env.OPENCODE_CONFIG_CONTENT = text),
            take: () => void delete process.env.OPENCODE_CONFIG_CONTENT,
        },
    ];
    for (const [kind, file] of [
        ["server", "opencode"],
        ["tui", "tui"],
    ] as const)
        layers.push(
            at(kind, "the person's .json", join(own, `${file}.json`)),
            at(kind, "the checkout's root", join(repo, `${file}.jsonc`)),
            at(kind, ".opencode of the root", join(repo, ".opencode", `${file}.json`)),
            at(kind, "the working directory", join(cwd, `${file}.json`)),
            at(kind, ".opencode there", join(cwd, ".opencode", `${file}.jsonc`)),
            at(kind, ".opencode of the home", join(home, ".opencode", `${file}.json`)),
            at(kind, "OPENCODE_CONFIG_DIR", join(named, `${file}.json`), "OPENCODE_CONFIG_DIR"),
        );
    return { cwd, layers };
}

/** The tests run ahead of a build, so the checkout's own plugin counts as built in them. */
export function countCheckoutAsBuilt(): { mockRestore(): void } {
    const { openCodePlugin } = opencodeAdapter;
    const checkout = realpathSync(join(import.meta.dir, "..", "..", "..", "..", "opencode-plugin"));
    return spyOn(opencodeAdapter, "openCodePlugin").mockImplementation((...args) => {
        const found = openCodePlugin(...args);
        return found && realpathSync(found.root) === checkout
            ? { ...found, state: "loads" }
            : found;
    });
}
