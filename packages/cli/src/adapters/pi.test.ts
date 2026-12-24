import { afterEach, describe, expect, it } from "bun:test";
import {
    chmodSync,
    existsSync,
    mkdirSync,
    mkdtempSync,
    readFileSync,
    realpathSync,
    renameSync,
    rmSync,
    statSync,
    symlinkSync,
    writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { pathToFileURL } from "node:url";
import { writePlanned } from "../lib/file-plan";
import { MissingPackageError } from "../lib/installed-package";
import {
    eidnaraPiPackageEntries,
    installedPiPackage,
    registeredPiPackage,
} from "../lib/pi-helpers";
import { planPiRegistration } from "./pi";

const tempDirs: string[] = [];

afterEach(() => {
    for (const dir of tempDirs.splice(0)) rmSync(dir, { recursive: true, force: true });
});

/** A settings file with `content` in an agent directory of its own. */
function tempSettings(content: string): string {
    const root = realpathSync(mkdtempSync(join(tmpdir(), "eidnara-pi-adapter-")));
    tempDirs.push(root);
    const agentDir = join(root, "agent");
    mkdirSync(agentDir);
    const settingsPath = join(agentDir, "settings.json");
    writeFileSync(settingsPath, content);
    return settingsPath;
}

/** A directory beside the settings file that holds the package. */
function checkoutBeside(settingsPath: string, name = "checkout"): string {
    const dir = join(dirname(settingsPath), name);
    mkdirSync(dir, { recursive: true });
    writeFileSync(
        join(dir, "package.json"),
        JSON.stringify({ name: "@eidnara/pi", pi: { extensions: ["./dist/index.js"] } }),
    );
    return dir;
}

/** Plans and writes, as setup and `doctor --force` do, and says what was done. */
function register(settingsPath: string): string {
    const registration = planPiRegistration(settingsPath);
    writePlanned([registration]);
    return registration.describe(true);
}

const packagesOf = (settingsPath: string): unknown[] =>
    JSON.parse(readFileSync(settingsPath, "utf-8")).packages;

const stateOf = (settingsPath: string) =>
    registeredPiPackage(eidnaraPiPackageEntries(packagesOf(settingsPath), dirname(settingsPath)))
        ?.state;

describe("planPiRegistration", () => {
    it("adds the installed package once and reports it present afterwards", () => {
        const others = ["npm:other", { name: "two", version: "2.0.0" }];
        const settingsPath = tempSettings(JSON.stringify({ packages: others }));

        expect(register(settingsPath)).toBe(`Added ${installedPiPackage()} to ${settingsPath}`);
        expect(packagesOf(settingsPath)).toEqual([...others, installedPiPackage()]);
        expect(stateOf(settingsPath)).toBe("loads");

        expect(register(settingsPath)).toContain("is already registered at");
        expect(packagesOf(settingsPath)).toHaveLength(3);
    });

    it("refuses to replace a packages value that is no array", () => {
        const before = JSON.stringify({ packages: "npm:other" });
        const settingsPath = tempSettings(before);

        expect(() => register(settingsPath)).toThrow("not an array");
        expect(readFileSync(settingsPath, "utf-8")).toBe(before);
    });

    it.each([
        ["an npm source", "npm:@eidnara/pi"],
        ["a pinned npm source", "npm:@eidnara/pi@0.1.0"],
        // `pi install` writes a local path relative to the settings file.
        ["a directory that is gone", "../eidnara-install/node_modules/@eidnara/pi"],
    ])("puts the installed package in the place of %s, which Pi cannot load", (_, dead) => {
        const settingsPath = tempSettings(
            JSON.stringify({ packages: ["npm:@eidnara/pi-extras", dead, "npm:last"] }),
        );
        expect(stateOf(settingsPath)).toBeUndefined();

        const message = register(settingsPath);

        expect(message).toContain("Replaced ");
        expect(message).toContain(`with ${installedPiPackage()} in ${settingsPath}`);
        expect(packagesOf(settingsPath)).toEqual([
            "npm:@eidnara/pi-extras",
            installedPiPackage(),
            "npm:last",
        ]);
        expect(stateOf(settingsPath)).toBe("loads");
    });

    it("changes the source alone of an entry in the object form", () => {
        const settingsPath = tempSettings(
            JSON.stringify({ packages: [{ source: "npm:@eidnara/pi", skills: [] }] }),
        );

        register(settingsPath);

        expect(packagesOf(settingsPath)).toEqual([{ source: installedPiPackage(), skills: [] }]);
    });

    it.each([
        ["behind", ["npm:@eidnara/pi", "npm:other", "FILTERED"]],
        ["ahead of", ["FILTERED", "npm:other", "npm:@eidnara/pi"]],
        ["behind one with a key that Pi does not read, and", ["LABELLED", "npm:other", "FILTERED"]],
        ["ahead of one with such a key, and", ["FILTERED", "npm:other", "LABELLED"]],
    ])("gives the place to the dead entry with filters where it stands %s one without", (_, order) => {
        const packages = order.map((entry) => {
            if (entry === "LABELLED") return { source: "npm:@eidnara/pi", label: "old" };
            return entry === "FILTERED"
                ? { source: "/gone/node_modules/@eidnara/pi", extensions: [] }
                : entry;
        });
        const settingsPath = tempSettings(JSON.stringify({ packages }));

        register(settingsPath);

        const kept = { source: installedPiPackage(), extensions: [] };
        expect(packagesOf(settingsPath)).toEqual(
            order[0] === "FILTERED" ? [kept, "npm:other"] : ["npm:other", kept],
        );
    });

    it.each([
        ["an empty list", { extensions: [] }, true],
        ["what `pi config` writes", { extensions: ["-dist/index.js"] }, true],
        ["`autoload: false`", { autoload: false }, true],
        ["a filter on skills", { skills: [] }, false],
        ["no filter", {}, false],
    ])("says of a dead entry with %s whether the new one turns the extension off", (_, filters, off) => {
        const dead = { source: "npm:@eidnara/pi", ...filters };
        const settingsPath = tempSettings(JSON.stringify({ packages: [dead, "npm:other"] }));
        const clause = "; its entry turns the extension off, which stays so";

        const plan = planPiRegistration(settingsPath);

        expect(plan.off).toBe(off);
        expect(plan.describe(false).endsWith(clause)).toBe(off);
        expect(register(settingsPath).endsWith(clause)).toBe(off);
        expect(packagesOf(settingsPath)).toEqual([
            { ...dead, source: installedPiPackage() },
            "npm:other",
        ]);
        expect(stateOf(settingsPath)).toBe(off ? "off" : "loads");
    });

    it("does not go by the filters of a dead entry that it removes", () => {
        const removed = { source: "/gone/node_modules/@eidnara/pi", extensions: [] };
        const kept = { source: "npm:@eidnara/pi", skills: [] };
        const settingsPath = tempSettings(JSON.stringify({ packages: [kept, removed] }));

        expect(register(settingsPath)).not.toContain("turns the extension off");
        expect(packagesOf(settingsPath)).toEqual([{ source: installedPiPackage(), skills: [] }]);
    });

    it("registers nothing beside a checkout's path that is gone, and names it", () => {
        const settingsPath = tempSettings("{}");
        const root = join(settingsPath, "..", "..");
        // The path that setup registers out of a checkout, before and after that is moved.
        const cli = join(root, "repo", "packages", "cli");
        const plugin = join(root, "repo", "packages", "pi-plugin");
        for (const [dir, name] of [
            [cli, "@eidnara/cli"],
            [plugin, "@eidnara/pi"],
        ] as const) {
            mkdirSync(dir, { recursive: true });
            writeFileSync(join(dir, "package.json"), JSON.stringify({ name }));
        }
        const source = installedPiPackage(pathToFileURL(join(cli, "index.js")).href);
        expect(source).toBe(plugin);
        renameSync(join(root, "repo"), join(root, "moved"));
        const before = JSON.stringify({ packages: [{ source, extensions: [] }, "npm:other"] });
        writeFileSync(settingsPath, before);

        expect(() => register(settingsPath)).toThrow(
            `packages[] names ${source}, which is not there and may have been Eidnara's`,
        );
        expect(() => register(settingsPath)).toThrow(`\`pi remove ${source}\``);
        expect(readFileSync(settingsPath, "utf-8")).toBe(before);
    });

    it("leaves an entry whose extension the user turned off, and adds none beside it", () => {
        const settingsPath = tempSettings("{}");
        checkoutBeside(settingsPath);
        const off = { source: "checkout", extensions: [] };
        const alone = JSON.stringify({ packages: [off] });
        writeFileSync(settingsPath, alone);

        const message = register(settingsPath);

        expect(message).toContain("is already registered at");
        expect(message).toContain("its entry turns the extension off, which stays so");
        expect(readFileSync(settingsPath, "utf-8")).toBe(alone);

        writeFileSync(settingsPath, JSON.stringify({ packages: ["npm:@eidnara/pi", off] }));
        register(settingsPath);
        expect(packagesOf(settingsPath)).toEqual([off]);
    });

    it("goes by the first of two entries for one directory, as Pi does", () => {
        const settingsPath = tempSettings("{}");
        checkoutBeside(settingsPath);
        const off = { source: "checkout", extensions: [] };
        for (const [packages, isOff] of [
            [[off, "./checkout/"], true],
            [["./checkout/", off], false],
        ] as const) {
            const before = JSON.stringify({ packages });
            writeFileSync(settingsPath, before);

            expect(planPiRegistration(settingsPath).off).toBe(isOff);
            register(settingsPath);
            expect(readFileSync(settingsPath, "utf-8")).toBe(before);
        }
    });

    it("keeps the filters of an install that is gone and was written with a last slash", () => {
        const settingsPath = tempSettings(
            JSON.stringify({
                packages: [
                    { source: "file:///gone/node_modules/@eidnara/pi/", extensions: [] },
                    "npm:other",
                ],
            }),
        );

        register(settingsPath);

        expect(packagesOf(settingsPath)).toEqual([
            { source: installedPiPackage(), extensions: [] },
            "npm:other",
        ]);
    });

    it.if(process.platform !== "win32" && process.getuid?.() !== 0)(
        "leaves an install that it may not look up, and registers nothing beside it",
        () => {
            const settingsPath = tempSettings("{}");
            const checkout = checkoutBeside(settingsPath);
            const closed = join(dirname(settingsPath), "closed");
            const install = checkoutBeside(settingsPath, "closed/node_modules/@eidnara/pi");
            const filtered = { source: install, extensions: [] };
            chmodSync(closed, 0o000);
            try {
                const alone = JSON.stringify({ packages: [filtered, "npm:@eidnara/pi"] });
                writeFileSync(settingsPath, alone);
                expect(() => register(settingsPath)).toThrow(
                    `${install}, which cannot be looked up (EACCES)`,
                );
                expect(readFileSync(settingsPath, "utf-8")).toBe(alone);

                const beside = JSON.stringify({ packages: [filtered, checkout] });
                writeFileSync(settingsPath, beside);
                const kept = register(settingsPath);
                expect(kept).toContain("is already registered at");
                expect(kept).toContain(`${install} cannot be looked up (EACCES)`);
                expect(readFileSync(settingsPath, "utf-8")).toBe(beside);
            } finally {
                chmodSync(closed, 0o755);
            }
        },
    );

    it("does not write a file whose entry loads, whatever form the user gave it", () => {
        const settingsPath = tempSettings("");
        checkoutBeside(settingsPath);
        const own = `{\n\t"theme":"dark",\n\n\t"packages":["checkout"   ,"npm:other"]}`;
        writeFileSync(settingsPath, own);
        const inode = statSync(settingsPath).ino;

        register(settingsPath);

        expect(readFileSync(settingsPath, "utf-8")).toBe(own);
        // A write goes to a sibling that is renamed over the file.
        expect(statSync(settingsPath).ino).toBe(inode);
        writeFileSync(settingsPath, JSON.stringify({ packages: [] }));
        register(settingsPath);
        expect(statSync(settingsPath).ino).not.toBe(inode);
    });

    it("plans each change without a write, and says when there is no package to register", () => {
        const packages = ["npm:@eidnara/pi", "npm:other"];
        const before = JSON.stringify({ packages });
        const settingsPath = tempSettings(before);
        const missing = () => {
            throw new MissingPackageError("@eidnara/pi is not installed beside @eidnara/cli");
        };

        expect(planPiRegistration(settingsPath, () => "/new/pi").describe(false)).toBe(
            `would replace npm:@eidnara/pi with /new/pi in ${settingsPath}`,
        );
        expect(() => planPiRegistration(settingsPath, missing)).toThrow(MissingPackageError);
        expect(readFileSync(settingsPath, "utf-8")).toBe(before);

        const absent = join(settingsPath, "..", "none.json");
        expect(planPiRegistration(absent, () => "/new/pi").describe(false)).toBe(
            `would add /new/pi to ${absent}`,
        );
        expect(existsSync(absent)).toBe(false);

        // An entry that loads needs no package beside the CLI.
        const checkout = checkoutBeside(settingsPath);
        writeFileSync(settingsPath, JSON.stringify({ packages: ["checkout", ...packages] }));
        expect(planPiRegistration(settingsPath, missing).describe(false)).toBe(
            `would remove npm:@eidnara/pi beside ${checkout} in ${settingsPath}`,
        );
    });

    it("keeps a local entry that loads and removes the ones beside it that Pi cannot load", () => {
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
        const checkout = checkoutBeside(settingsPath);

        expect(register(settingsPath)).toContain(
            `Removed npm:@eidnara/pi, /gone/node_modules/@eidnara/pi beside ${checkout}`,
        );
        expect(packagesOf(settingsPath)).toEqual(["checkout", "npm:other"]);

        const written = readFileSync(settingsPath, "utf-8");
        expect(register(settingsPath)).toContain("is already registered at");
        expect(readFileSync(settingsPath, "utf-8")).toBe(written);
    });

    it.each([
        ["malformed text", `{"packages":[\n`, "Refusing to overwrite unparseable config"],
        [
            "a comment",
            `{\n  // mine\n  "packages": ["npm:@eidnara/pi"]\n}\n`,
            "line 2, column 3: a comment. Pi reads this file as strict JSON and takes nothing of it",
        ],
        [
            "a comma too many",
            `{ "packages": ["npm:@eidnara/pi",] }\n`,
            "text that is no strict JSON. Pi reads this file as strict JSON",
        ],
    ])("leaves a file with %s, and says so", (_, before, words) => {
        const settingsPath = tempSettings(before);

        expect(() => register(settingsPath)).toThrow(words);
        expect(readFileSync(settingsPath, "utf-8")).toBe(before);
    });

    it("takes a file that begins with a byte order mark, as Pi does", () => {
        const settingsPath = tempSettings(`\uFEFF{ "packages": ["npm:other"] }`);

        expect(register(settingsPath)).toContain("Added ");
        expect(packagesOf(settingsPath)).toEqual(["npm:other", installedPiPackage()]);
    });

    it("resolves a relative entry beside the link by which Pi names the file", () => {
        const real = tempSettings(JSON.stringify({ packages: ["checkout"] }));
        const profile = join(real, "..", "..", "profile");
        mkdirSync(profile);
        const link = join(profile, "settings.json");
        symlinkSync(real, link);
        const checkout = checkoutBeside(link);

        expect(planPiRegistration(link).describe(true)).toContain(
            `is already registered at ${checkout}`,
        );
    });
});
