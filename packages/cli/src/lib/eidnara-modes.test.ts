import { afterEach, describe, expect, it } from "bun:test";
import { mkdirSync, mkdtempSync, readFileSync, rmSync, symlinkSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { MAX_CONFIG_TIER_BYTES } from "@eidnara/opencode/config/config-paths";
import { readConfigurationTier } from "./configuration-tier";
import { projectModeOverrides, projectModeWarning, readEidnaraModes } from "./eidnara-modes";

const roots: string[] = [];
afterEach(() => {
    for (const root of roots.splice(0)) rmSync(root, { recursive: true, force: true });
});

function write(name: string, body: string): string {
    const root = mkdtempSync(join(tmpdir(), "eidnara-modes-"));
    roots.push(root);
    const path = join(root, name);
    writeFileSync(path, body);
    return path;
}

describe("readEidnaraModes", () => {
    const admitted = { status: "admitted" } as const;
    const model = `"history_summarizer":{"model":"anthropic/claude-haiku-4-5"}`;

    it("derives every mode from the shared config through the plugin loader", () => {
        expect(readEidnaraModes(join(tmpdir(), "missing-eidnara.jsonc"))).toEqual({
            enabled: true,
            compactionEnabled: false,
            memoryEnabled: true,
            admission: admitted,
        });
        expect(readEidnaraModes(write("m.jsonc", `{${model}}`))).toEqual({
            enabled: true,
            compactionEnabled: true,
            memoryEnabled: true,
            admission: admitted,
        });
        expect(
            readEidnaraModes(write("a.jsonc", `{"compaction":{"enabled":false},${model}}`)),
        ).toEqual({
            enabled: true,
            compactionEnabled: false,
            memoryEnabled: true,
            admission: admitted,
        });
        expect(readEidnaraModes(write("b.jsonc", `{"enabled":false,${model}}`))).toEqual({
            enabled: false,
            compactionEnabled: false,
            memoryEnabled: false,
            admission: admitted,
        });
    });

    it("forwards the summarizer chain after substitution and reference exclusion", () => {
        const previous = process.env.EIDNARA_MODES_MODEL;
        process.env.EIDNARA_MODES_MODEL = "anthropic/claude-haiku-4-5";
        try {
            const referenced = readEidnaraModes(
                write("r.jsonc", `{"history_summarizer":{"model":"{env:EIDNARA_MODES_MODEL}"}}`),
            );
            expect(referenced.compactionEnabled).toBe(false);
            expect(referenced.admission).toEqual(admitted);
        } finally {
            if (previous === undefined) delete process.env.EIDNARA_MODES_MODEL;
            else process.env.EIDNARA_MODES_MODEL = previous;
        }
    });

    it("reports a rejected user tier as unresolved", () => {
        for (const [name, body] of [
            ["malformed.jsonc", `{${model}`],
            ["unknown.jsonc", `{"history_summarizer":{"model":"a/b","modle":"c/d"}}`],
            ["string-flag.jsonc", `{"compaction":{"enabled":"false"},${model}}`],
        ] as const) {
            const modes = readEidnaraModes(write(name, body));
            expect([name, modes.admission.status, modes.compactionEnabled]).toEqual([
                name,
                "unresolved",
                false,
            ]);
        }
    });

    // Rejects a load of the user's file alone that leaves the rule to the load of both files.
    it("reads memory as off for a user's switch that is no boolean and for a file that gives no object", () => {
        for (const [body, memoryEnabled] of [
            [`{"memory":{"enabled":"false"}}`, false],
            [`{"memory":false}`, false],
            ["[]", false],
            [`{${model}`, false],
            [`{"memory":{"enabled":true}}`, true],
            ["{}", true],
        ] as const) {
            const modes = readEidnaraModes(write("switch.jsonc", body));
            expect([body, modes.memoryEnabled]).toEqual([body, memoryEnabled]);
        }
    });

    it("keeps a rejected tier's memory opt-out", () => {
        const modes = readEidnaraModes(
            write(
                "opt-out.jsonc",
                `{"memory":{"enabled":false},"compaction":{"enabled":"false"},${model}}`,
            ),
        );
        expect(modes).toEqual({
            enabled: true,
            compactionEnabled: false,
            memoryEnabled: false,
            admission: expect.objectContaining({ status: "unresolved" }),
        });
    });

    it("keeps the opt-outs of a tier the schema refuses for unknown keys", () => {
        for (const [name, body] of [
            [
                "authority-typo.jsonc",
                `{"enabled":false,"memory":{"enabled":false},"history_summarizer":{"model":"a/b","modle":"c/d"}}`,
            ],
            [
                "two-typos.jsonc",
                `{"enabled":false,"memroy":1,"memory":{"enabled":false,"auto_promot":true},"history_summarizer":{"modle":"c/d"}}`,
            ],
        ] as const) {
            expect([name, readEidnaraModes(write(name, body))]).toEqual([
                name,
                {
                    enabled: false,
                    compactionEnabled: false,
                    memoryEnabled: false,
                    admission: expect.objectContaining({ status: "unresolved" }),
                },
            ]);
        }
        expect(
            readEidnaraModes(
                write(
                    "enabled-memory-typo.jsonc",
                    `{"enabled":true,"memory":{"enabled":false,"future_memory_option":1}}`,
                ),
            ),
        ).toEqual({
            enabled: true,
            compactionEnabled: false,
            memoryEnabled: false,
            admission: expect.objectContaining({ status: "unresolved" }),
        });
    });

    it("resolves the compaction mode setup produces once it writes the summarizer model", () => {
        const planned = "anthropic/claude-haiku-4-5";
        const missing = join(tmpdir(), "missing-eidnara.jsonc");
        expect(readEidnaraModes(missing, { summarizerModel: planned }).compactionEnabled).toBe(
            true,
        );
        expect(
            readEidnaraModes(write("empty.jsonc", "{}"), { summarizerModel: planned })
                .compactionEnabled,
        ).toBe(true);
        expect(
            readEidnaraModes(write("off.jsonc", `{"compaction":{"enabled":false}}`), {
                summarizerModel: planned,
            }).compactionEnabled,
        ).toBe(false);
        expect(
            readEidnaraModes(write("disabled.jsonc", `{"enabled":false}`), {
                summarizerModel: planned,
            }).compactionEnabled,
        ).toBe(false);
        expect(
            readEidnaraModes(write("unresolved.jsonc", `{"compaction":{"enabled":"x"}}`), {
                summarizerModel: planned,
            }).compactionEnabled,
        ).toBe(false);
        expect(
            readEidnaraModes(
                write("module.jsonc", `{"history_summarizer":{"module_model":"m/n"}}`),
                {
                    summarizerModel: planned,
                },
            ).compactionEnabled,
        ).toBe(true);
        // Setup deletes `disable` where it writes a model, so the file as it will be does not hold it.
        const off = write("off-key.jsonc", `{"history_summarizer":{"model":"m/n","disable":true}}`);
        expect(readEidnaraModes(off).compactionEnabled).toBe(false);
        expect(readEidnaraModes(off, { summarizerModel: planned }).compactionEnabled).toBe(true);
    });
});

describe("projectModeOverrides", () => {
    const shared = {
        enabled: true,
        compactionEnabled: false,
        memoryEnabled: true,
        admission: { status: "admitted" } as const,
    };
    const optOut = { kind: "memory-opt-out" };
    const none = { kind: "none" };
    const unreadable = { kind: "unreadable" };

    it("reports a project memory opt-out, not the stripped enabled or compaction modes", () => {
        const project = write(
            "p.jsonc",
            `{"enabled":false,"compaction":{"enabled":true},"memory":{"enabled":false}}`,
        );
        expect(projectModeOverrides(project, shared)).toEqual(optOut);
    });

    it("reports the memory opt-out of a project file with a reserved key, which the loaders drop and keep the rest", () => {
        const project = write("c.jsonc", `{"constructor":{},"memory":{"enabled":false}}`);
        expect(projectModeOverrides(project, shared)).toEqual(optOut);
    });

    it("stays silent when the project agrees or says nothing", () => {
        expect(
            projectModeOverrides(write("q.jsonc", `{"compaction":{"enabled":false}}`), shared),
        ).toEqual(none);
        expect(projectModeOverrides(join(tmpdir(), "missing.jsonc"), shared)).toEqual(none);
        expect(
            projectModeOverrides(write("s.jsonc", `{"memory":{"enabled":false}}`), {
                ...shared,
                memoryEnabled: false,
            }),
        ).toEqual(none);
    });

    it("stays silent for a project top-level enabled in either direction, which the loaders strip", () => {
        expect(projectModeOverrides(write("e.jsonc", `{"enabled":false}`), shared)).toEqual(none);
        expect(
            projectModeOverrides(write("f.jsonc", `{"enabled":true}`), {
                ...shared,
                enabled: false,
                memoryEnabled: false,
            }),
        ).toEqual(none);
    });

    it("stays silent when the project turns memory on, which the loaders ignore over a shared false", () => {
        const project = write("r.jsonc", `{"memory":{"enabled":true}}`);
        expect(projectModeOverrides(project, { ...shared, memoryEnabled: false })).toEqual(none);
        expect(projectModeOverrides(project, shared)).toEqual(none);
    });

    // Rejects a look for the literal `false` alone, which every loader no longer takes.
    it("reports a project memory.enabled that is no boolean, and a memory that is no object, as the opt-out that the loaders take it for", () => {
        for (const memory of [
            `{"enabled":false}`,
            `{"enabled":"false"}`,
            `{"enabled":0}`,
            `{"enabled":null}`,
            "false",
        ]) {
            const project = write("n.jsonc", `{"memory":${memory}}`);
            expect([memory, projectModeOverrides(project, shared)]).toEqual([memory, optOut]);
        }
    });

    /** A project's memory opt-out in a file of that many bytes. */
    const optOutOf = (bytes: number) => '{"memory":{"enabled":false}}'.padEnd(bytes);

    it("reports a syntax error, a non-object root, and a path it cannot read as unreadable", () => {
        const directory = mkdtempSync(join(tmpdir(), "eidnara-modes-dir-"));
        roots.push(directory);
        const dangling = join(directory, "eidnara.jsonc");
        symlinkSync("gone", dangling);
        for (const path of [
            dangling,
            write("syntax.jsonc", "{ nope\n"),
            write("array.jsonc", "[]"),
            write("scalar.jsonc", `"memory"`),
            write("large.jsonc", optOutOf(MAX_CONFIG_TIER_BYTES + 1)),
            directory,
        ]) {
            expect([path, projectModeOverrides(path, shared)]).toEqual([path, unreadable]);
        }
        const largest = write("largest.jsonc", optOutOf(MAX_CONFIG_TIER_BYTES));
        expect(projectModeOverrides(largest, shared)).toEqual(optOut);
    });

    // Rejects a reader of the tool that shows what a file holds whose whole the plugins and the daemon refuse.
    it("refuses a file nested past the bound of the loaders, and reads one at the bound", () => {
        const nested = (levels: number) =>
            `{"memory":{"enabled":false},"protected_tags":${"[".repeat(levels - 1)}${"]".repeat(levels - 1)}}`;
        const [read, refused] = [write("at.jsonc", nested(127)), write("past.jsonc", nested(128))];
        expect(projectModeOverrides(read, shared)).toEqual(optOut);
        expect(projectModeOverrides(refused, shared)).toEqual(unreadable);
        const { memory } = readConfigurationTier(read, "project").written;
        expect(memory).toEqual({ enabled: false });
        expect(readConfigurationTier(refused, "project")).toEqual({
            written: {},
            shown: { settings: [], unknown: 0 },
            refusal: "syntax",
            parseError: `${refused}: nested deeper than 127 levels`,
        });
    });

    it("renders an unreadable project file with a fixed reason and a bounded printable path", () => {
        const sentinel = "SENTINEL-4f2a";
        const project = write(
            "bad.jsonc",
            `{\n  // ${sentinel} \u001b[2K\n  "note": 1\n  nope\n}\n`,
        );
        expect(projectModeOverrides(project, shared)).toEqual(unreadable);
        expect(projectModeWarning(project, shared, "EFFECT")).toBe(
            `Project config ${project} could not be read as a JSONC object, so setup did not compare its mode settings with the shared config.`,
        );

        const root = mkdtempSync(join(tmpdir(), "eidnara-modes-path-"));
        roots.push(root);
        const directory = join(root, "repo\u001b[2K", "d".repeat(200), "d".repeat(200));
        mkdirSync(directory, { recursive: true });
        const deep = join(directory, "eidnara.jsonc");
        writeFileSync(deep, `{"memory":{"enabled":false}}`);
        const warning = projectModeWarning(deep, shared, "EFFECT") ?? "";
        const shown = warning.slice("Project config ".length, warning.indexOf(" overrides "));
        expect({
            control: warning.includes("\u001b"),
            length: shown.length,
            truncated: shown.endsWith("..."),
            tail: warning.endsWith(" overrides memory.enabled: false; EFFECT"),
        }).toEqual({ control: false, length: 300, truncated: true, tail: true });
        expect(projectModeWarning(join(tmpdir(), "missing.jsonc"), shared, "EFFECT")).toBe(
            undefined,
        );
    });
});

describe("readEidnaraModes and the Pi loader", () => {
    it("agree on a user memory false when the user file's own command fails recovery", async () => {
        const { loadPiConfig } = await import("@eidnara/pi/config");
        const user = write(
            "eidnara.jsonc",
            JSON.stringify({ memory: { enabled: false }, command: { review: { template: 7 } } }),
        );
        const previous = process.env.XDG_CONFIG_HOME;
        const xdg = mkdtempSync(join(tmpdir(), "eidnara-modes-xdg-"));
        const cwd = mkdtempSync(join(tmpdir(), "eidnara-modes-cwd-"));
        roots.push(xdg, cwd);
        mkdirSync(join(xdg, "eidnara"), { recursive: true });
        writeFileSync(join(xdg, "eidnara", "eidnara.jsonc"), readFileSync(user));
        process.env.XDG_CONFIG_HOME = xdg;
        try {
            const pi = loadPiConfig({ cwd }).config.memory.enabled;
            expect([readEidnaraModes(user).memoryEnabled, pi]).toEqual([false, false]);
        } finally {
            if (previous === undefined) delete process.env.XDG_CONFIG_HOME;
            else process.env.XDG_CONFIG_HOME = previous;
        }
    });
});
