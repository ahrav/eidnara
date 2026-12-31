import { describe, expect, it } from "bun:test";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";

import { captureNoStands, memoryAutoCaptureEnabled } from "../shared/memory-capture";
import vectors from "./__fixtures__/users-own-vectors.json";
import {
    lookOf,
    misreadNoes,
    misreadRefusals,
    misreadWithoutAnOwner,
    OPEN_ROOT,
    OWN,
    withProject,
} from "./__tests__/users-own";
import {
    loadPluginConfigDetailed,
    loadProjectTierAdmission,
    loadSessionAdmission,
    loadSessionConfigDetailed,
} from "./index";
import { isUsersAlone } from "./project-security";

const load = (root: string) => {
    const { config, admission } = loadPluginConfigDetailed(root);
    return { config, admission, warnings: config.configWarnings ?? [] };
};

describe("a project's file that is not the user's alone", () => {
    // Rejects a rule that keeps the exception for a sticky directory, or takes what root owns for the user's.
    it("the rule reads every case of the shared fixture", () => {
        const misread = vectors.rows.filter(({ mode, owner, group, uid, gid, own }) => {
            const entry = { mode: Number.parseInt(mode, 8), uid: owner, gid: group };
            return isUsersAlone(entry, { uid, gid }) !== own;
        });
        expect(misread).toEqual([]);
    });

    // Rejects a loader that skips such a file whole, a look at the root alone, a list of three switches, and a loader by
    // which such a file turns a switch on.
    it("a_file_not_the_users_alone_keeps_only_its_no", () => {
        expect(misreadNoes(load)).toEqual([]);
    });

    // Rejects a look that passes where the process has no user id.
    it("an_owner_that_cannot_be_read_keeps_only_the_files_no", () => {
        expect(misreadWithoutAnOwner(load)).toEqual([]);
    });

    // Rejects a refusal that withdraws the folds or stops the start, at the load or where setup reads the admission alone.
    it("a_refused_file_of_such_a_root_takes_no_fold_authority", () => {
        expect(misreadRefusals(load)).toEqual([]);
        for (const text of ["{", '{ "no_such_key": 1 }'])
            withProject(OPEN_ROOT, text, (root) => {
                const admissions = [loadProjectTierAdmission(root), loadSessionAdmission(root)];
                const admitted = { status: "admitted" } as const;
                expect({ text, admissions }).toEqual({ text, admissions: [admitted, admitted] });
            });
    });
});

// Rejects a document that leaves the root out, or a word of the list that the loaders keep.
it("the README says under which root a project's file counts, and what counts of it elsewhere", () => {
    const readme = readFileSync(join(import.meta.dir, "../../../../README.md"), "utf8");
    expect(readme.split("\n## Configuration\n")[1]?.replace(/\s+/g, " ")).toContain(
        "A project's file sets them only where you own the project's root, its `.eidnara` directory and the file and no other account can write them; anywhere else it can only turn `memory.enabled`, `memory.auto_promote`, `memory.auto_capture` and `memory.auto_search.enabled`, and the review (`memory_reviewer.enabled`), off.",
    );
});

/** Runs `use` with a session's directory below such a checkout's root, whose own file `place` writes. */
function withSession(
    modes: Parameters<typeof withProject>[0],
    rootsText: string,
    use: (sub: string, place: (text: string) => void, root: string, rootsFile: string) => void,
): void {
    withProject(modes, rootsText, (root, rootsFile) => {
        const sub = join(root, "sub");
        mkdirSync(join(root, ".git"));
        mkdirSync(join(sub, ".eidnara"), { recursive: true });
        const place = (text: string) => writeFileSync(join(sub, ".eidnara", "eidnara.jsonc"), text);
        use(sub, place, root, rootsFile);
    });
}

describe("the file of a session's own directory below a checkout's root", () => {
    // Rejects a loader that drops this file whole, one by which it turns a switch on, and a second look at the root's file
    // alone, by which capture comes on again while this file says no.
    it("a session offers nothing to capture where its own directory's file turns memory or capture off", () => {
        withSession(OWN, "{}", (sub, place) => {
            const offers = [
                "{}",
                '{ "memory": { "enabled": false } }',
                '{ "memory": { "auto_capture": false } }',
                "{",
            ].map((text) => {
                place(text);
                const { config } = loadSessionConfigDetailed(sub);
                expect(captureNoStands(config, sub, sub)).toBe(!memoryAutoCaptureEnabled(config));
                return memoryAutoCaptureEnabled(config);
            });
            expect(offers).toEqual([true, false, false, false]);
        });
    });

    // Rejects a warning on the root's file behind the four that the doctor prints: the line on the session's own file and the
    // one on the user's list of tools stand ahead of it. Rejects a session's own file that turns a switch on as well.
    it("the root's file is named in the first four warnings where the user's file and the session's own have a warning too", () => {
        withSession(
            OPEN_ROOT,
            '{ "memory": { "auto_promote": false } }',
            (sub, place, root, file) => {
                place(
                    '{ "memory": { "auto_capture": false, "auto_search": { "enabled": true } } }',
                );
                const user = join(
                    process.env.XDG_CONFIG_HOME as string,
                    "eidnara",
                    "eidnara.jsonc",
                );
                writeFileSync(
                    user,
                    '{ "memory": { "auto_search": { "enabled": false } }, "retention": { "transient_tools": 1 } }',
                );
                const { memory, configWarnings } = loadSessionConfigDetailed(sub).config;
                expect(memory).toMatchObject({
                    enabled: true,
                    auto_promote: false,
                    auto_capture: false,
                    auto_search: { enabled: false },
                });
                expect(configWarnings?.slice(0, 4)).toContain(lookOf(root, file));
            },
        );
    });
});
