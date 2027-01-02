import { afterEach, describe, expect, it } from "bun:test";
import {
    chmodSync,
    existsSync,
    mkdirSync,
    mkdtempSync,
    readFileSync,
    renameSync,
    rmSync,
    statSync,
    symlinkSync,
    writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { MissingPackageError } from "../lib/installed-package";
import { installedPiPackage } from "../lib/pi-helpers";
import { ensurePiPackageEntry, PiAdapter, previewPiPackageEntry } from "./pi";

const originalPiDir = process.env.PI_CODING_AGENT_DIR;
const tempDirs: string[] = [];

afterEach(() => {
    if (originalPiDir === undefined) delete process.env.PI_CODING_AGENT_DIR;
    else process.env.PI_CODING_AGENT_DIR = originalPiDir;
    for (const dir of tempDirs.splice(0)) rmSync(dir, { recursive: true, force: true });
});

/** A settings file with `content` in an agent directory of its own, which the adapter then reads. */
function tempSettings(content: string): string {
    const root = mkdtempSync(join(tmpdir(), "eidnara-pi-adapter-"));
    tempDirs.push(root);
    const agentDir = join(root, "agent");
    mkdirSync(agentDir);
    process.env.PI_CODING_AGENT_DIR = agentDir;
    const settingsPath = join(agentDir, "settings.json");
    writeFileSync(settingsPath, content);
    return settingsPath;
}

describe("PiAdapter settings safety", () => {
    it("adds the installed package once and reports it present afterwards", async () => {
        const root = mkdtempSync(join(tmpdir(), "eidnara-pi-adapter-"));
        tempDirs.push(root);
        process.env.PI_CODING_AGENT_DIR = root;
        const settingsPath = join(root, "settings.json");
        const others = ["npm:other", { name: "two", version: "2.0.0" }];
        writeFileSync(settingsPath, JSON.stringify({ packages: others }));
        const adapter = new PiAdapter();

        const added = await adapter.ensurePluginEntry();
        expect(added).toMatchObject({ ok: true, action: "added", configPath: settingsPath });
        expect(JSON.parse(readFileSync(settingsPath, "utf-8")).packages).toEqual([
            ...others,
            installedPiPackage(),
        ]);
        expect(adapter.hasPluginEntry()).toBe(true);

        const again = await adapter.ensurePluginEntry();
        expect(again.action).toBe("already_present");
        expect(JSON.parse(readFileSync(settingsPath, "utf-8")).packages).toHaveLength(3);
    });

    it("reports a non-array packages value as absent and refuses to replace it", async () => {
        const root = mkdtempSync(join(tmpdir(), "eidnara-pi-adapter-scalar-"));
        tempDirs.push(root);
        process.env.PI_CODING_AGENT_DIR = root;
        const settingsPath = join(root, "settings.json");
        const before = JSON.stringify({ packages: "npm:other" });
        writeFileSync(settingsPath, before);
        const adapter = new PiAdapter();

        expect(adapter.hasPluginEntry()).toBe(false);
        const result = await adapter.ensurePluginEntry();

        expect(result.ok).toBe(false);
        expect(result.action).toBe("error");
        expect(result.message).toContain("not an array");
        expect(readFileSync(settingsPath, "utf-8")).toBe(before);
    });

    it.each([
        ["an npm source", "npm:@eidnara/pi"],
        ["a pinned npm source", "npm:@eidnara/pi@0.1.0"],
        // `pi install` writes a local path relative to the settings file.
        ["a directory that is gone", "../eidnara-install/node_modules/@eidnara/pi"],
    ])("puts the installed package in the place of %s, which Pi cannot load", async (_, dead) => {
        const settingsPath = tempSettings(
            JSON.stringify({ packages: ["npm:@eidnara/pi-extras", dead, "npm:last"] }),
        );
        const adapter = new PiAdapter();

        expect(adapter.hasPluginEntry()).toBe(false);
        const result = await adapter.ensurePluginEntry();

        expect(result.action).toBe("updated");
        expect(result.message).toContain(`with ${installedPiPackage()} in ${settingsPath}`);
        const written = readFileSync(settingsPath, "utf-8");
        expect(JSON.parse(written).packages).toEqual([
            "npm:@eidnara/pi-extras",
            installedPiPackage(),
            "npm:last",
        ]);
        expect(adapter.hasPluginEntry()).toBe(true);
    });

    it("changes the source alone of an entry in the object form", async () => {
        const settingsPath = tempSettings(
            JSON.stringify({ packages: [{ source: "npm:@eidnara/pi", skills: [] }] }),
        );

        await new PiAdapter().ensurePluginEntry();

        expect(JSON.parse(readFileSync(settingsPath, "utf-8")).packages).toEqual([
            { source: installedPiPackage(), skills: [] },
        ]);
    });

    it.each([
        ["behind", ["npm:@eidnara/pi", "npm:other", "FILTERED"]],
        ["ahead of", ["FILTERED", "npm:other", "npm:@eidnara/pi"]],
    ])("gives the place to the dead entry with filters where it stands %s one without", async (_, order) => {
        const gone = "/gone/node_modules/@eidnara/pi";
        const packages = order.map((entry) =>
            entry === "FILTERED" ? { source: gone, extensions: [] } : entry,
        );
        const settingsPath = tempSettings(JSON.stringify({ packages }));

        const result = await new PiAdapter().ensurePluginEntry();

        expect(result.action).toBe("updated");
        const kept = { source: installedPiPackage(), extensions: [] };
        expect(JSON.parse(readFileSync(settingsPath, "utf-8")).packages).toEqual(
            order[0] === "FILTERED" ? [kept, "npm:other"] : ["npm:other", kept],
        );
    });

    it("keeps the filters of an install that is gone and was written with a last slash", async () => {
        const settingsPath = tempSettings(
            JSON.stringify({
                packages: [
                    { source: "file:///gone/node_modules/@eidnara/pi/", extensions: [] },
                    "npm:other",
                ],
            }),
        );

        await new PiAdapter().ensurePluginEntry();

        expect(JSON.parse(readFileSync(settingsPath, "utf-8")).packages).toEqual([
            { source: installedPiPackage(), extensions: [] },
            "npm:other",
        ]);
    });

    it.if(process.platform !== "win32" && process.getuid?.() !== 0)(
        "leaves an install that it may not look up, and registers nothing beside it",
        async () => {
            const settingsPath = tempSettings("{}");
            const root = join(settingsPath, "..", "..");
            const install = join(root, "closed", "node_modules", "@eidnara", "pi");
            const checkout = join(root, "checkout");
            for (const dir of [install, checkout]) {
                mkdirSync(dir, { recursive: true });
                writeFileSync(join(dir, "package.json"), JSON.stringify({ name: "@eidnara/pi" }));
            }
            const filtered = { source: install, extensions: [] };
            chmodSync(join(root, "closed"), 0o000);
            try {
                const alone = JSON.stringify({ packages: [filtered, "npm:@eidnara/pi"] });
                writeFileSync(settingsPath, alone);
                const refused = await new PiAdapter().ensurePluginEntry();
                expect(refused.ok).toBe(false);
                expect(refused.message).toContain(`${install} (EACCES)`);
                expect(readFileSync(settingsPath, "utf-8")).toBe(alone);

                const beside = JSON.stringify({ packages: [filtered, checkout] });
                writeFileSync(settingsPath, beside);
                const kept = await new PiAdapter().ensurePluginEntry();
                expect(kept.action).toBe("already_present");
                expect(kept.message).toContain(`${install} (EACCES) cannot be looked up`);
                expect(readFileSync(settingsPath, "utf-8")).toBe(beside);
            } finally {
                chmodSync(join(root, "closed"), 0o755);
            }
        },
    );

    it("does not write a file whose entry loads, whatever form the user gave it", async () => {
        const settingsPath = tempSettings("");
        const checkout = join(settingsPath, "..", "checkout");
        mkdirSync(checkout);
        writeFileSync(join(checkout, "package.json"), JSON.stringify({ name: "@eidnara/pi" }));
        const own = `{\n\t"theme":"dark",\n\n\t"packages":["checkout"   ,"npm:other"]}`;
        writeFileSync(settingsPath, own);
        const inode = statSync(settingsPath).ino;

        const result = await new PiAdapter().ensurePluginEntry();

        expect(result.action).toBe("already_present");
        expect(readFileSync(settingsPath, "utf-8")).toBe(own);
        // A write goes to a sibling that is renamed over the file.
        expect(statSync(settingsPath).ino).toBe(inode);
        writeFileSync(settingsPath, JSON.stringify({ packages: [] }));
        await new PiAdapter().ensurePluginEntry();
        expect(statSync(settingsPath).ino).not.toBe(inode);
    });

    it("previews each change without a write, and says when there is no package to register", () => {
        const packages = ["npm:@eidnara/pi", "npm:other"];
        const settingsPath = tempSettings(JSON.stringify({ packages }));
        const before = readFileSync(settingsPath, "utf-8");
        const missing = () => {
            throw new MissingPackageError("@eidnara/pi is not installed beside @eidnara/cli");
        };

        expect(previewPiPackageEntry(settingsPath, () => "/new/pi")).toEqual({
            ok: true,
            message: `would replace npm:@eidnara/pi with /new/pi in ${settingsPath}`,
        });
        expect(previewPiPackageEntry(settingsPath, missing)).toEqual({
            ok: false,
            message: "@eidnara/pi is not installed beside @eidnara/cli",
            packageMissing: true,
        });
        expect(readFileSync(settingsPath, "utf-8")).toBe(before);

        const absent = join(settingsPath, "..", "none.json");
        expect(previewPiPackageEntry(absent, () => "/new/pi").message).toBe(
            `would add /new/pi to ${absent}`,
        );
        expect(existsSync(absent)).toBe(false);

        // An entry that loads needs no package beside the CLI.
        const checkout = join(settingsPath, "..", "checkout");
        mkdirSync(checkout);
        writeFileSync(join(checkout, "package.json"), JSON.stringify({ name: "@eidnara/pi" }));
        writeFileSync(settingsPath, JSON.stringify({ packages: ["checkout", ...packages] }));
        expect(previewPiPackageEntry(settingsPath, missing)).toEqual({
            ok: true,
            loaded: checkout,
            message: `would remove npm:@eidnara/pi beside ${checkout} in ${settingsPath}`,
        });
    });

    it("keeps a local entry that loads and removes the ones beside it that Pi cannot load", async () => {
        const settingsPath = tempSettings(
            JSON.stringify({
                packages: [
                    "npm:@eidnara/pi",
                    "checkout",
                    "/gone/node_modules/@eidnara/pi",
                    "npm:other",
                ],
            }),
        );
        const checkout = join(settingsPath, "..", "checkout");
        mkdirSync(checkout);
        writeFileSync(join(checkout, "package.json"), JSON.stringify({ name: "@eidnara/pi" }));

        const result = await new PiAdapter().ensurePluginEntry();

        expect(result.message).toContain(
            `Removed npm:@eidnara/pi, /gone/node_modules/@eidnara/pi beside ${checkout}`,
        );
        const written = readFileSync(settingsPath, "utf-8");
        expect(JSON.parse(written).packages).toEqual(["checkout", "npm:other"]);

        expect((await new PiAdapter().ensurePluginEntry()).action).toBe("already_present");
        expect(readFileSync(settingsPath, "utf-8")).toBe(written);
    });

    it("leaves the settings as they are when no package is installed beside the CLI", () => {
        const before = JSON.stringify({ packages: ["npm:@eidnara/pi"] });
        const settingsPath = tempSettings(before);

        const result = ensurePiPackageEntry(settingsPath, () => {
            throw new Error("@eidnara/pi is not installed beside @eidnara/cli");
        });

        expect(result).toMatchObject({ ok: false, action: "error" });
        expect(result.message).toContain("is not installed beside @eidnara/cli");
        expect(readFileSync(settingsPath, "utf-8")).toBe(before);
    });

    it("keeps a save between the read and the write, and says so", () => {
        const settingsPath = tempSettings(`{ "packages": ["npm:other"] }`);
        const saved = `{ "packages": ["npm:theirs"] }`;

        const result = ensurePiPackageEntry(settingsPath, () => {
            writeFileSync(settingsPath, saved);
            return installedPiPackage();
        });

        expect(readFileSync(settingsPath, "utf-8")).toBe(saved);
        expect(result).toEqual({
            ok: false,
            action: "error",
            message: `Failed to update ${settingsPath}: ${settingsPath} changed while setup was running, so setup wrote nothing there and that edit is kept. Run \`eidnara setup\` again.`,
            configPath: settingsPath,
        });
    });

    it.if(process.platform !== "win32")(
        "keeps a save that takes the place of the link to the settings",
        () => {
            const settingsPath = tempSettings("");
            const dotfile = join(settingsPath, "..", "dotfile.json");
            const before = `{ "packages": ["npm:other"] }`;
            writeFileSync(dotfile, before);
            rmSync(settingsPath);
            symlinkSync(dotfile, settingsPath);
            const saved = `{ "packages": ["npm:theirs"] }`;

            const result = ensurePiPackageEntry(settingsPath, () => {
                rmSync(settingsPath);
                writeFileSync(settingsPath, saved);
                return installedPiPackage();
            });

            expect(result.message).toContain(`${settingsPath} changed while setup was running`);
            expect(readFileSync(settingsPath, "utf-8")).toBe(saved);
            expect(readFileSync(dotfile, "utf-8")).toBe(before);
        },
    );

    it("takes back no save that differs from its own write in a broken byte alone", () => {
        const settingsPath = tempSettings(JSON.stringify({ name: "\u{fffd}", packages: [] }));
        const { undo } = ensurePiPackageEntry(settingsPath);
        const [ahead, behind] = readFileSync(settingsPath, "utf-8").split("\u{fffd}") as [
            string,
            string,
        ];
        const saved = Buffer.concat([Buffer.from(ahead), Buffer.from([0xff]), Buffer.from(behind)]);
        writeFileSync(settingsPath, saved);

        expect(() => undo?.()).toThrow(`${settingsPath} changed after setup wrote it`);
        expect(readFileSync(settingsPath).equals(saved)).toBe(true);
    });

    it.if(process.platform !== "win32")(
        "takes back nothing through a link that took the place of the settings",
        () => {
            const settingsPath = tempSettings(`{ "packages": [] }`);
            const { undo } = ensurePiPackageEntry(settingsPath);
            const written = readFileSync(settingsPath, "utf-8");
            const other = join(settingsPath, "..", "other.json");
            writeFileSync(other, written);
            rmSync(settingsPath);
            symlinkSync(other, settingsPath);

            expect(() => undo?.()).toThrow(`${settingsPath} changed after setup wrote it`);
            expect(readFileSync(other, "utf-8")).toBe(written);
        },
    );

    it.if(process.platform !== "win32")(
        "names settings that it made and that were moved with the link to their directory",
        () => {
            const settingsPath = tempSettings("");
            rmSync(settingsPath);
            const agentDir = join(settingsPath, "..");
            const [mine, other] = [`${agentDir}-mine`, `${agentDir}-other`];
            renameSync(agentDir, mine);
            mkdirSync(other);
            symlinkSync(mine, agentDir);
            const { undo } = ensurePiPackageEntry(settingsPath);
            renameSync(join(mine, "settings.json"), join(other, "settings.json"));
            rmSync(agentDir);
            symlinkSync(other, agentDir);

            expect(() => undo?.()).toThrow(`${settingsPath} changed after setup wrote it`);
            expect(existsSync(join(other, "settings.json"))).toBe(true);
        },
    );

    it.if(process.platform !== "win32" && process.getuid?.() !== 0)(
        "writes over empty settings that it may not open, as its preview says",
        () => {
            const settingsPath = tempSettings("");
            chmodSync(settingsPath, 0o000);
            expect(previewPiPackageEntry(settingsPath).ok).toBe(true);
            expect(ensurePiPackageEntry(settingsPath)).toMatchObject({ ok: true, action: "added" });
        },
    );

    it("aborts plugin updates when existing settings are malformed", async () => {
        const root = mkdtempSync(join(tmpdir(), "eidnara-pi-adapter-"));
        tempDirs.push(root);
        process.env.PI_CODING_AGENT_DIR = root;
        const settingsPath = join(root, "settings.json");
        const malformed = `{"packages":[\n`;
        writeFileSync(settingsPath, malformed);

        const result = await new PiAdapter().ensurePluginEntry();

        expect(result.ok).toBe(false);
        expect(result.message).toContain("Refusing to overwrite unparseable config");
        expect(readFileSync(settingsPath, "utf-8")).toBe(malformed);
    });

    it.each([
        ["a comment", (entry: string) => `{\n  // keep me\n  "packages": [${entry}]\n}\n`],
        ["a last comma", (entry: string) => `{ "packages": [\n  ${entry}, // mine\n\n] }\n`],
    ])("refuses settings with %s, which Pi does not load, and sees no entry in them", async (_what, around) => {
        for (const entry of ["npm:other", installedPiPackage()]) {
            const before = around(JSON.stringify(entry));
            const settingsPath = tempSettings(before);
            const adapter = new PiAdapter();

            expect(adapter.hasPluginEntry()).toBe(false);
            const result = await adapter.ensurePluginEntry();

            expect(result).toMatchObject({ ok: false, action: "error" });
            expect(result.message).toContain("as strict JSON and refuses it");
            expect(readFileSync(settingsPath, "utf-8")).toBe(before);
        }
    });
});
