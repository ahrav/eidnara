import { afterEach, beforeEach, describe, expect, it, mock } from "bun:test";
import {
    existsSync,
    mkdirSync,
    mkdtempSync,
    readdirSync,
    rmSync,
    statSync,
    writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { leaveLink } from "../testing/linked-directory";
import { getEidnaraStorageDir } from "./data-path";
import { _resetHarnessForTesting, setHarness } from "./harness";
import { summarizerOffNotice, tellSummarizerOff } from "./summarizer-off-notice";

const originalDataHome = process.env.XDG_DATA_HOME;
const model = "anthropic/claude-haiku-4-5";
let root = "";

beforeEach(() => {
    _resetHarnessForTesting();
    root = mkdtempSync(join(tmpdir(), "summarizer-off-"));
    process.env.XDG_DATA_HOME = join(root, "data");
});

afterEach(() => {
    _resetHarnessForTesting();
    if (originalDataHome === undefined) delete process.env.XDG_DATA_HOME;
    else process.env.XDG_DATA_HOME = originalDataHome;
    rmSync(root, { recursive: true, force: true });
});

const noticeFile = (harness: string) =>
    join(getEidnaraStorageDir(), "notices", `summarizer-off-${harness}`);

const WAY_OUT =
    "To have the summarizer back, take `history_summarizer.disable` out of your eidnara.jsonc and restart OpenCode. " +
    "Earlier releases ignored it. Now Eidnara summarizes no session and takes no memory from new messages.";
const COMPACTION =
    "Setup can have turned OpenCode's own compaction off: run `eidnara setup --harness opencode` and answer `Keep the " +
    "existing summarizer`, or type /compact in a long session.";
const WAITS =
    "What you say still waits and is read once you take the key out; it can be dropped after seven days, or 30 where nobody " +
    "works. To keep none of it, set memory.auto_capture to false.";
const LOGGED_WAITS =
    "What you say still waits and is read once you take the key out; a message can be dropped once it has waited more than seven days and you have worked in its project with its harness for an hour, and once it has waited more than 30 days in any case. To keep none of it, set memory.auto_capture to false.";

describe("the notice of a summarizer that the user's file turns off", () => {
    it("says what the key ends, and what compacts then", () => {
        const history_summarizer = { model, disable: true };
        expect(summarizerOffNotice({ history_summarizer })).toEqual({
            shown: `${WAY_OUT} ${WAITS} Eidnara's log has the rest.`,
            whole: `${WAY_OUT} ${COMPACTION} ${LOGGED_WAITS}`,
        });
        setHarness("pi");
        const inPi = summarizerOffNotice({ history_summarizer });
        expect(inPi?.shown).toContain(WAITS);
        expect(inPi?.whole).toContain(
            `Pi compacts by itself unless you turned that off in its own settings. ${LOGGED_WAITS}`,
        );
        expect(inPi?.whole).toStartWith(
            "To have the summarizer back, take `history_summarizer.disable` out of your eidnara.jsonc and restart Pi. ",
        );
    });

    it("names what was on alone, and says nothing where the key ends nothing", () => {
        const history_summarizer = { model, disable: true };
        const off = (config: Parameters<typeof summarizerOffNotice>[0]) =>
            summarizerOffNotice({ history_summarizer, ...config })?.shown.match(
                /Now Eidnara ([^.]*)\./,
            )?.[1];
        expect(off({ memory: { auto_capture: false } })).toBe("summarizes no session");
        expect(
            summarizerOffNotice({ history_summarizer, memory: { auto_capture: false } })?.whole,
        ).not.toContain("still waits");
        expect(off({ compaction: { enabled: false } })).toBe("takes no memory from new messages");
        const memory_reviewer = { enabled: true, model: "google/r" };
        expect(off({ memory_reviewer })).toBe(
            "summarizes no session, takes no memory from new messages and reviews no memory",
        );
        const without = { memory_reviewer, history_summarizer: { disable: true } };
        expect(off(without)).toBe("reviews no memory");
        expect(summarizerOffNotice(without)?.shown).toContain(
            WAITS.replace("key out;", "key out and name a summarizer model;"),
        );
        const alone =
            "To have the review alone, take the summarizer's models out in place of the key.";
        const all = summarizerOffNotice({ history_summarizer, memory_reviewer });
        expect(all?.whole).toEndWith(alone);
        expect(all?.shown).not.toContain(alone);
        expect(all?.shown).toContain(WAITS);
        const byChain = { history_summarizer, memory_reviewer: { enabled: true } };
        expect(summarizerOffNotice(byChain)?.whole).not.toContain(alone);
        for (const config of [
            { memory_reviewer: { enabled: true }, history_summarizer: { disable: true } },
            { memory: { auto_capture: false }, compaction: { enabled: false } },
            { enabled: false },
            { history_summarizer: { model } },
            { history_summarizer: { model, disable: false } },
            { history_summarizer: { disable: true } },
            { history_summarizer: undefined },
        ])
            expect([config, summarizerOffNotice({ history_summarizer, ...config })]).toEqual([
                config,
                undefined,
            ]);
    });

    it("is told once for a harness, and only one that was shown counts", () => {
        const taken = mock((_notice: string) => true);
        const refused = mock((_notice: string) => false);
        tellSummarizerOff(undefined, taken);
        tellSummarizerOff("off", refused);
        expect(existsSync(noticeFile("opencode"))).toBe(false);
        tellSummarizerOff("off", taken);
        tellSummarizerOff("off", taken);
        expect(refused.mock.calls).toEqual([["off"]]);
        expect(taken.mock.calls).toEqual([["off"]]);
        expect(existsSync(noticeFile("opencode"))).toBe(true);

        setHarness("pi");
        tellSummarizerOff("off", taken);
        expect(taken).toHaveBeenCalledTimes(2);
    });

    it("finds and leaves no mark behind a link in the place of the folder, and tells once in a process", () => {
        const moved = join(root, "disk");
        leaveLink(join(getEidnaraStorageDir(), "notices"), moved);
        writeFileSync(join(moved, "summarizer-off-opencode"), "");
        expect(tellSummarizerOff("off", () => true)).toBe(true);
        expect(tellSummarizerOff("off", () => true)).toBe(false);
        setHarness("pi");
        expect(tellSummarizerOff("off", () => true)).toBe(true);
        expect(readdirSync(moved)).toEqual(["summarizer-off-opencode"]);
    });

    it("makes the folders of a new store for the user alone", () => {
        // The daemon starts in no store whose folders the group can write, and this umask leaves that bit.
        const before = process.umask(0o002);
        try {
            tellSummarizerOff("off", () => true);
        } finally {
            process.umask(before);
        }
        const folder = dirname(noticeFile("opencode"));
        for (const made of [folder, dirname(folder), dirname(dirname(folder))])
            expect(statSync(made).mode & 0o777).toBe(0o700);
    });

    it("is not told again by a later process, and once in one that cannot write", () => {
        const show = mock((_notice: string) => true);
        mkdirSync(join(getEidnaraStorageDir(), "notices"), { recursive: true });
        writeFileSync(noticeFile("opencode"), "");
        tellSummarizerOff("off", show);
        expect(show).not.toHaveBeenCalled();

        process.env.XDG_DATA_HOME = join(root, "full");
        mkdirSync(getEidnaraStorageDir(), { recursive: true });
        writeFileSync(join(getEidnaraStorageDir(), "notices"), "a file where the folder would be");
        tellSummarizerOff("off", show);
        tellSummarizerOff("off", show);
        expect(show).toHaveBeenCalledTimes(1);
    });
});
