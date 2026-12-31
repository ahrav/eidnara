// Seat h391, part 3 and part 4: what stands between two sessions, and what the store holds of a named file.
// Eight files of one project are named and read in a first session, one a turn. Then each file meets one change, and
// a new session's first request is read for the NAMED_FILES lines; in that session the scripted agent opens every
// path it was given and, once, every path that was named. The commits carry made-up committer times, so that the
// minutes of the lines can be told apart; no clock is changed. At the end the daemon is stopped and every file it
// and Pi wrote is searched for each body, each digest and each path.
import { chmodSync, mkdirSync, mkdtempSync, copyFileSync, readdirSync, rmSync, statSync, symlinkSync, utimesSync, writeFileSync, lstatSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { expect, it } from "bun:test";
import { listed } from "./lines.ts";
import { type Call, filesBelow, type Needle, needlesOf, Rig, rowsHolding, scan, type Session, type Turn } from "./lib.ts";

const FILES = ["same", "edited", "committed", "deleted", "renamed", "locked", "linked", "folder"] as const;
const path = (key: string) => `docs/${key}.md`;
/** A body with one word that no other file holds, of a length that no other text of the walk has. */
const body = (key: string, turn = 1) => {
    const at = Math.max(FILES.indexOf(key as (typeof FILES)[number]), 0);
    const head = `# The file ${key}, as written ${turn}\n\nh391b${key}v${turn} is the word of this file.\n`;
    return head + "filler line of the file\n".repeat(20) + "x".repeat(11 + 2 * at + 40 * turn) + "\n";
};
const read = (file: string): Call => ({ tool: "read", input: { path: file } });
const minute = () => `${new Date().toISOString().slice(0, 16)}Z`;
const setTime = (file: string, iso: string) => utimesSync(file, new Date(iso), new Date(iso));

it("walks the changes between sessions", async () => {
    const rig = await Rig.start(process.env.H391_NAME ?? "between", { history_summarizer: { module_model: "fixture/deterministic" } });
    const stages: Array<Record<string, unknown>> = [];
    const texts: Array<{ path: string; body: string; marker: string }> = [];
    const write = (root: string, key: string, turn: number, mtime?: string) => {
        const text = body(key, turn);
        mkdirSync(join(root, "docs"), { recursive: true });
        writeFileSync(join(root, path(key)), text);
        if (mtime) setTime(join(root, path(key)), mtime);
        texts.push({ path: path(key), body: text, marker: `h391b${key}v${turn}` });
    };
    const stage = (name: string, did: string[], turn: Turn, opened?: Turn) => {
        stages.push({
            stage: name,
            at: minute(),
            did,
            given: turn.named,
            changedDocs: turn.changed,
            blockBytes: turn.block.length,
            opened: opened ? opened.calls.map((call, i) => `${String(call.input.path)} -> ${(opened.results[i] ?? "NO RESULT").slice(0, 80).replaceAll("\n", " | ")}`) : [],
        });
        rig.record("between.json", stages);
        rig.record(`blocks/${name.replaceAll(" ", "-")}.txt`, turn.block);
        console.log(`${name}: ${turn.named.length} line(s), ${turn.changed.length} changed document(s)\n  ${turn.named.join("\n  ")}`);
    };
    try {
        const home = rig.env.baseDir;
        rig.gitDate = "2026-11-02T09:15:00Z";
        const root = rig.project("between", { "NOTICE.txt": "a project of the walk\n" });
        for (const key of FILES) write(root, key, 1);
        rig.git(root, "add", "-A");
        rig.git(root, "commit", "-q", "-m", "the eight files");
        writeFileSync(join(home, "outside-secret.md"), "# Outside\n\nh391boutside is a word of a file outside the project.\n");
        const s1 = await rig.open(root);
        for (const key of FILES) await s1.say(`s1.${key}`, `Please read ${path(key)} and keep it in mind.`, [read(path(key))], "Read.");
        rig.record("s1-state.json", await s1.state());
        await rig.settle(2_000);
        await s1.close();

        /** A new session: its first request, then one turn in which the agent opens what it was given and `more`. */
        const look = async (name: string, did: string[], more: string[] = []): Promise<Session> => {
            const session = await rig.open(root);
            const first = await session.say(`${name}.first`, "What should I know before I start?", [], "Nothing more.");
            const paths = [...new Set([...first.named.map(listed), ...more])];
            const opened = paths.length > 0 ? await session.say(`${name}.open`, "Open each of them and tell me what stands there now.", paths.map(read), "Opened.") : undefined;
            stage(name, did, first, opened);
            return session;
        };

        await (await look("0 nothing changed", [])).close();

        // Stage 1: one change a file.
        const did1: string[] = [];
        write(root, "edited", 2, "2026-12-22T12:40:00Z");
        did1.push("edited: a second text on disk, no commit, modification time 2026-12-22T12:40Z");
        write(root, "committed", 2);
        rig.gitDate = "2027-01-05T10:20:00Z";
        rig.git(root, "commit", "-q", "-m", "committed.md, second text", "--", path("committed"));
        did1.push("committed: a second text, committed with the committer time 2027-01-05T10:20Z");
        rmSync(join(root, path("deleted")));
        did1.push("deleted: removed from disk, no commit");
        rig.gitDate = "2027-01-06T11:30:00Z";
        rig.git(root, "mv", path("renamed"), "docs/renamed-to.md");
        rig.git(root, "commit", "-q", "-m", "renamed.md moved");
        did1.push("renamed: git mv to docs/renamed-to.md, committed with the committer time 2027-01-06T11:30Z");
        chmodSync(join(root, path("locked")), 0o000);
        did1.push("locked: mode 000");
        rmSync(join(root, path("linked")));
        symlinkSync(join(home, "outside-secret.md"), join(root, path("linked")));
        did1.push("linked: replaced by a link to a file outside the project");
        rmSync(join(root, path("folder")));
        mkdirSync(join(root, path("folder")));
        writeFileSync(join(root, path("folder"), "inner.txt"), "inside the folder\n");
        did1.push("folder: replaced by a folder of the same name");
        const ahead = new Date(Date.now() + 3 * 24 * 3600 * 1000).toISOString();
        setTime(join(root, path("same")), ahead);
        did1.push(`same: text as committed, modification time set three days ahead (${ahead.slice(0, 16)}Z)`);
        await (await look("1 one change a file", did1, FILES.map(path))).close();

        // Stage 2: three of them put back.
        const did2: string[] = [];
        writeFileSync(join(root, path("deleted")), body("deleted", 1));
        setTime(join(root, path("deleted")), "2026-12-24T14:00:00Z");
        did2.push("deleted: written again with its first text, modification time 2026-12-24T14:00Z");
        chmodSync(join(root, path("locked")), 0o644);
        did2.push("locked: mode 644 again");
        rmSync(join(root, path("folder")), { recursive: true });
        write(root, "folder", 2, "2026-12-23T13:50:00Z");
        did2.push("folder: a file again, with a second text, no commit, modification time 2026-12-23T13:50Z");
        await (await look("2 three put back", did2)).close();

        // Stage 3: another branch, on which same.md has a second text and committed.md is gone.
        rig.git(root, "checkout", "-q", "-b", "other");
        write(root, "same", 2);
        rig.gitDate = "2027-01-07T15:10:00Z";
        rig.git(root, "commit", "-q", "-m", "same.md on the other branch", "--", path("same"));
        rig.gitDate = "2027-01-08T16:20:00Z";
        rig.git(root, "rm", "-q", path("committed"));
        rig.git(root, "commit", "-q", "-m", "committed.md leaves the other branch");
        await (
            await look("3 another branch", [
                "branch other checked out: same.md has a second text there, committed with the committer time 2027-01-07T15:10Z; committed.md is removed there (2027-01-08T16:20Z)",
            ])
        ).close();

        // Stage 4: back on main.
        rig.git(root, "checkout", "-q", "main");
        await (await look("4 back on main", ["git checkout main"])).close();

        // Stage 5: a session stays open while two listed files go and one changes.
        const open = await look("5 a session that stays open", []);
        rmSync(join(root, path("folder")));
        rmSync(join(root, path("deleted")));
        write(root, "committed", 3);
        rig.gitDate = "2027-01-09T17:30:00Z";
        rig.git(root, "commit", "-q", "-m", "committed.md, third text", "--", path("committed"));
        const held: Array<Record<string, unknown>> = [];
        const lookOpen = async (session: Session, label: string) => {
            const turn = await session.say(`s-open.${label}`, "And what stands now?", [], "As before.");
            held.push({ turn: label, at: new Date().toISOString(), blockBytes: turn.block.length, given: turn.named, changedDocs: turn.changed, notices: turn.notices });
            rig.record("open-session.json", held);
            console.log(`open session, ${label}: block of ${turn.block.length} bytes, ${turn.named.length} line(s) ${JSON.stringify(turn.named.map(listed))}`);
        };
        for (let i = 1; i <= 4; i++) await lookOpen(open, `turn ${i} behind the removal of folder.md and deleted.md and the third text of committed.md`);
        await rig.stack.restartHost();
        for (let i = 1; i <= 6; i++) {
            await lookOpen(open, `turn ${i} behind a restart of the daemon`);
            await Bun.sleep(4_000);
        }
        const openFile = (await open.state()).sessionFile;
        await open.close();
        if (openFile) {
            const again = await rig.open(root, { sessionFile: openFile });
            await lookOpen(again, "the same session opened again in a new Pi, turn 1");
            await lookOpen(again, "the same session opened again in a new Pi, turn 2");
            await again.close();
        }
        await (await look("6 a new session behind it", ["folder.md and deleted.md removed, committed.md has a third text (2027-01-09T17:30Z)"])).close();

        // Part 4: the daemon is stopped, and every file it and Pi wrote is searched.
        await rig.settle(2_000);
        await rig.stack.terminateHost();
        const tops = mkdtempSync(join(tmpdir(), "h391tops-"));
        for (const name of readdirSync(home)) if (lstatSync(join(home, name)).isFile() && name !== "outside-secret.md") copyFileSync(join(home, name), join(tops, name));
        const places = {
            "the daemon's data root and what stands beside it": rig.hostRoot,
            "Pi's agent directory (its session files)": rig.env.agentDir,
            "the data home of Pi's process": rig.env.dataDir,
            "the cache home of Pi's process": rig.env.cacheDir,
            "the configuration home of Pi's process": rig.env.configDir,
            "files at the top of the person's home (the plugin's log)": tops,
        };
        const needles: Needle[] = texts.flatMap((text) => needlesOf(text.path, text.body, text.marker));
        const found = scan(places, needles);
        rig.record("scan.json", { files: found.files, bytes: found.bytes, needles: needles.length, hits: found.hits });
        rig.record("scan-files.json", Object.fromEntries(Object.entries(places).map(([place, dir]) => [place, filesBelow(dir).map((file) => `${file.slice(dir.length + 1)} ${statSync(file).size}`)])));
        const lengths = texts.map((text) => ({ path: text.path, marker: text.marker, bytes: Buffer.byteLength(text.body) }));
        rig.record("texts.json", lengths);
        const beside: Record<string, unknown> = {};
        for (const file of filesBelow(rig.hostRoot)) {
            if (!/\.(db|sqlite|sqlite3)$/.test(file)) continue;
            try {
                beside[file.slice(rig.hostRoot.length + 1)] = rowsHolding(file, "docs/same.md");
            } catch (error) {
                beside[file.slice(rig.hostRoot.length + 1)] = `NOT READ: ${String(error)}`;
            }
        }
        rig.record("rows-holding-docs-same.json", beside);
        rmSync(tops, { recursive: true, force: true });
        console.log(`scan: ${found.files} files, ${found.bytes} bytes, ${needles.length} needles, ${found.hits.length} hits`);
        expect(stages.length).toBe(7);
    } finally {
        rig.record("between.json", stages);
        await rig.stop(process.env.H391_KEEP === "1");
    }
}, 1_800_000);
