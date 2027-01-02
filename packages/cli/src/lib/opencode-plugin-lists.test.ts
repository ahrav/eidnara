import { afterEach, beforeEach, describe, expect, it } from "bun:test";
import {
    chmodSync,
    mkdirSync,
    mkdtempSync,
    realpathSync,
    rmSync,
    symlinkSync,
    writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { basename, dirname, join } from "node:path";
import { layPlugin, openCodeLayers } from "./__tests__/opencode-layers";
import { openCodePluginLists } from "./opencode-plugin-lists";

const KEYS = [
    "HOME",
    "XDG_CONFIG_HOME",
    "OPENCODE_CONFIG",
    "OPENCODE_CONFIG_CONTENT",
    "OPENCODE_CONFIG_DIR",
    "OPENCODE_DISABLE_PROJECT_CONFIG",
    "OPENCODE_TUI_CONFIG",
];

describe("openCodePluginLists", () => {
    const saved = new Map<string, string | undefined>();
    let home: string;
    beforeEach(() => {
        for (const key of KEYS) {
            saved.set(key, process.env[key]);
            delete process.env[key];
        }
        home = realpathSync(mkdtempSync(join(tmpdir(), "eidnara-plugin-lists-")));
        process.env.HOME = home;
        process.env.XDG_CONFIG_HOME = join(home, ".config");
    });
    afterEach(() => {
        for (const [key, value] of saved)
            if (value === undefined) delete process.env[key];
            else process.env[key] = value;
        rmSync(home, { recursive: true, force: true });
    });

    it("reads_each_place_that_OpenCode_reads_and_says_why_it_loads_nothing_of_one", () => {
        const plugin = layPlugin(join(home, "plugin"));
        const { cwd, layers } = openCodeLayers(home);
        expect(openCodePluginLists(cwd)).toEqual([]);
        for (const { name, kind, source, project, put, take } of layers) {
            const entry = { spec: plugin, root: plugin, state: "loads" };
            for (const [text, list] of [
                [JSON.stringify({ plugin: [plugin] }), { entries: [entry] }],
                [JSON.stringify({ plugin: [[plugin, {}]] }), { entries: [entry] }],
                [JSON.stringify({ plugin: [plugin, 7] }), { fault: "entry", entries: [entry] }],
                [JSON.stringify({ plugin: [[plugin]] }), { fault: "entry", entries: [entry] }],
                [JSON.stringify({ plugin: [[plugin, 7]] }), { fault: "entry", entries: [entry] }],
                [
                    JSON.stringify({ plugin: [[plugin, {}, 1]] }),
                    { fault: "entry", entries: [entry] },
                ],
                [
                    '{ "plugin": ["@eidnara/opencode", null] }',
                    { fault: "entry", entries: [{ spec: "@eidnara/opencode", state: "unknown" }] },
                ],
                ['{ "plugin": 7 }', { fault: "value", entries: [] }],
                ['{ "plugin": null }', { fault: "value", entries: [] }],
                [JSON.stringify([plugin]), { fault: "value", entries: [] }],
                ['{ "plugin": [', { fault: "text", entries: [] }],
                ['{ "theme": "mine", } // a comment', undefined],
            ] as const) {
                put(text);
                const found = openCodePluginLists(cwd);
                take();
                expect({ name, text, found }).toEqual({
                    name,
                    text,
                    found: list ? [{ source, kind, project, ...list }] : [],
                });
            }
            put("");
            expect(openCodePluginLists(cwd)).toEqual([]);
            take();
        }
    });

    it("passes_over_what_OpenCode_does_not_read", () => {
        const plugin = layPlugin(join(home, "plugin"));
        const { cwd, layers } = openCodeLayers(home);
        const text = JSON.stringify({ plugin: [plugin] });
        const sources = () => openCodePluginLists(cwd).map(({ source }) => source);
        writeFileSync(join(home, "work", "opencode.json"), text);
        writeFileSync(join(home, "work", "config.json"), text);
        writeFileSync(join(cwd, "config.json"), text);
        expect(sources()).toEqual([]);

        const inProject = layers.filter(({ source }) => source.startsWith(join(home, "work")));
        for (const { put } of inProject) put(text);
        expect(sources().sort()).toEqual(inProject.map(({ source }) => source).sort());
        process.env.OPENCODE_DISABLE_PROJECT_CONFIG = "true";
        expect(sources()).toEqual([]);
        delete process.env.OPENCODE_DISABLE_PROJECT_CONFIG;
        for (const { take } of inProject) take();

        const inner = join(cwd, "inner");
        mkdirSync(join(inner, ".git"), { recursive: true });
        writeFileSync(join(cwd, "opencode.json"), text);
        expect(openCodePluginLists(inner)).toEqual([]);
        rmSync(join(inner, ".git"), { recursive: true });
        rmSync(join(home, "work", "repo", ".git"), { recursive: true });
        const sourcesOf = openCodePluginLists(inner).map(({ source }) => source);
        expect(sourcesOf).toEqual([
            join(home, "work", "opencode.json"),
            join(cwd, "opencode.json"),
        ]);
        rmSync(join(cwd, "opencode.json"));
        rmSync(join(home, "work", "opencode.json"));

        const file = join(cwd, "opencode.json");
        mkdirSync(file);
        expect(openCodePluginLists(cwd)).toEqual([
            { source: file, kind: "server", project: "here", fault: "text", entries: [] },
        ]);
        if (process.getuid?.() === 0) return;
        rmSync(file, { recursive: true });
        writeFileSync(file, text);
        chmodSync(file, 0);
        expect(sources()).toEqual([]);
    });

    it("says_above_of_no_directory_that_holds_for_every_project", () => {
        const plugin = layPlugin(join(home, "plugin"));
        const { cwd } = openCodeLayers(home);
        const text = JSON.stringify({ plugin: [plugin] });
        const own = join(home, ".config", "opencode");
        const ofRoot = join(home, "work", "repo", ".opencode");
        for (const directory of [own, ofRoot, join(home, ".opencode")]) {
            mkdirSync(join(directory, "below"), { recursive: true });
            writeFileSync(join(directory, "opencode.json"), text);
        }
        const above = (from: string) =>
            openCodePluginLists(from).flatMap((it) => (it.project ? [dirname(it.source)] : []));
        expect(above(join(own, "below"))).toEqual([]);
        expect(above(cwd)).toEqual([ofRoot]);
        process.env.OPENCODE_CONFIG_DIR = ofRoot;
        expect(above(cwd)).toEqual([]);
    });

    it("takes_the_last_list_alone_of_the_persons_own_directory", () => {
        const plugin = layPlugin(join(home, "plugin"));
        const { cwd } = openCodeLayers(home);
        const own = join(home, ".config", "opencode");
        mkdirSync(own, { recursive: true });
        const ours = JSON.stringify({ plugin: [plugin] });
        const loaded = (texts: Record<string, string>) => {
            for (const [file, text] of Object.entries(texts)) writeFileSync(join(own, file), text);
            const lists = openCodePluginLists(cwd).filter(({ entries }) => entries.length > 0);
            for (const file of Object.keys(texts)) rmSync(join(own, file));
            return lists.map(({ source }) => basename(source)).join();
        };
        for (const [texts, isolated, named] of [
            [{ "config.json": ours, "opencode.jsonc": '{ "plugin": [] }' }, "", ""],
            [{ "config.json": ours, "opencode.json": '{ "plugin": ["theirs"] }' }, "", ""],
            [{ "config.json": ours, "opencode.json": "{}" }, "config.json", "config.json"],
            [{ "opencode.json": ours, "opencode.jsonc": '{ "plugin": [] }' }, "", "opencode.json"],
            [{ "opencode.json": ours, "opencode.jsonc": "{}" }, "opencode.json", "opencode.json"],
            [{ "tui.json": ours, "tui.jsonc": '{ "plugin": [] }' }, "tui.json", "tui.json"],
        ] as const) {
            expect({ texts, loaded: loaded(texts) }).toEqual({ texts, loaded: isolated });
            process.env.OPENCODE_CONFIG_DIR = own;
            expect({ texts, loaded: loaded(texts) }).toEqual({ texts, loaded: named });
            delete process.env.OPENCODE_CONFIG_DIR;
        }
        writeFileSync(join(own, "opencode.jsonc"), '{ "plugin": [] }');
        process.env.OPENCODE_CONFIG = join(own, "opencode.json");
        expect(loaded({ "opencode.json": ours })).toBe("opencode.json");
        delete process.env.OPENCODE_CONFIG;
        process.env.OPENCODE_TUI_CONFIG = join(own, "config.json");
        expect(loaded({ "config.json": ours })).toBe("config.json");
    });

    it("reads_a_token_as_OpenCode_replaces_it_and_keeps_the_entry_as_written", () => {
        const plugin = layPlugin(join(home, "plugin"));
        const { cwd } = openCodeLayers(home);
        writeFileSync(join(cwd, "where"), `${plugin}\n`);
        writeFileSync(join(cwd, "again"), "{env:EIDNARA_TEST_PLUGIN}");
        writeFileSync(join(home, "where"), plugin);
        mkdirSync(join(cwd, "a-directory"));
        process.env.EIDNARA_TEST_PLUGIN = plugin;
        process.env.EIDNARA_TEST_NAME = "@eidnara/opencode";
        const read = (kind: "server" | "tui", text: string) => {
            const file = join(cwd, kind === "tui" ? "tui.jsonc" : "opencode.jsonc");
            writeFileSync(file, text);
            const lists = openCodePluginLists(cwd);
            rmSync(file);
            return lists.map(({ fault, entries }) => ({ fault, entries }));
        };
        const taken = (...entries: object[]) => [{ fault: undefined, entries }];
        try {
            for (const kind of ["server", "tui"] as const) {
                for (const spec of [
                    "{env:EIDNARA_TEST_PLUGIN}",
                    "file://{env:EIDNARA_TEST_PLUGIN}",
                    "{file:./where}",
                    "{file:where}",
                    "{file:~/where}",
                    "{env:EIDNARA_TEST_UNSET}{file:./where}",
                    "{env:EIDNARA_TEST_UNSET}{env:EIDNARA_TEST_PLUGIN}",
                ])
                    expect(read(kind, JSON.stringify({ plugin: [spec] }))).toEqual(
                        taken({ spec, root: plugin, state: "loads" }),
                    );
                for (const spec of ["{env: EIDNARA_TEST_PLUGIN}", "{file:./again}"])
                    expect(read(kind, JSON.stringify({ plugin: [spec] }))).toEqual(taken());
                expect(read(kind, '{ "plugin": ["{env:EIDNARA_TEST_NAME}"] }')).toEqual(
                    taken({ spec: "{env:EIDNARA_TEST_NAME}", state: "unknown" }),
                );
                const ours = JSON.stringify(plugin);
                const entry = { spec: plugin, root: plugin, state: "loads" };
                expect(read(kind, `{\n  // {file:./gone}\n"plugin": [${ours}] }`)).toEqual(
                    taken(entry),
                );
                const gone = kind === "tui" ? taken(entry) : [{ fault: "text", entries: [] }];
                for (const text of [
                    `{ "plugin": [${ours}] } // {file:./gone}`,
                    `// {file:./gone}\n{ "plugin": [${ours}], "theme": "{file:./gone}" }`,
                ])
                    expect(read(kind, text)).toEqual(gone);
                for (const token of ["{file:./gone}", "{file:./a-directory}"])
                    expect(read(kind, `{ "plugin": [${ours}], "theme": "${token}" }`)).toEqual(
                        gone,
                    );
            }
            expect(
                read(
                    "server",
                    String.raw`{ "plugin": ["\u007bfile:./gone}", ${JSON.stringify(plugin)}] }`,
                ),
            ).toEqual(taken({ spec: plugin, root: plugin, state: "loads" }));
            process.env.OPENCODE_CONFIG_CONTENT = '{ "plugin": ["{file:./where}"] }';
            expect(openCodePluginLists(cwd)[0]?.entries[0]?.state).toBe("loads");
            expect(openCodePluginLists(home)).toMatchObject([{ entries: [{ state: "loads" }] }]);

            process.env.OPENCODE_CONFIG_CONTENT = `{ "plugin": [], "theme": "{file:./gone}" }`;
            expect(openCodePluginLists(cwd)).toMatchObject([{ fault: "text" }]);
            delete process.env.OPENCODE_CONFIG_CONTENT;
            const nested = { tui: { plugin: [plugin] } };
            const entry = { spec: plugin, root: plugin, state: "loads" };
            expect(read("tui", JSON.stringify(nested))).toEqual(taken(entry));
            expect(read("tui", JSON.stringify({ ...nested, plugin: [] }))).toEqual(taken());
            expect(read("tui", JSON.stringify({ ...nested, plugin: null }))).toEqual([
                { fault: "value", entries: [] },
            ]);
            expect(read("tui", '{ "tui": { "plugin": 7 } }')).toEqual([
                { fault: "value", entries: [] },
            ]);
            expect(read("server", JSON.stringify(nested))).toEqual([]);
        } finally {
            delete process.env.EIDNARA_TEST_PLUGIN;
            delete process.env.EIDNARA_TEST_NAME;
        }
    });

    it("says_loads_only_where_the_module_of_the_kind_is_shown_to_be_there", () => {
        const { cwd } = openCodeLayers(home);
        const built = layPlugin(join(home, "built"));
        const bare = layPlugin(join(home, "bare"), []);
        const lay = (name: string, manifest: object, file?: string) => {
            const at = join(home, name);
            mkdirSync(at);
            const text = JSON.stringify({ name: "@eidnara/opencode", ...manifest });
            writeFileSync(join(at, "package.json"), text);
            if (file) writeFileSync(join(at, file), "");
            return at;
        };
        mkdirSync(join(bare, "dist", "index.js"));
        writeFileSync(join(bare, "dist", "other.js"), "");
        symlinkSync(join(built, "dist"), join(lay("linked", { main: "dist/index.js" }), "dist"));
        const broken = layPlugin(join(home, "broken"), undefined, "");
        writeFileSync(join(broken, "package.json"), "{,");
        symlinkSync(
            join(broken, "dist"),
            join(lay("into-broken", { main: "dist/index.js" }), "dist"),
        );
        symlinkSync(join(built, "dist", "index.js"), join(home, "link.js"));
        mkdirSync(join(built, "tools"));
        writeFileSync(join(built, "tools", "index.ts"), "");
        const lib = lay("in-lib", { main: "lib/index.js" });
        mkdirSync(join(lib, "lib"));
        writeFileSync(join(lib, "lib", "index.js"), "");
        const closed = layPlugin(join(home, "closed"));
        for (const module of ["index.js", "tui.js"]) chmodSync(join(closed, "dist", module), 0);
        const isRoot = process.getuid?.() === 0;
        for (const [spec, server, tui] of [
            [built, "loads", "loads"],
            ["~/built", "loads", "loads"],
            [join(built, "tools"), "unknown", "unknown"],
            [join(lib, "lib"), "loads", "unknown"],
            [layPlugin(join(home, "a-server"), ["server"]), "loads", "unbuilt"],
            [layPlugin(join(home, "a-sidebar"), ["tui"]), "unbuilt", "loads"],
            [lay("checkout.js", { main: "dist/index.js" }), "unbuilt", "unbuilt"],
            [lay("exports", { exports: { "./server": "./s.js" } }, "s.js"), "loads", "unbuilt"],
            [lay("index", {}, "index.ts"), "loads", "loads"],
            [lay("no-module", {}), "unbuilt", "unbuilt"],
            [lay("no-extension", { main: "index" }, "index.js"), "unknown", "loads"],
            [lay("outside", { main: "../built/dist/index.js" }), "unknown", "unbuilt"],
            [join(home, "linked"), "unknown", "unbuilt"],
            [join(home, "into-broken", "dist", "index.js"), undefined, undefined],
            [bare, "unknown", "unbuilt"],
            [closed, isRoot ? "loads" : "unknown", isRoot ? "loads" : "unknown"],
            [join(built, "dist", "index.js"), "loads", "unknown"],
            [join(built, "dist", "tui.js"), "unknown", "loads"],
            [join(home, "link.js"), "loads", "unknown"],
            [join(bare, "dist", "other.js"), "unknown", "unknown"],
            ["@eidnara/opencode@0.1.0", "unknown", "unknown"],
            [join(home, "gone"), undefined, undefined],
            ["another-plugin", undefined, undefined],
        ] as const) {
            const text = JSON.stringify({ plugin: [spec] });
            writeFileSync(join(cwd, "opencode.json"), text);
            writeFileSync(join(cwd, "tui.json"), text);
            const states = openCodePluginLists(cwd).map(({ entries }) => entries[0]?.state);
            expect({ spec, states }).toEqual({ spec, states: [server, tui] });
        }
    });
});
