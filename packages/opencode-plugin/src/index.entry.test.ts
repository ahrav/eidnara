import { afterAll, beforeAll, describe, expect, mock, test } from "bun:test";
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { getEidnaraStorageDir } from "./shared/data-path";
import { rpcPortDir } from "./shared/rpc-utils";
import {
    databaseBinders,
    graphFromMetafileInputs,
    type MetafileInput,
    OPERATION_LITERAL,
    withoutWireDocument,
} from "./testing/module-graph";
import { HOST_CONFIG_ENV, isolateEnv } from "./testing/plugin-server";

const SRC = resolve(import.meta.dir);
const PACKAGE_ROOT = resolve(SRC, "..");
const ENTRY = join(SRC, "index.ts");

/** Package boundaries the bundle stops at; the metafile lists nothing behind them. `jsonc-parser` stays external because Bun's node target selects its UMD `main`, whose AMD branch runs inside an ESM bundle and requires `./impl/*` paths that do not exist there. */
const BUILD_EXTERNALS = [
    "@eidnara/shm-native",
    "@opencode-ai/plugin",
    "bun:sqlite",
    "node:sqlite",
    "jsonc-parser",
];

/** A bundled input under `src/features` or `src/hooks` matching `NOT_PORTED` is residue from a subsystem this package does not contain; the same pattern lives in `testing/module-graph.test.ts`. */
const NOT_PORTED = /\/(memory|memory_classifier|storage[^/]*|search[^/]*|embedding[^/]*)(\/|\.ts$)/;

const EXPECTED_HOOKS = [
    "tool",
    "dispose",
    "event",
    "experimental.chat.messages.transform",
    "experimental.chat.system.transform",
    "experimental.session.compacting",
    "command.execute.before",
    "chat.message",
    "tool.execute.after",
    "experimental.text.complete",
    "config",
].sort();

const EXPECTED_TOOLS = [
    "eidnara_reduce",
    "eidnara_search",
    "eidnara_note",
    "eidnara_memory",
].sort();

interface BuiltEntry {
    outfile: string;
    inputs: string[];
    imports: Record<string, string[]>;
}

/** The only shipped module that writes a database; it writes the harness's own `opencode.db`. */
const HARNESS_DATABASE_WRITER = "features/context/compaction-marker.ts";
const HARNESS_DATABASE_READERS = ["hooks/context/read-session-db.ts"];

/**
 * The bundler runs in a child process: under `bun test`, an in-process
 * `Bun.build` invoked from a test file inside `src/` fails to resolve sibling
 * directories of that file, while the CLI resolves the same graph.
 */
function buildEntry(outdir: string): BuiltEntry {
    const metafilePath = join(outdir, "meta.json");
    const cmd = [
        "bun",
        "build",
        ENTRY,
        "--outdir",
        outdir,
        "--target",
        "node",
        "--format",
        "esm",
        `--metafile=${metafilePath}`,
        ...BUILD_EXTERNALS.flatMap((external) => ["--external", external]),
    ];
    const result = Bun.spawnSync({ cmd, cwd: SRC, stdout: "pipe", stderr: "pipe" });
    if (result.exitCode !== 0) {
        throw new Error(`bundle failed: ${result.stderr.toString()}`);
    }
    const metafile = JSON.parse(readFileSync(metafilePath, "utf8")) as {
        inputs?: Record<string, MetafileInput>;
    };
    if (!metafile.inputs) throw new Error("bundle produced no metafile inputs");
    const { inputs, imports } = graphFromMetafileInputs(metafile.inputs);
    return { outfile: join(outdir, "index.js"), inputs, imports };
}

function fakeClient() {
    return {
        config: {
            // OpenCode answers no request while its plugins start.
            get: mock(() => new Promise<never>(() => {})),
            providers: async () => ({
                data: {
                    providers: [
                        {
                            id: "smoke",
                            models: { model: { limit: { context: 200_000, output: 16_000 } } },
                        },
                    ],
                },
            }),
        },
        session: {
            list: async () => [],
            messages: async () => ({ data: [] }),
        },
    };
}

function turnOpenCodesCompactionOff(directory: string): void {
    const text = JSON.stringify({ compaction: { auto: false, prune: false } });
    writeFileSync(join(directory, "opencode.json"), text);
}

describe("plugin entry bundle", () => {
    let outdir: string;
    let projectDirectory: string;
    let configHome: string;
    let dataHome: string;
    let built: BuiltEntry;
    let restoreEnv: () => void;

    beforeAll(() => {
        // The bundle lives under the package root so its externals resolve through `node_modules`.
        outdir = mkdtempSync(join(PACKAGE_ROOT, ".entry-smoke-dist-"));
        projectDirectory = mkdtempSync(join(tmpdir(), "eidnara-entry-project-"));
        turnOpenCodesCompactionOff(projectDirectory);
        configHome = mkdtempSync(join(tmpdir(), "eidnara-entry-config-"));
        mkdirSync(join(configHome, "eidnara"));
        writeFileSync(
            join(configHome, "eidnara", "eidnara.jsonc"),
            JSON.stringify({ history_summarizer: { model: "anthropic/claude-haiku-4-5" } }),
        );
        dataHome = mkdtempSync(join(tmpdir(), "eidnara-entry-data-"));
        restoreEnv = isolateEnv(HOST_CONFIG_ENV);
        process.env.XDG_CONFIG_HOME = configHome;
        process.env.XDG_DATA_HOME = dataHome;
        built = buildEntry(outdir);
    }, 60_000);

    afterAll(() => {
        restoreEnv();
        for (const dir of [outdir, projectDirectory, configHome, dataHome]) {
            rmSync(dir, { recursive: true, force: true });
        }
    });

    test("no bundled input under features/ or hooks/ belongs to an absent subsystem", () => {
        const residue = built.inputs.filter(
            (input) => /(^|\/)(features|hooks)\//.test(input) && NOT_PORTED.test(input),
        );
        expect(built.inputs.length).toBeGreaterThan(0);
        expect(residue).toEqual([]);
    });

    test("the bundle carries no claim.* or memory_classifier.* operation literal", () => {
        const text = readFileSync(built.outfile, "utf8");
        expect(text.length).toBeGreaterThan(0);
        expect(withoutWireDocument(text)).not.toMatch(OPERATION_LITERAL);
        const document = /^var host_wire_protocol_default = .*$/m;
        const called = text.replace(
            document,
            (line) => `${line}\ncall("memory_classifier.run_task");`,
        );
        expect(withoutWireDocument(called)).toMatch(OPERATION_LITERAL);
        expect(() => withoutWireDocument("")).toThrow();
    });

    test("the compaction marker is the only shipped module that writes a database", () => {
        expect(databaseBinders(built)).toEqual(
            [HARNESS_DATABASE_WRITER, ...HARNESS_DATABASE_READERS].sort(),
        );
    });

    test("the bundle loads and server() registers the expected hooks and tools", async () => {
        const module = (await import(built.outfile)) as {
            default: {
                id: string;
                server: (ctx: unknown) => Promise<Record<string, unknown>>;
            };
        };
        expect(module.default.id).toBe("eidnara-opencode");

        const client = fakeClient();
        const hooks = await module.default.server({ directory: projectDirectory, client });
        try {
            expect(client.config.get).not.toHaveBeenCalled();
            expect(Object.keys(hooks).sort()).toEqual(EXPECTED_HOOKS);
            expect("tool.definition" in hooks).toBe(false);
            expect(Object.keys(hooks.tool as Record<string, unknown>).sort()).toEqual(
                EXPECTED_TOOLS,
            );
            // A bound project gets an RPC server, which publishes its port under the project's hash.
            expect(existsSync(rpcPortDir(getEidnaraStorageDir(), projectDirectory))).toBe(true);
        } finally {
            const event = hooks.event as (input: { event: unknown }) => Promise<void>;
            await event({
                event: {
                    type: "server.instance.disposed",
                    properties: { directory: projectDirectory },
                },
            });
        }
    }, 30_000);

    test("a configuration with no fold authority boots with a warning and keeps the RPC server", async () => {
        const module = (await import(built.outfile)) as {
            default: { server: (ctx: unknown) => Promise<Record<string, unknown>> };
        };
        const userTier = join(configHome, "eidnara", "eidnara.jsonc");
        const folding = readFileSync(userTier, "utf8");
        const nativeProject = mkdtempSync(join(tmpdir(), "eidnara-entry-native-"));
        writeFileSync(userTier, "{}");
        // Eidnara has no summarizer model here, so neither side folds.
        turnOpenCodesCompactionOff(nativeProject);
        try {
            const hooks = await module.default.server({
                directory: nativeProject,
                client: fakeClient(),
            });
            try {
                expect(Object.keys(hooks.tool as Record<string, unknown>).sort()).toEqual(
                    EXPECTED_TOOLS.filter((id) => id !== "eidnara_reduce"),
                );
                expect(existsSync(rpcPortDir(getEidnaraStorageDir(), nativeProject))).toBe(true);
            } finally {
                const event = hooks.event as (input: { event: unknown }) => Promise<void>;
                await event({
                    event: {
                        type: "server.instance.disposed",
                        properties: { directory: nativeProject },
                    },
                });
            }
        } finally {
            writeFileSync(userTier, folding);
            rmSync(nativeProject, { recursive: true, force: true });
        }
    }, 30_000);
});
