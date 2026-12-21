import { describe, expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";

const ROOT = join(import.meta.dir, "..");

// Reads a repository file with every run of whitespace joined to one space, so a claim
// matches whatever line breaks the prose wraps it in.
function prose(path: string): string {
    return readFileSync(join(ROOT, path), "utf8").replace(/\s+/g, " ");
}

// The README's Search bullet, from its label to the start of the next bullet.
function searchBullet(): string {
    const readme = prose("README.md");
    const start = readme.indexOf("- **Search.**");
    if (start < 0) throw new Error("README.md has no Search bullet");
    const end = readme.indexOf(" - **", start);
    return end < 0 ? readme.slice(start) : readme.slice(start, end);
}

// The wire contract keeps the named-file records out of the search projection, so
// `eidnara_search` ranks none of them, while the README counts the documents a user named
// as part of project memory. The Search bullet must not promise search over them.
describe("README search claim", () => {
    test("the wire contract keeps named-file records out of search", () => {
        expect(prose("docs/host-wire-protocol.md")).toContain(
            "The search projection publishes none of the records, so `eidnara_search` ranks none",
        );
    });

    test("the Search bullet claims no reach past the search projection", () => {
        const bullet = searchBullet();
        expect(bullet).not.toContain("every stored memory");
        expect(bullet).toContain("the list of named documents is not searchable");
    });
});
