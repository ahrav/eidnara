import { afterEach, describe, expect, it } from "bun:test";
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { parse as parseJsonc } from "comment-json";
import { installedPiPackage } from "../lib/pi-helpers";
import { ensurePiPackageEntry, PiAdapter } from "./pi";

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
            `{ "packages": [\n  /* one */ "npm:@eidnara/pi-extras",\n  ${JSON.stringify(dead)},\n  /* two */ "npm:last"\n] }\n`,
        );
        const adapter = new PiAdapter();

        expect(adapter.hasPluginEntry()).toBe(false);
        const result = await adapter.ensurePluginEntry();

        expect(result.action).toBe("updated");
        expect(result.message).toContain(`with ${installedPiPackage()} in ${settingsPath}`);
        const written = readFileSync(settingsPath, "utf-8");
        expect((parseJsonc(written) as { packages: unknown }).packages).toEqual([
            "npm:@eidnara/pi-extras",
            installedPiPackage(),
            "npm:last",
        ]);
        expect(written).toContain("/* one */");
        expect(written).toContain("/* two */");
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

    it("keeps a local entry that loads and removes the ones beside it that Pi cannot load", async () => {
        const settingsPath = tempSettings(
            `{ "packages": [\n  "npm:@eidnara/pi",\n  /* mine */ "checkout",\n  "/gone/node_modules/@eidnara/pi",\n  /* other */ "npm:other"\n] }\n`,
        );
        const checkout = join(settingsPath, "..", "checkout");
        mkdirSync(checkout);
        writeFileSync(join(checkout, "package.json"), JSON.stringify({ name: "@eidnara/pi" }));

        const result = await new PiAdapter().ensurePluginEntry();

        expect(result.message).toContain(
            `Removed npm:@eidnara/pi, /gone/node_modules/@eidnara/pi beside ${checkout}`,
        );
        const written = readFileSync(settingsPath, "utf-8");
        expect((parseJsonc(written) as { packages: unknown }).packages).toEqual([
            "checkout",
            "npm:other",
        ]);
        expect(written).toContain("/* mine */");
        expect(written).toContain("/* other */");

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

    it("keeps existing comments when adding the package entry", async () => {
        const root = mkdtempSync(join(tmpdir(), "eidnara-pi-adapter-"));
        tempDirs.push(root);
        process.env.PI_CODING_AGENT_DIR = root;
        const settingsPath = join(root, "settings.json");
        writeFileSync(
            settingsPath,
            `{\n  // keep me\n  "packages": ["npm:other"] /* trailing */\n}\n`,
        );

        const result = await new PiAdapter().ensurePluginEntry();

        expect(result.action).toBe("added");
        const written = readFileSync(settingsPath, "utf-8");
        expect(written).toContain("// keep me");
        expect(written).toContain("/* trailing */");
        expect(written).toContain(installedPiPackage());
    });
});
