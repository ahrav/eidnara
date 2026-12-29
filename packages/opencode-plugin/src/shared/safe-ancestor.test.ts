import { describe, expect, test } from "bun:test";
import vectors from "../../../../crates/host-runtime/tests/fixtures/ancestor-vectors.json";
import { isHeldStrictly, othersCanRename } from "./safe-ancestor";

describe("a directory on the way to the store", () => {
    for (const row of vectors.rows) {
        test(`${row.name} is ${row.safe ? "safe" : "refused"}`, () => {
            const owned = row.owner === row.uid || row.owner === 0;
            const directory = { mode: Number.parseInt(row.mode, 8), gid: row.group };
            expect(owned && !othersCanRename(directory, row, row.strict)).toBe(row.safe);
        });
    }

    test("is held strictly at the root, in a relative path and from the first managed name down", () => {
        for (const dir of ["/srv", "/srv/eidnara-data/run"])
            expect([dir, isHeldStrictly(dir)]).toEqual([dir, false]);
        // A second such name below makes nothing above it milder.
        for (const dir of [
            "/",
            "/srv/eidnara",
            "/srv/eidnara/other",
            "/srv/eidnara/other/eidnara/run",
            "/srv/.eidnara-coordination",
            "share",
            "home/u/.local/share",
        ])
            expect([dir, isHeldStrictly(dir)]).toEqual([dir, true]);
    });
});
