import { afterEach, beforeEach, describe, expect, it, spyOn } from "bun:test";
import {
    chmodSync,
    mkdirSync,
    mkdtempSync,
    renameSync,
    rmSync,
    symlinkSync,
    utimesSync,
    writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import {
    type AskedModelsConfig,
    activeReviewer,
    askedModels,
    namedForDaemon as namedBehind,
    namesInUserFile,
    principalInUserFile,
    userFileMark,
    userFileNow,
} from "./asked-models";
import { newNameText } from "./changed-name";
import * as regularFile from "./regular-file";

const CHAIN = { model: "anthropic/one", fallback_models: ["openai/two"] };
const reviewer = (more: AskedModelsConfig["memory_reviewer"]) => ({
    history_summarizer: CHAIN,
    memory_reviewer: { enabled: true, model: "google/big", ...more },
});

const namedForDaemon = (config: AskedModelsConfig) => namedBehind(config, userFileMark());

describe("the models that the daemon can be asked for", () => {
    let home: string;
    let file: string;
    const before = process.env.XDG_CONFIG_HOME;

    beforeEach(() => {
        home = mkdtempSync(join(tmpdir(), "eidnara-asked-"));
        mkdirSync(join(home, "eidnara"));
        file = join(home, "eidnara", "eidnara.jsonc");
        process.env.XDG_CONFIG_HOME = home;
    });
    afterEach(() => {
        if (before === undefined) delete process.env.XDG_CONFIG_HOME;
        else process.env.XDG_CONFIG_HOME = before;
        rmSync(home, { recursive: true, force: true });
    });

    it("are the chain, and those of the reading and of the reviewer where these are on", () => {
        const reading = (enabled: boolean) => ({
            history_summarizer: CHAIN,
            memory: { statement_reading: { enabled, model: " google/reader " } },
        });
        expect(askedModels({})).toEqual([]);
        expect(askedModels(reading(false))).toEqual(["anthropic/one", "openai/two"]);
        expect(askedModels(reading(true))).toEqual([
            "anthropic/one",
            "openai/two",
            "google/reader",
        ]);
        const all = { stage1_model: "google/small", classifier: "typesafe/jev" };
        expect(askedModels(reviewer(all)).slice(2)).toEqual([
            "google/big",
            "google/small",
            "typesafe/jev",
        ]);
        expect(askedModels(reviewer({ ...all, enabled: false }))).toHaveLength(2);
        // The key that turns the summarizer off ends the reading and the review as well.
        const off = {
            ...reviewer(all),
            ...reading(true),
            history_summarizer: { ...CHAIN, disable: true },
        };
        expect(askedModels(off)).toEqual([]);
        expect(activeReviewer(off)).toBeUndefined();
        expect(activeReviewer(reviewer(all))).toMatchObject(all);
        // The daemon takes the white space around the slash away, wherever the name stands, and asks that model.
        const spaced = { stage1_model: " google / small", classifier: "google/ big " };
        expect(askedModels(reviewer(spaced)).slice(3)).toEqual(["google/small", "google/big"]);
    });

    it("are not known where the daemon can ask one that nobody wrote, or goes by another user's file", () => {
        expect(namedForDaemon({ history_summarizer: CHAIN })()).toEqual([
            "anthropic/one",
            "openai/two",
        ]);
        expect(namedForDaemon({})()).toBeUndefined();
        // The reviewer derives its small model from the name of the other one.
        expect(namedForDaemon(reviewer({ enabled: true }))()).toBeUndefined();
        expect(namedForDaemon(reviewer({ enabled: true, stage1_model: "google/small" }))()).toEqual(
            ["anthropic/one", "openai/two", "google/big", "google/small"],
        );
        const host = { connection_file: "/run/eidnara.json" };
        expect(namedForDaemon({ history_summarizer: CHAIN, host })()).toBeUndefined();
    });

    it("are not known any more once the user's file is another one, by which the daemon goes at once", () => {
        const absent = namedForDaemon({ history_summarizer: CHAIN });
        writeFileSync(file, '{ "history_summarizer": { "model": "anthropic/one" } }');
        expect(absent()).toBeUndefined();
        const read = namedForDaemon({ history_summarizer: CHAIN });
        expect(read()).toHaveLength(2);
        writeFileSync(file, '{ "history_summarizer": { "model": "anthropic/other" } }');
        expect(read()).toBeUndefined();
        // A save that falls between the read of the configuration and this counts as well.
        const mark = userFileMark();
        writeFileSync(file, '{ "history_summarizer": { "model": "anthropic/one-more" } }');
        expect(namedBehind({ history_summarizer: CHAIN }, mark)()).toBeUndefined();
    });

    it("are told as the user's file has them now, by each kind of change to them and by no other", () => {
        const told = (config: object) => {
            writeFileSync(file, JSON.stringify(config));
            return namesInUserFile();
        };
        const chain = { history_summarizer: CHAIN };
        const of = (reviewer: object) =>
            told({ ...chain, memory_reviewer: { enabled: true, ...reviewer } });
        const each = [
            told(chain),
            of({}),
            of({ model: "google/a" }),
            of({ stage1_model: "google/a" }),
        ];
        expect(new Set(each).size).toBe(4);
        expect(told({ ...chain, compaction: { enabled: false } })).toBe(each[0] as string);
        const none = told({});
        writeFileSync(file, "{ no configuration");
        expect(namesInUserFile()).toBe(none);
        rmSync(file);
        expect([none, ...each]).not.toContain("");
        expect(namesInUserFile()).toBe(none);
    });

    // Rejects a name and models from a file that the start of a harness does not read, since the path to it goes up from a
    // directory that is not there, and an answer that outlives the coming or going of that directory.
    it("and the name are told for as long as the home is a path to the operating system", () => {
        writeFileSync(file, JSON.stringify({ history_summarizer: CHAIN, principal: "alice" }));
        process.env.XDG_CONFIG_HOME = `${home}/there/..`;
        for (let turn = 0; turn < 2; turn += 1) {
            expect(principalInUserFile()).toBeUndefined();
            expect(namesInUserFile()).not.toContain("anthropic/one");
            mkdirSync(join(home, "there"));
            expect(principalInUserFile()).toBe("alice");
            expect(namesInUserFile()).toContain("anthropic/one");
            rmSync(join(home, "there"), { recursive: true });
        }
    });

    // Rejects a mark that gives no file and a directory which cannot be searched for one, and so keeps a yes of before it.
    it.skipIf(process.getuid?.() === 0)(
        "are not those of no file where the directory cannot be searched",
        () => {
            expect(userFileNow().admission?.status).toBe("admitted");
            chmodSync(join(home, "eidnara"), 0);
            try {
                expect(userFileNow().admission?.status).toBe("unresolved");
            } finally {
                chmodSync(join(home, "eidnara"), 0o755);
            }
        },
    );

    // Rejects a mark that gives a home which is no path, and a link to nothing, for a home with no file, and one that names
    // the path of such a link, which a log can hold.
    it("tell a home that is no path and a link that leads nowhere from no file", () => {
        const none = userFileMark();
        symlinkSync(join(home, "gone"), file);
        const nowhere = userFileMark();
        process.env.XDG_CONFIG_HOME = `${home}/gone/..`;
        expect(new Set([none, nowhere, userFileMark()]).size).toBe(3);
        expect(nowhere).not.toContain(home);
    });

    // Rejects a list that is kept for as long as the file stands where a token names the switch.
    it("show the switch that a token names now", () => {
        writeFileSync(file, '{ "memory": { "{env:EIDNARA_TEST_SWITCH}": false } }');
        for (const name of ["auto_capture", "auto_promote"]) {
            process.env.EIDNARA_TEST_SWITCH = name;
            expect(userFileNow().switchesOff?.map((it) => it.name)).toEqual([`memory.${name}`]);
        }
        delete process.env.EIDNARA_TEST_SWITCH;
    });

    // Rejects a mark of the file by its place, its time of writing and its size alone.
    it("show a switch that an edit of the same length turns off, also where the time of the file is set back", async () => {
        writeFileSync(file, '{ "enabled": true  }');
        utimesSync(file, 1, 1);
        expect(userFileNow().switchesOff).toEqual([]);
        // The times that the kernel gives a file go in steps of some milliseconds.
        await Bun.sleep(30);
        writeFileSync(file, '{ "enabled": false }');
        utimesSync(file, 1, 1);
        expect(userFileNow().switchesOff?.map(({ says }) => says)).toEqual(["`enabled: false`"]);
    });

    // Rejects a failed read that is kept for as long as the file stands, and a read at each look behind one.
    it("and the name are told again behind a read that failed", () => {
        writeFileSync(file, JSON.stringify({ history_summarizer: CHAIN, principal: "alice" }));
        const reads = spyOn(regularFile, "readRegularFileBytesSync").mockImplementation(() => {
            throw Object.assign(new Error("EMFILE"), { code: "EMFILE" });
        });
        expect(principalInUserFile()).toBeUndefined();
        expect(namesInUserFile()).not.toContain("anthropic/one");
        reads.mockRestore();
        expect(namesInUserFile()).toContain("anthropic/one");
        expect(principalInUserFile()).toBe("alice");
        const later = spyOn(regularFile, "readRegularFileBytesSync");
        expect(principalInUserFile()).toBe("alice");
        expect(later).not.toHaveBeenCalled();
        later.mockRestore();
    });

    // Rejects a read of the file at each look, one for each of the two that are told by it, one for each start of a
    // harness, and a mark that leaves out the file's time, its size or which file it is.
    it("and the name that the file holds are told by one read of each file", () => {
        const reads = spyOn(regularFile, "readRegularFileBytesSync");
        try {
            // Three saves differ from the one before in one of the three alone: "carol" is as long as "alice", no name is
            // saved at the time of "carol", and "amy" is as long as "bob", of its time, and another file in its place.
            for (const [principal, savedAt, isMovedThere] of [
                ["alice", 1_000, false],
                ["carol", 2_000, false],
                [undefined, 2_000, false],
                ["bob", 3_000, false],
                ["amy", 3_000, true],
            ] as const) {
                const saved = isMovedThere ? `${file}.saved` : file;
                writeFileSync(saved, JSON.stringify({ history_summarizer: CHAIN, principal }));
                utimesSync(saved, savedAt, savedAt);
                if (isMovedThere) renameSync(saved, file);
                reads.mockClear();
                for (let look = 0; look < 3; look += 1) {
                    expect(principalInUserFile()).toBe(principal ?? null);
                    namedForDaemon({ history_summarizer: CHAIN });
                    const text = newNameText(undefined);
                    expect(text !== undefined).toBe(principal !== undefined);
                    expect(namesInUserFile()).toContain("anthropic/one");
                }
                expect(reads.mock.calls.filter(([path]) => path === file)).toHaveLength(1);
            }
        } finally {
            reads.mockRestore();
        }
    });
});
