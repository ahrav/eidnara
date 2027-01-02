import { afterEach, beforeEach, describe, expect, type Mock, spyOn, test } from "bun:test";
import * as fs from "node:fs";
import {
    mkdirSync,
    mkdtempSync,
    renameSync,
    rmSync,
    statSync,
    symlinkSync,
    utimesSync,
    writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import {
    eidnaraProjectConfigBasePath,
    eidnaraUserConfigBasePath,
    resolveEidnaraProjectConfigPath,
    resolveEidnaraUserConfigPath,
    userFileChangedBy,
} from "./config-paths";

const saved = { XDG_CONFIG_HOME: process.env.XDG_CONFIG_HOME, HOME: process.env.HOME };

beforeEach(() => {
    delete process.env.XDG_CONFIG_HOME;
    process.env.HOME = "/home/user";
});

afterEach(() => {
    for (const [key, value] of Object.entries(saved)) {
        if (value === undefined) delete process.env[key];
        else process.env[key] = value;
    }
});

describe("config paths", () => {
    // Rejects a look at the time of the last write, which a file that is moved into place keeps, one that passes over a link
    // that was turned, and one that takes a file that is gone for a change.
    test("the user's file changed last where it was written, moved or reached by another link", async () => {
        (userFileChangedBy as Mock<typeof userFileChangedBy>).mockRestore();
        const home = mkdtempSync(join(tmpdir(), "eidnara-changed-"));
        try {
            process.env.XDG_CONFIG_HOME = home;
            expect(userFileChangedBy()).toBe(0);
            for (const name of ["a", "b"]) {
                mkdirSync(join(home, name));
                writeFileSync(join(home, name, "eidnara.jsonc"), "{}");
            }
            const ofB = statSync(join(home, "b", "eidnara.jsonc")).ctimeMs;
            await Bun.sleep(30);
            symlinkSync("b", join(home, "eidnara"));
            const linked = userFileChangedBy() ?? 0;
            expect(linked).toBeGreaterThanOrEqual(Math.floor(ofB) + 20 + 20);
            await Bun.sleep(30);
            utimesSync(join(home, "a", "eidnara.jsonc"), new Date(0), new Date(0));
            renameSync(join(home, "a", "eidnara.jsonc"), join(home, "b", "eidnara.jsonc"));
            expect(userFileChangedBy()).toBeGreaterThanOrEqual(linked + 20);
            expect(userFileChangedBy()).toBeLessThanOrEqual(Date.now() + 20);
            rmSync(join(home, "b", "eidnara.jsonc"));
            expect(userFileChangedBy()).toBe(linked);
            // Of a stamp of whole seconds the rest is not known, so it can lie behind a later link of finer time.
            const at = (ctimeNs: bigint) =>
                ({ ctimeNs, isSymbolicLink: () => true }) as fs.BigIntStats;
            const ofFile = spyOn(fs, "statSync").mockReturnValue(at(7_000_000_000n));
            const ofLinks = spyOn(fs, "lstatSync").mockReturnValue(at(7_500_000_000n));
            try {
                expect(userFileChangedBy()).toBe(8_020);
                ofFile.mockReturnValue(at(7_001_000_000n));
                expect(userFileChangedBy()).toBe(7_520);
                ofLinks.mockImplementation(() => {
                    throw Object.assign(new Error("denied"), { code: "EACCES" });
                });
                expect(userFileChangedBy()).toBeUndefined();
            } finally {
                ofFile.mockRestore();
                ofLinks.mockRestore();
            }
        } finally {
            rmSync(home, { recursive: true });
        }
    });

    test("user config lives under $XDG_CONFIG_HOME/eidnara when the value is absolute", () => {
        process.env.XDG_CONFIG_HOME = "/xdg";
        expect(eidnaraUserConfigBasePath()).toBe(join("/xdg", "eidnara", "eidnara"));
        process.env.XDG_CONFIG_HOME = "/xdg/";
        expect(eidnaraUserConfigBasePath()).toBe("/xdg/eidnara/eidnara");
        expect(resolveEidnaraUserConfigPath()).toBe(join("/xdg", "eidnara", "eidnara.jsonc"));
    });

    test("a relative or empty XDG_CONFIG_HOME falls back to ~/.config", () => {
        for (const value of ["relative/config", ""]) {
            process.env.XDG_CONFIG_HOME = value;
            expect(eidnaraUserConfigBasePath()).toBe(
                join("/home/user", ".config", "eidnara", "eidnara"),
            );
        }
    });

    test("an unset, empty, or relative HOME yields no user tier instead of a passwd or CWD-relative home", () => {
        for (const home of [undefined, "", "relative/home"]) {
            if (home === undefined) delete process.env.HOME;
            else process.env.HOME = home;
            expect([home, eidnaraUserConfigBasePath()]).toEqual([home, undefined]);
            expect([home, resolveEidnaraUserConfigPath()]).toEqual([home, undefined]);
        }
    });

    test("an absolute XDG_CONFIG_HOME still wins over a relative HOME", () => {
        process.env.XDG_CONFIG_HOME = "/xdg";
        process.env.HOME = "relative/home";
        expect(eidnaraUserConfigBasePath()).toBe(join("/xdg", "eidnara", "eidnara"));
    });

    test("project config lives under <root>/.eidnara", () => {
        expect(eidnaraProjectConfigBasePath("/work/proj")).toBe(
            join("/work/proj", ".eidnara", "eidnara"),
        );
        expect(resolveEidnaraProjectConfigPath("/work/proj")).toBe(
            join("/work/proj", ".eidnara", "eidnara.jsonc"),
        );
    });

    test("resolves to an existing eidnara.json when no eidnara.jsonc exists", () => {
        const xdg = mkdtempSync(join(tmpdir(), "eidnara-config-paths-"));
        try {
            process.env.XDG_CONFIG_HOME = xdg;
            mkdirSync(join(xdg, "eidnara"), { recursive: true });
            writeFileSync(join(xdg, "eidnara", "eidnara.json"), "{}");
            expect(resolveEidnaraUserConfigPath()).toBe(join(xdg, "eidnara", "eidnara.json"));

            writeFileSync(join(xdg, "eidnara", "eidnara.jsonc"), "{}");
            expect(resolveEidnaraUserConfigPath()).toBe(join(xdg, "eidnara", "eidnara.jsonc"));
        } finally {
            rmSync(xdg, { recursive: true, force: true });
        }
    });
});
