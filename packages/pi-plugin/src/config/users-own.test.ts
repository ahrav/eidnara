import { expect, it } from "bun:test";

import {
    misreadLinks,
    misreadNoes,
    misreadPair,
    misreadRefusals,
    misreadUnseen,
    misreadWithoutAnOwner,
    placeOfTheLook,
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

// Rejects a loader that says beside the one warning that an `eidnara.json` is not read.
it("the one warning stands in place of the line on an eidnara.json beside the file", () => {
    expect(misreadPair(load)).toEqual([]);
});

// Rejects a look by which that is a "no" below the user's own root, and one that passes for it below another.
it("a file that cannot be looked at is refused below the user's own root alone", () => {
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
