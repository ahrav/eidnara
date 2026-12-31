import { expect, it } from "bun:test";

import {
    misreadNoes,
    misreadRefusals,
    misreadWithoutAnOwner,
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

// Rejects a refusal that withdraws the folds or stops the start.
it("a_refused_file_of_such_a_root_takes_no_fold_authority", () => {
    expect(misreadRefusals(load)).toEqual([]);
});
