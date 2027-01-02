import { expect, it, spyOn } from "bun:test";
import * as fs from "node:fs";

import {
    foldsBeside,
    misreadLinks,
    misreadNoes,
    misreadPair,
    misreadRefusals,
    misreadUnseen,
    misreadWithoutAnOwner,
    placeOfTheLook,
    readsOfReplacedFile,
    readsOfUnreadPair,
    readsOfVanishedFile,
    UNREAD_PAIR,
} from "@eidnara/opencode/config/__tests__/users-own";
import { loadPiConfigDetailed } from "./index";

const load = (cwd: string) => loadPiConfigDetailed({ cwd });

// Rejects a loader that skips such a file whole, a look at the root alone, a list of three switches, and a loader by which
// such a file turns a switch on.
it("a_file_not_the_users_alone_keeps_only_its_no", () => {
    expect(misreadNoes(load)).toEqual([]);
});

// Rejects a look that passes where the process has no user id.
it("an_owner_that_cannot_be_read_keeps_only_the_files_no", () => {
    expect(misreadWithoutAnOwner(load)).toEqual([]);
});

// Rejects a look at a linked directory itself in place of its target, and one by which a repository's link to a file that is
// not the user's takes the refusal away that the daemon keeps.
it("a link counts by its target, and one in the place of the file is refused as before", () => {
    expect(misreadLinks(load)).toEqual([]);
});

// Rejects a look at the file's name behind the read, which can lead to another file by then.
it("the look judges the very file that was read", () => {
    expect(readsOfReplacedFile(load, spyOn)).toEqual([false, true]);
});

// Rejects a look at the name behind the read by which a file that was read counts as a missing one.
it("a file whose name is gone behind its open keeps its no", () => {
    expect(readsOfVanishedFile(load, spyOn)).toEqual({
        enabled: true,
        auto_capture: false,
        admission: "admitted",
    });
});

// Rejects a load that clears who folds while it admits the configuration.
it("Eidnara folds on beside a file of others' that does not parse", () => {
    expect(foldsBeside(load)).toEqual(["eidnara", "eidnara", "unresolved"]);
});

// Rejects a start that stops over a key of a file that others can write beside the user's own unread one, and a refusal
// that the first loses over it.
it("an unread file keeps its refusal beside one that others can write", () => {
    expect(readsOfUnreadPair(load)).toEqual(UNREAD_PAIR);
    // The second file is another one by now than the one that was opened. Rejects a look at its name.
    const opened = fs.fstatSync;
    const mock = spyOn(fs, "fstatSync").mockImplementation(((fd: number) => {
        const stats = opened(fd);
        if (stats.isFile()) stats.mode ^= 0o022;
        return stats;
    }) as typeof fs.fstatSync);
    try {
        expect(readsOfUnreadPair(load, 0o644)).toEqual(UNREAD_PAIR);
        expect(() => readsOfUnreadPair(load)).toThrow("no_such_key");
    } finally {
        mock.mockRestore();
    }
});

// Rejects a loader that drops the line on an `eidnara.json` which is not read where others can write it.
it("the line on an eidnara.json beside the file stands whoever can write the two", () => {
    expect(misreadPair(load)).toEqual([]);
});

// Rejects a look by which a root that others can write takes the refusal away.
it("a file that cannot be read is refused below any root", () => {
    expect(misreadUnseen(load)).toEqual([]);
});

// Rejects a warning on the project's file behind those on the user's, past the four that a doctor prints.
it("the one warning stands ahead of all but the line on the user's tools", () => {
    expect(placeOfTheLook(load)).toBe(1);
});

// Rejects a refusal that withdraws the folds or stops the start.
it("a_refused_file_of_such_a_root_takes_no_fold_authority", () => {
    expect(misreadRefusals(load)).toEqual([]);
});
