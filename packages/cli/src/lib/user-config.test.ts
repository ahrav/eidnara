import { afterEach, beforeEach, describe, expect, it } from "bun:test";
import {
    existsSync,
    lstatSync,
    mkdirSync,
    mkdtempSync,
    readFileSync,
    realpathSync,
    rmSync,
    statSync,
    symlinkSync,
    writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { MAX_CONFIG_TIER_BYTES } from "@eidnara/opencode/config/config-paths";
import { getSharedUserConfigPath, NO_TARGET } from "./paths";
import {
    assertUserConfigUnchanged,
    oversizeOf,
    takeUserConfig,
    writeUserConfig,
} from "./user-config";

describe("the user's configuration as setup takes it", () => {
    let root: string;
    let path: string;

    beforeEach(() => {
        root = realpathSync(mkdtempSync(join(tmpdir(), "eidnara-user-config-")));
        path = join(root, "eidnara.jsonc");
    });

    afterEach(() => rmSync(root, { recursive: true, force: true }));

    it("holds the text and the document of one read, and neither for a missing file", () => {
        expect(takeUserConfig(path)).toEqual({ path, text: null, document: {} });
        const text = '{ "language": "fr" } // mine\n';
        writeFileSync(path, text);
        const taken = takeUserConfig(path);
        expect(taken.text).toBe(text);
        expect(taken.document.language).toBe("fr");
    });

    it.each([
        ["a property that stands twice", '{ "language": "fr", "language": "de" }'],
        ["a number that parsing rounds", '{ "language": 12345678901234567890 }'],
        ["text that is no JSONC", "{"],
        ["a setting behind U+2028 in a comment", '{ "a": 1 // no\u2028, "language": "de"\n}'],
    ])("refuses what the writer refuses: %s", (_what, text) => {
        writeFileSync(path, text);
        expect(() => takeUserConfig(path)).toThrow("Refusing to overwrite");
    });

    // The write makes the directory of its file. Rejects a path that keeps the `..`: no file is found behind `missing`, and once
    // that directory is made the path leads to the file, which is then written over unread.
    it("takes the file of a home with a `..` behind a directory that is not there, and does not write over it unread", () => {
        const saved = process.env.XDG_CONFIG_HOME;
        process.env.XDG_CONFIG_HOME = `${root}/missing/../cfg`;
        try {
            const file = join(root, "cfg", "eidnara", "eidnara.jsonc");
            mkdirSync(join(root, "cfg", "eidnara"), { recursive: true });
            writeFileSync(file, '{ "memory": { "enabled": false } }\n');
            const shared = getSharedUserConfigPath() ?? "";
            const taken = takeUserConfig(shared);
            expect(taken.document).toEqual({ memory: { enabled: false } });
            const next = '{ "written": true }\n';
            expect(writeUserConfig(taken, next, shared)?.target).toBe(file);
            expect(readFileSync(file, "utf8")).toBe('{ "written": true }\n');
        } finally {
            if (saved === undefined) delete process.env.XDG_CONFIG_HOME;
            else process.env.XDG_CONFIG_HOME = saved;
        }
    });

    it("refuses a link without a target, there from the start or put there since", () => {
        const taken = takeUserConfig(path);
        symlinkSync("gone", path);
        expect(() => takeUserConfig(path)).toThrow(`${path}: ${NO_TARGET}`);
        expect(() => assertUserConfigUnchanged(taken, path)).toThrow(`${path} changed`);
        expect(() => writeUserConfig(taken, "{}\n", path)).toThrow(`${path} changed`);
        expect(lstatSync(path).isSymbolicLink()).toBe(true);
    });

    it("stops where the file or its text is another one, and nowhere else", () => {
        // A replacement character that the user wrote is no byte that nobody can decode.
        const text = '{ "language": "fr" } // \u{fffd}\n';
        writeFileSync(path, text);
        const taken = takeUserConfig(path);
        const check = (now = path) => assertUserConfigUnchanged(taken, now);
        expect(() => check()).not.toThrow();
        expect(() => assertUserConfigUnchanged(taken, undefined)).toThrow(
            `no file became the user configuration in place of ${path}`,
        );

        const changed = `${path} changed while setup was running`;
        writeFileSync(
            path,
            Buffer.concat([Buffer.from('{ "language": "fr" } // '), Buffer.from([0xff, 0x0a])]),
        );
        expect(() => check()).toThrow(changed);
        writeFileSync(path, "{}");
        expect(() => check()).toThrow(changed);
        rmSync(path);
        expect(() => check()).toThrow(changed);

        writeFileSync(path, text);
        const other = join(root, "eidnara.json");
        expect(() => check(other)).toThrow(
            `${other} became the user configuration in place of ${path} while setup was running`,
        );
        expect(() => check()).not.toThrow();
    });

    it("counts the size in bytes, and takes the limit itself", () => {
        const half = "\u00e9".repeat(MAX_CONFIG_TIER_BYTES / 2);
        expect(oversizeOf(path, half)).toBeUndefined();
        expect(oversizeOf(path, `${half} `)).toContain(
            `${path} would hold ${MAX_CONFIG_TIER_BYTES + 1} bytes`,
        );
    });

    it("writes over the text that was taken alone, and not at all where nothing changes", () => {
        const text = '{ "language": "fr" }\n';
        writeFileSync(path, text);
        const taken = takeUserConfig(path);
        const { ino } = statSync(path);
        expect(writeUserConfig(taken, text, path)).toBeUndefined();
        // A write goes to a sibling that is renamed over the file.
        expect(statSync(path).ino).toBe(ino);
        expect(writeUserConfig(taken, "{}\n", path)).toEqual({
            path,
            target: path,
            before: text,
            after: "{}\n",
        });
        expect(readFileSync(path, "utf-8")).toBe("{}\n");

        const refused = `${path} changed while setup was running, so setup did not write your answers there`;
        expect(() => writeUserConfig(taken, "{}\n", path)).toThrow(refused);
        const other = join(root, "eidnara.json");
        expect(() => writeUserConfig(takeUserConfig(path), "[]", other)).toThrow(
            `${other} became the user configuration in place of ${path}`,
        );
        expect(readFileSync(path, "utf-8")).toBe("{}\n");

        rmSync(path);
        const missing = takeUserConfig(path);
        writeFileSync(path, text);
        expect(() => writeUserConfig(missing, "{}\n", path)).toThrow(refused);
        expect(readFileSync(path, "utf-8")).toBe(text);
        rmSync(path);
        expect(writeUserConfig(missing, "{}\n", path)?.before).toBeNull();
        expect(existsSync(path)).toBe(true);
    });

    it("names in its record the file that it wrote, where the link leads to another one of the same text by then", () => {
        const [first, second] = [join(root, "first"), join(root, "second")];
        for (const file of [first, second]) writeFileSync(file, "{}\n");
        symlinkSync(first, path);
        const taken = takeUserConfig(path);
        rmSync(path);
        symlinkSync(second, path);

        const next = '{ "written": true }\n';
        expect(writeUserConfig(taken, next, path)?.target).toBe(second);
        expect(readFileSync(first, "utf-8")).toBe("{}\n");
        expect(readFileSync(second, "utf-8")).toBe(next);
    });
});
