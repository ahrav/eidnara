import { afterEach, beforeEach, describe, expect, it } from "bun:test";
import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { assertUserConfigUnchanged, takeUserConfig } from "./user-config";

describe("the user's configuration as setup takes it", () => {
    let root: string;
    let path: string;

    beforeEach(() => {
        root = mkdtempSync(join(tmpdir(), "eidnara-user-config-"));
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
    ])("refuses what the writer refuses: %s", (_what, text) => {
        writeFileSync(path, text);
        expect(() => takeUserConfig(path)).toThrow("Refusing to overwrite");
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
});
