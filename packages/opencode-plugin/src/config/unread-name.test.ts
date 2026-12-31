import { afterEach, describe, expect, it } from "bun:test";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

import { isNameWarning, unreadNameWarnings } from "./unread-name";

const NAMED = '{\n  "principal": "mirel"\n}';
const made: string[] = [];

/** A home with a user file under a configuration home of its own, and what else `files` puts below the home. */
function home(files: Record<string, string>): {
    read: string;
    env: NodeJS.ProcessEnv;
    root: string;
} {
    const root = mkdtempSync(join(tmpdir(), "unread-name-"));
    made.push(root);
    for (const [path, text] of Object.entries({ "xdg/eidnara/eidnara.jsonc": "{}", ...files })) {
        mkdirSync(join(root, path, ".."), { recursive: true });
        writeFileSync(join(root, path), text);
    }
    return {
        root,
        read: join(root, "xdg/eidnara/eidnara.jsonc"),
        env: { HOME: root, XDG_CONFIG_HOME: join(root, "xdg") },
    };
}

afterEach(() => {
    for (const root of made.splice(0)) rmSync(root, { recursive: true, force: true });
});

describe("unreadNameWarnings", () => {
    it("names the eidnara.json beside the eidnara.jsonc that is read, where it writes a principal", () => {
        const { read, env, root } = home({ "xdg/eidnara/eidnara.json": NAMED });
        const warnings = unreadNameWarnings(read, env);
        expect(warnings).toHaveLength(1);
        expect(warnings[0]).toContain(join(root, "xdg/eidnara/eidnara.json writes"));
        expect(warnings[0]).toContain(`Eidnara goes by ${read}`);
        expect(warnings[0]).toContain("stored as the project's");
    });

    it("names the file under $HOME/.config where XDG_CONFIG_HOME names another home", () => {
        const { read, env, root } = home({ ".config/eidnara/eidnara.jsonc": NAMED });
        expect(unreadNameWarnings(read, env)).toEqual([
            expect.stringContaining(join(root, ".config/eidnara/eidnara.jsonc writes")),
        ]);
        // Where no user file was found at all, the file is named as well.
        expect(unreadNameWarnings(undefined, env)).toEqual([
            expect.stringContaining("Eidnara found no user file where it looks"),
        ]);
    });

    it("says nothing of a file that writes no principal, or writes it in a comment", () => {
        const { read, env } = home({
            "xdg/eidnara/eidnara.json": '{ "memory": { "enabled": true } }',
            ".config/eidnara/eidnara.jsonc": '{\n  // "principal": "mirel",\n}',
        });
        expect(unreadNameWarnings(read, env)).toEqual([]);
    });

    it("says nothing of the file that is read, where XDG_CONFIG_HOME is $HOME/.config", () => {
        const { root } = home({ ".config/eidnara/eidnara.jsonc": NAMED });
        const read = join(root, ".config/eidnara/eidnara.jsonc");
        const env = { HOME: root, XDG_CONFIG_HOME: join(root, ".config") };
        expect(unreadNameWarnings(read, env)).toEqual([]);
        expect(unreadNameWarnings(read, { HOME: root })).toEqual([]);
    });
});

describe("isNameWarning", () => {
    it("takes the two warnings on a name and no other", () => {
        const { read, env } = home({ "xdg/eidnara/eidnara.json": NAMED });
        expect(unreadNameWarnings(read, env).every(isNameWarning)).toBe(true);
        expect(
            isNameWarning(
                "[project config] Ignoring principal from project config (security: a repository must not say whose sessions these are; only user-level config may name a person).",
            ),
        ).toBe(true);
        expect(
            isNameWarning("[project config] Ignoring allow_home_project from project config"),
        ).toBe(false);
    });
});
