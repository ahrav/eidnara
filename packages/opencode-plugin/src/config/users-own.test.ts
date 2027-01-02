import { describe, expect, it, spyOn } from "bun:test";
import * as fs from "node:fs";
import { mkdirSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";

import { folderFileSaysNo } from "../hooks/context/session-directory";
import { captureNoStands, memoryAutoCaptureEnabled } from "../shared/memory-capture";
import vectors from "./__fixtures__/users-own-vectors.json";
import {
    foldsBeside,
    misreadLinks,
    misreadNoes,
    misreadPair,
    misreadRefusals,
    misreadUnseen,
    misreadWithoutAnOwner,
    OPEN_ROOT,
    OWN,
    placeOfTheLook,
    readsOfReplacedFile,
    readsOfUnreadPair,
    readsOfVanishedFile,
    UNREAD_PAIR,
    withProject,
} from "./__tests__/users-own";
import {
    loadPluginConfigDetailed,
    loadProjectTierAdmission,
    loadSessionAdmission,
    loadSessionConfigDetailed,
} from "./index";
import { isOfAnother, isUsersAlone } from "./project-security";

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
        const text = '{ "memory": { "auto_capture": false }, "temporal_awareness": false }';
        withProject(OWN, text, (root) => {
            const stat = fs.statSync;
            const unread = spyOn(fs, "statSync").mockImplementation(((path, options) => {
                if (path === root) throw new Error("EACCES");
                return stat(path, options as undefined);
            }) as typeof fs.statSync);
            try {
                const { temporal_awareness, memory } = load(root).config;
                expect([temporal_awareness, memory.auto_capture]).toEqual([true, false]);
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

    // The root is spelled through a link: the loader folds the spelling to `base`'s own project, and the link leads to another
    // directory above. Rejects a look at the root as it is spelled, by which the modes of that other one decide.
    it("the look judges the root of the file that is read", () => {
        const text = '{ "memory": { "auto_promote": false }, "temporal_awareness": false }';
        for (const [mode, other, counts] of [
            [0o777, 0o755, false],
            [0o755, 0o777, true],
        ] as const)
            withProject([mode, 0o755, 0o644], text, (root) => {
                const elsewhere = join(dirname(root), "elsewhere");
                mkdirSync(join(elsewhere, "below"), { recursive: true });
                mkdirSync(join(elsewhere, "project"));
                fs.chmodSync(join(elsewhere, "project"), other);
                fs.symlinkSync(join(elsewhere, "below"), join(dirname(root), "link"));
                const { config, warnings } = load(`${dirname(root)}/link/../project`);
                expect(config.temporal_awareness).toBe(!counts);
                expect(config.memory.auto_promote).toBe(false);
                const named = warnings.filter((line) =>
                    line.includes(`off: ${root}, its .eidnara`),
                );
                expect(named).toHaveLength(counts ? 0 : 1);
            });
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

    // Rejects a line that names five keys as if they were all.
    it("the one warning counts the unknown keys that it does not name", () => {
        withProject(
            OPEN_ROOT,
            '{ "a": 1, "b": 1, "c": 1, "d": 1, "e": 1, "f": 1, "g": 1 }',
            (root) => {
                const [line] = load(root).warnings;
                expect(line).toEndWith(
                    'Eidnara does not know "a", "b", "c", "d", "e" and 2 more in it.',
                );
            },
        );
    });

    // The user's own `eidnara.jsonc` cannot be read, and the `eidnara.json` beside it is open to others. Rejects a start that
    // stops over a key of the second, and a refusal that the first loses over it.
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
        // Setup reads the admission alone.
        const read = (root: string) => ({
            ...load(root),
            admission: loadProjectTierAdmission(root),
        });
        expect(readsOfUnreadPair(read)).toEqual(UNREAD_PAIR);
    });

    // Rejects a loader that drops the line on an `eidnara.json` which is not read where others can write it.
    it("the line on an eidnara.json beside the file stands whoever can write the two", () => {
        expect(misreadPair(load)).toEqual([]);
    });

    // Rejects a look by which a root that others can write takes the refusal away.
    it("a file that cannot be read is refused below any root", () => {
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

    // Rejects an admission that the look at the project's file gives back whole.
    it("the refusal of the user's own file stands beside such a file", () => {
        withProject(
            OPEN_ROOT,
            "{",
            (root, file) => {
                const { admission } = load(root);
                expect(admission.status).toBe("unresolved");
                expect(JSON.stringify(admission)).not.toContain(file);
            },
            "{",
        );
    });

    // Rejects a look that takes a directory which it cannot look at, or whose owner it cannot compare, for the user's.
    it("a root is another's where its owner is not the process's or the look at it fails", () => {
        withProject(OWN, "{}", (root) => {
            expect([isOfAnother(root), isOfAnother(join(root, "none"))]).toEqual([false, true]);
            // The loader folds this spelling to `root`, and the link leads to a directory above that is not there.
            fs.symlinkSync("/proc/self", join(root, "link"));
            expect(isOfAnother(`${root}/link/..`)).toBe(false);
            const { geteuid } = process;
            process.geteuid = () => fs.statSync(root).uid + 1;
            try {
                expect(isOfAnother(root)).toBe(true);
                process.geteuid = undefined;
                expect(isOfAnother(root)).toBe(true);
            } finally {
                process.geteuid = geteuid;
            }
        });
    });
});

/** Runs `use` with a session's directory below a checkout's root of `owner`, whose own file `place` writes. */
function withSession(
    owner: "the user" | "another" | "nobody can tell",
    rootsText: string,
    use: (sub: string, place: (text: string) => void) => void,
    modes = OWN,
): void {
    withProject(modes, rootsText, (root) => {
        const sub = join(root, "sub");
        mkdirSync(join(root, ".git"));
        mkdirSync(join(sub, ".eidnara"), { recursive: true });
        const place = (text: string) => {
            const file = join(sub, ".eidnara", "eidnara.jsonc");
            writeFileSync(file, text);
            fs.chmodSync(file, 0o644);
        };
        for (const directory of [sub, join(sub, ".eidnara")]) fs.chmodSync(directory, 0o755);
        const stat = fs.statSync;
        const owned = spyOn(fs, "statSync").mockImplementation(((path, options) => {
            if (path === root && owner === "nobody can tell") throw new Error("ENOENT");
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
        for (const [owner, modes, shouldOffer] of [
            ["another", OWN, [true, false, false, false, false]],
            ["nobody can tell", OWN, [true, false, false, false, false]],
            ["the user", OWN, [true, true, true, true, true]],
            ["the user", OPEN_ROOT, [true, true, true, true, true]],
        ] as const)
            withSession(
                owner,
                "{}",
                (sub, place) => {
                    const offers = [
                        "{}",
                        '{ "memory": { "enabled": false } }',
                        '{ "memory": { "auto_promote": false } }',
                        '{ "memory": { "auto_capture": false } }',
                        "{",
                    ].map((text) => {
                        place(text);
                        const { config } = loadSessionConfigDetailed(sub);
                        const offers = memoryAutoCaptureEnabled(config);
                        expect(captureNoStands(config, sub, sub)).toBe(!offers);
                        return offers;
                    });
                    expect({ owner, modes, offers }).toEqual({
                        owner,
                        modes,
                        offers: [...shouldOffer],
                    });
                },
                modes,
            );
    });

    // A session below the same root is asked about from another folder than the one that the server started in. Rejects a
    // second look at the first folder's file.
    it("the second look at capture reads the file of the folder that the session is in", () => {
        withSession("another", "{}", (sub, place) => {
            place('{ "memory": { "auto_capture": false } }');
            const { config } = loadSessionConfigDetailed(sub);
            const sibling = join(dirname(sub), "sibling");
            mkdirSync(join(sibling, ".eidnara"), { recursive: true });
            place("{}");
            expect(captureNoStands(config, sub, sibling)).toBe(false);
            for (const text of ['{ "memory": { "auto_capture": false } }', "{"]) {
                writeFileSync(join(sibling, ".eidnara", "eidnara.jsonc"), text);
                expect(captureNoStands(config, sub, sibling)).toBe(true);
            }
        });
    });

    // Rejects a loader that takes a wrong form for a `false` which somebody wrote, and lifts it without a new start.
    it("a capture switch in a wrong form holds until a new start, also beside a written no", () => {
        const [no, misread] = [
            '{ "memory": { "auto_capture": false } }',
            '{ "memory": { "auto_capture": "off" } }',
        ];
        for (const [atRoot, own, shouldHold] of [
            [no, no, false],
            [misread, no, true],
            [no, misread, true],
            [misread, "{}", true],
            ['{ "memory.auto_capture": "off" }', "{}", true],
            ['{ "memory.auto_capture": false }', "{}", false],
        ] as const)
            withSession("another", atRoot, (sub, place) => {
                place(own);
                const { config } = loadSessionConfigDetailed(sub);
                expect(memoryAutoCaptureEnabled(config)).toBe(false);
                place("{}");
                writeFileSync(join(dirname(sub), ".eidnara", "eidnara.jsonc"), "{}");
                expect({ atRoot, own, holds: captureNoStands(config, sub, sub) }).toEqual({
                    atRoot,
                    own,
                    holds: shouldHold,
                });
            });
    });

    // The word of the folder's file keeps more of the older text whole, as the root's does. Rejects a list of the memory
    // switches alone, and a length of the folder's that lowers the root's.
    it("the folder's word against the shortening of older text counts below another account's root", () => {
        const veto = (word: string) => `{ "terse_text_compression": { ${word} } }`;
        for (const [atRoot, own, reads, isLower = false] of [
            ["{}", veto('"enabled": false'), { enabled: false, min_chars: 900 }],
            [
                veto('"min_chars": 1500'),
                veto('"min_chars": 1200'),
                { enabled: true, min_chars: 1500 },
                true,
            ],
            [
                veto('"min_chars": 1200'),
                veto('"min_chars": 1500'),
                { enabled: true, min_chars: 1500 },
            ],
            [
                "{}",
                veto('"enabled": true, "min_chars": 600'),
                { enabled: true, min_chars: 900 },
                true,
            ],
        ] as const)
            withSession("another", atRoot, (sub, place) => {
                place(own);
                const user = join(
                    process.env.XDG_CONFIG_HOME as string,
                    "eidnara",
                    "eidnara.jsonc",
                );
                writeFileSync(user, veto('"enabled": true, "min_chars": 900'));
                const { terse_text_compression, configWarnings } =
                    loadSessionConfigDetailed(sub).config;
                const isTold = configWarnings
                    ?.join("\n")
                    .includes("ignoring /terse_text_compression/min");
                expect({ own, isTold }).toEqual({ own, isTold: isLower });
                expect({ atRoot, own, ...terse_text_compression }).toEqual({
                    atRoot,
                    own,
                    ...reads,
                });
            });
    });

    // Rejects a start beside a key of a file that only the user can write, and a warning that leaves out the key of one
    // that others can write as well.
    it("an unknown key of the folder's file below another account's root stops the start, or is named", () => {
        withSession("another", "{}", (sub, place) => {
            place('{ "no_such_key": 1 }');
            expect(() => loadSessionConfigDetailed(sub)).toThrow("no_such_key");
            fs.chmodSync(sub, 0o777);
            const { config, admission } = loadSessionConfigDetailed(sub);
            expect(admission.status).toBe("admitted");
            expect(config.memory.enabled).toBe(true);
            expect(config.configWarnings?.join("\n")).toContain(
                'Eidnara does not know "no_such_key"',
            );
        });
    });

    // The session's folder is the user's alone, and its `.eidnara` is a link to that of a root which others can write. Rejects
    // a start that asks for the root's verdict alone, where the later look and the daemon's route for the folder refuse.
    it("the start and the later look agree on a file that the root and the folder share", () => {
        withSession(
            "the user",
            "{",
            (sub) => {
                fs.rmSync(join(sub, ".eidnara"), { recursive: true });
                fs.symlinkSync(join(dirname(sub), ".eidnara"), join(sub, ".eidnara"));
                const started = loadSessionConfigDetailed(sub);
                expect(started.admission.status).toBe("unresolved");
                expect(started.admission).toEqual(loadSessionAdmission(sub));
                expect(started.config.compaction).toMatchObject({ enabled: false, edits: false });
                expect(started.config.configWarnings?.[0]).toContain("configuration unresolved");
            },
            OPEN_ROOT,
        );
    });

    // Rejects a second read of the one file, which a save between the two makes another one.
    it("a session at the checkout's root goes by one read of its file", () => {
        withSession("the user", "{}", (sub) => {
            const root = dirname(sub);
            const opens = spyOn(fs, "openSync");
            try {
                loadSessionConfigDetailed(root);
                const file = join(root, ".eidnara", "eidnara.jsonc");
                expect(opens.mock.calls.filter(([path]) => path === file)).toHaveLength(1);
            } finally {
                opens.mockRestore();
            }
        });
    });

    // Rejects a session's own file that turns a switch on, one whose no takes the place of the root's, and a load that tells
    // of a recovery where the file says no.
    it("the noes of the file at another account's root and of the session's own hold together", () => {
        withSession("another", '{ "memory": { "auto_promote": false } }', (sub, place) => {
            place('{ "memory": { "auto_capture": false, "auto_search": { "enabled": true } } }');
            const user = join(process.env.XDG_CONFIG_HOME as string, "eidnara", "eidnara.jsonc");
            writeFileSync(user, '{ "memory": { "auto_search": { "enabled": false } } }');
            const { memory, configWarnings } = loadSessionConfigDetailed(sub).config;
            expect(configWarnings?.join("\n")).not.toContain("Config recovery");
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
    it("a folder that others can write counts as one of its own where its file says no in any form", () => {
        withSession("the user", "{}", (sub, place) => {
            fs.chmodSync(sub, 0o777);
            const says = [
                '{ "memory.enabled": false }',
                '{ "memory": { "auto_capture": "off" } }',
                '{ "memory": "off" }',
                '{ "enabled": 0 }',
                '{ "enabled": null }',
                '{ "enabled": true }',
                '{ "memory": { "auto_promote": false } }',
                '{ "temporal_awareness": false }',
                '{ "future_ui_option": false }',
            ].map((text) => {
                place(text);
                return folderFileSaysNo(sub);
            });
            expect(says).toEqual([true, true, true, true, true, false, false, false, false]);
            // The daemon reads neither of the two, and decides on the folder's route what then holds.
            const file = join(sub, ".eidnara", "eidnara.jsonc");
            writeFileSync(file, Buffer.from([0x7b, 0x22, 0xff, 0x22, 0x3a, 0x31, 0x7d]));
            expect(folderFileSaysNo(sub)).toBe(true);
            writeFileSync(join(sub, "target.jsonc"), "{}");
            fs.rmSync(file);
            fs.symlinkSync(join(sub, "target.jsonc"), file);
            expect(folderFileSaysNo(sub)).toBe(true);
            fs.rmSync(file);
            // In a file of hers alone a key that no schema holds can be a misspelled no.
            fs.chmodSync(sub, 0o755);
            place('{ "future_ui_option": false }');
            expect(folderFileSaysNo(sub)).toBe(true);
        });
    });
});
