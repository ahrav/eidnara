import { describe, expect, it } from "bun:test";
import { schemaLine, schemaUrl } from "./schema-url";

const MAIN = "https://raw.githubusercontent.com/ahrav/eidnara/main/assets/eidnara.schema.json";
const RELEASE =
    "https://raw.githubusercontent.com/ahrav/eidnara/eidnara-2026.12.29/assets/eidnara.schema.json";
const OLDER =
    "https://raw.githubusercontent.com/ahrav/eidnara/eidnara-2026.12.28.4/assets/eidnara.schema.json";

describe("schemaUrl", () => {
    it("names the schema at a release's tag for a build made from it", () => {
        expect(schemaUrl("eidnara-2026.12.29")).toBe(RELEASE);
        expect(schemaUrl("eidnara-2026.12.28.4")).toBe(OLDER);
    });

    // A ref that is no release tag must not reach the address: `git describe` can print a
    // commit's distance behind a tag, and the repository has tags of other kinds.
    it.each([
        undefined,
        "",
        "main",
        "HEAD",
        "contract-release-1",
        "eidnara-2026.12.29-3-gabc1234",
        "eidnara-2026.12.29/../../x",
    ])("names the schema on main for the ref %p", (ref) => {
        expect(schemaUrl(ref)).toBe(MAIN);
    });
});

describe("schemaLine", () => {
    it("gives a file without the line this build's address", () => {
        expect(schemaLine(undefined, "eidnara-2026.12.29")).toBe(RELEASE);
        expect(schemaLine("", undefined)).toBe(MAIN);
    });

    // The update: the file was written by another build, whose address is not this build's.
    it("moves a line that another build wrote to this build's address", () => {
        expect(schemaLine(MAIN, "eidnara-2026.12.29")).toBe(RELEASE);
        expect(schemaLine(OLDER, "eidnara-2026.12.29")).toBe(RELEASE);
        expect(schemaLine(RELEASE, undefined)).toBe(MAIN);
    });

    it("leaves this build's own address and a user's own value as they are", () => {
        expect(schemaLine(RELEASE, "eidnara-2026.12.29")).toBeUndefined();
        expect(
            schemaLine("https://example.test/eidnara.schema.json", "eidnara-2026.12.29"),
        ).toBeUndefined();
        expect(schemaLine("./eidnara.schema.json", undefined)).toBeUndefined();
        expect(schemaLine(7, undefined)).toBeUndefined();
    });
});
