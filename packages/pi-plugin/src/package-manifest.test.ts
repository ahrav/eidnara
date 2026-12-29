import { describe, expect, it } from "bun:test";
import manifest from "../package.json";

describe("package.json", () => {
    // Pi warns at each start about a package whose `dependencies` name one that Pi provides itself. The
    // build bundles `typebox`, so the installed package needs none.
    it("names no package that Pi provides among its dependencies", () => {
        const provided = Object.keys(manifest.dependencies).filter((name) =>
            /^(?:typebox|@sinclair\/typebox|@(?:earendil-works|mariozechner)\/pi-.+)$/.test(name),
        );
        expect(provided).toEqual([]);
        expect(manifest.scripts.build).not.toContain("--external typebox");
    });
});
