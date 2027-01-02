import { describe, expect, it, spyOn } from "bun:test";
import * as fs from "node:fs";
import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";

import { folderFileSaysNo } from "../hooks/context/session-directory";
import { captureNoStands, memoryAutoCaptureEnabled } from "../shared/memory-capture";
import vectors from "./__fixtures__/users-own-vectors.json";
import {
    misreadLinks,
    misreadNoes,
    misreadPair,
    misreadRefusals,
    misreadUnseen,
    misreadWithoutAnOwner,
    OPEN_ROOT,
    OWN,
    placeOfTheLook,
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

    // Rejects a look that passes where the process has no user id, or where the root cannot be looked at.
    it("an_owner_that_cannot_be_read_keeps_only_the_files_no", () => {
        expect(misreadWithoutAnOwner(load)).toEqual([]);
        withProject(OWN, '{ "temporal_awareness": false }', (root) => {
            const stat = fs.statSync;
            const unread = spyOn(fs, "statSync").mockImplementation(((path, options) => {
                if (path === root) throw new Error("EACCES");
                return stat(path, options as undefined);
            }) as typeof fs.statSync);
            try {
                expect(load(root).config.temporal_awareness).toBe(true);
            } finally {
                unread.mockRestore();
            }
            expect(load(root).config.temporal_awareness).toBe(false);
        });
    });

    // Rejects a look at a linked directory itself in place of its target, and one by which a repository's link to a file
    // that is not the user's takes the refusal away that the daemon keeps.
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

    // Rejects a warning on the project's file behind those on the user's, past the four that the doctor prints.
    it("the one warning stands ahead of all but the line on the user's tools", () => {
        expect(placeOfTheLook(load)).toBe(1);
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

/** Runs `use` with a session's directory below a checkout's root of `owner`, whose own file `place` writes. */
function withSession(
    owner: "the user" | "another",
    rootsText: string,
    use: (sub: string, place: (text: string) => void) => void,
): void {
    withProject(OWN, rootsText, (root) => {
        const sub = join(root, "sub");
        mkdirSync(join(root, ".git"));
        mkdirSync(join(sub, ".eidnara"), { recursive: true });
        const place = (text: string) => writeFileSync(join(sub, ".eidnara", "eidnara.jsonc"), text);
        const stat = fs.statSync;
        const owned = spyOn(fs, "statSync").mockImplementation(((path, options) => {
            const stats = stat(path, options as undefined);
            if (path === root && owner === "another") stats.uid += 1;
            return stats;
        }) as typeof fs.statSync);
        try {
            use(sub, place);
        } finally {
            owned.mockRestore();
        }
    });
}

describe("the file of a session's own directory below a checkout's root", () => {
    // Rejects a loader that drops this file whole below a root of another account's, where it was the project's file once, one
    // that hears it below the user's own, where the root's file decides, and a second look at the root's file alone, by
    // which capture comes on again while this file says no.
    it("a session below another account's root offers nothing to capture where its own directory's file turns memory or capture off", () => {
        for (const [owner, shouldOffer] of [
            ["another", [true, false, false, false]],
            ["the user", [true, true, true, true]],
        ] as const)
            withSession(owner, "{}", (sub, place) => {
                const offers = [
                    "{}",
                    '{ "memory": { "enabled": false } }',
                    '{ "memory": { "auto_promote": false } }',
                    "{",
                ].map((text) => {
                    place(text);
                    const { config } = loadSessionConfigDetailed(sub);
                    const offers = memoryAutoCaptureEnabled(config);
                    expect(captureNoStands(config, sub, sub)).toBe(!offers);
                    return offers;
                });
                expect({ owner, offers }).toEqual({ owner, offers: [...shouldOffer] });
            });
    });

    // Rejects a session's own file that turns a switch on, and one whose no takes the place of the root's.
    it("the noes of the file at another account's root and of the session's own hold together", () => {
        withSession("another", '{ "memory": { "auto_promote": false } }', (sub, place) => {
            place('{ "memory": { "auto_capture": false, "auto_search": { "enabled": true } } }');
            const user = join(process.env.XDG_CONFIG_HOME as string, "eidnara", "eidnara.jsonc");
            writeFileSync(user, '{ "memory": { "auto_search": { "enabled": false } } }');
            const { memory } = loadSessionConfigDetailed(sub).config;
            expect(memory).toMatchObject({
                enabled: true,
                auto_promote: false,
                auto_capture: false,
                auto_search: { enabled: false },
            });
        });
    });

    // Rejects a question to what counts of the folder's file in place of what it says. A key that no schema holds can be a
    // no, which the daemon hears on the folder's route alone, so the session went to the root with memory on.
    it("a folder that others can write counts as one of its own where its file may say no in a key that no schema holds", () => {
        withSession("the user", "{}", (sub, place) => {
            fs.chmodSync(sub, 0o777);
            const says = ['{ "memory.enabled": false }', '{ "temporal_awareness": false }'].map(
                (text) => {
                    place(text);
                    return folderFileSaysNo(sub);
                },
            );
            expect(says).toEqual([true, false]);
        });
    });
});
