// Seat h391, parts 5 and 6: who else is given a named file's path, what a person can see of the list, and each way
// of taking one path out that the README names or that a person would try. One project, one data root.
import { spawnSync } from "node:child_process";
import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { expect, it } from "bun:test";
import { listed } from "./lines.ts";
import { type Call, filesBelow, namedRows, Rig, scan, type Session } from "./lib.ts";

const read = (file: string): Call => ({ tool: "read", input: { path: file } });
const body = (key: string) => `# The file ${key}\n\nh391o${key} is the word of this file.\n`;
const HOST = join(import.meta.dir, "../../../target/debug/eidnara-host");

it("walks the sight of the list and the ways out", async () => {
    const rig = await Rig.start(process.env.H391_NAME ?? "out", { history_summarizer: { module_model: "fixture/deterministic" } });
    const rows: Array<Record<string, unknown>> = [];
    const note = (step: string, did: string, saw: unknown) => {
        rows.push({ step, at: new Date().toISOString(), did, saw });
        rig.record("out.json", rows);
        console.log(`${step}: ${did}\n    ${JSON.stringify(saw).slice(0, 700)}`);
    };
    const cliHome = join(rig.env.baseDir, "cli-home");
    mkdirSync(join(cliHome, ".config"), { recursive: true });
    const cli = (...args: string[]) => {
        const ran = spawnSync(HOST, args, {
            encoding: "utf8",
            timeout: 60_000,
            env: { PATH: process.env.PATH ?? "", HOME: cliHome, XDG_CONFIG_HOME: join(cliHome, ".config"), XDG_DATA_HOME: rig.dataDir },
        });
        return { command: `eidnara-host ${args.join(" ")}`, status: ran.status, stdout: ran.stdout, stderr: ran.stderr };
    };
    const recorded = () => namedRows(rig.dataDir).map((row) => `${row.object_id} ${row.path} ${row.rationale} invalidated=${row.invalidated}`);
    try {
        rig.gitDate = "2026-11-02T09:15:00Z";
        const files = ["docs/a.md", "docs/b.md", "src/c.rs", "ops/secret-plan.md", "docs/alice.md", "docs/off.md", "docs/nocapture.md", "docs/noinject.md"];
        const root = rig.project("out", Object.fromEntries([["NOTICE.txt", "a project of the walk\n"], ...files.map((file) => [file, body(file.replaceAll(/[^a-z]/g, ""))])]));
        const other = rig.project("other", { "NOTICE.txt": "another project\n", "docs/a.md": body("othera") });
        rig.gitDate = null;

        /** The first request of a new session, with what the user file holds beside. */
        const first = async (step: string, did: string, eidnara: Record<string, unknown> = {}, at = root): Promise<Session> => {
            const session = await rig.open(at, { eidnara });
            const turn = await session.say(`${step}.first`, "What should I know before I start?", [], "Nothing more.");
            note(step, did, { blockBytes: turn.block.length, given: turn.named.map(listed), notices: turn.notices });
            return session;
        };
        const name = async (session: Session, step: string, file: string) =>
            session.say(`${step}.name`, `Please read ${file} and keep it in mind.`, [read(file)], "Read.");

        const s1 = await rig.open(root);
        for (const file of files.slice(0, 4)) await name(s1, "s1", file);
        await rig.settle(2_000);
        await s1.close();
        note("0 recorded", "a session that names nobody named and read four files", recorded());
        await (await first("0 next session", "a new session of the project, no name set")).close();

        // Part 6: who else is given the paths.
        await (await first("6.1 another project", "a new session in another project of the same data root", {}, other)).close();
        rig.git(rig.env.baseDir, "clone", "-q", root, join(rig.env.baseDir, "p", "clone"));
        await (await first("6.2 a clone", "a new session in a clone of the project at another path", {}, join(rig.env.baseDir, "p", "clone"))).close();
        const alice = await first("6.3 alice", 'a new session whose user file holds "principal": "alice"', { principal: "alice" });
        await name(alice, "6.3 alice", "docs/alice.md");
        await rig.settle(2_000);
        await alice.close();
        note("6.3 recorded", "alice named and read docs/alice.md", recorded());
        await (await first("6.3 bob", 'a new session whose user file holds "principal": "bob"', { principal: "bob" })).close();
        await (await first("6.3 nobody", "a new session with no name set")).close();
        const off = await first("6.4 memory off", 'a new session with "memory": {"enabled": false}', { memory: { enabled: false } });
        await name(off, "6.4 memory off", "docs/off.md");
        await rig.settle(2_000);
        await off.close();
        const nocapture = await first("6.4 capture off", 'a new session with "memory": {"enabled": true, "auto_capture": false}', { memory: { enabled: true, auto_capture: false } });
        await name(nocapture, "6.4 capture off", "docs/nocapture.md");
        await rig.settle(2_000);
        await nocapture.close();
        const noinject = await first("6.4 inject off", 'a new session with "memory": {"enabled": true, "auto_inject": {"enabled": false}}', { memory: { enabled: true, auto_inject: { enabled: false } } });
        await name(noinject, "6.4 inject off", "docs/noinject.md");
        await rig.settle(2_000);
        await noinject.close();
        note("6.4 recorded", "what the three sessions with a switch turned left in the store", recorded());

        // Part 5: what a person can see of the list.
        const see = await first("5.0 the session of part 5", "a new session with no name set");
        note("5.1 status", "/eidnara-status", await see.command("/eidnara-status", "notify", "## Eidnara Status"));
        note("5.2 list", "/eidnara-memory-mark list", await see.ask("/eidnara-memory-mark list"));
        note("5.3 list by words", "/eidnara-memory-mark list docs/a.md", await see.ask("/eidnara-memory-mark list docs/a.md"));
        const search = await see.say("5.4 search", "Search your memory for the files it lists.", [
            { tool: "eidnara_search", input: { query: "docs/a.md" } },
            { tool: "eidnara_search", input: { query: "secret-plan" } },
        ], "Searched.");
        note("5.4 search", 'eidnara_search with the query "docs/a.md", then "secret-plan"', search.results);
        const ids = Object.fromEntries(namedRows(rig.dataDir).map((row) => [row.path, row.object_id]));
        const idA = ids["docs/a.md"] ?? "nfu_missing";
        const idSecret = ids["ops/secret-plan.md"] ?? "nfu_missing";
        note("5.5 mark", `/eidnara-memory-mark mark_stale ${idA} (the id is taken from the store; no surface shows it)`, await see.ask(`/eidnara-memory-mark mark_stale ${idA}`));
        note("5.5 mark, confirmed", `/eidnara-memory-mark mark_stale ${idA} --yes`, await see.ask(`/eidnara-memory-mark mark_stale ${idA} --yes`));
        note("5.5 reject", `/eidnara-memory-mark explicit_reject ${idA} --yes`, await see.ask(`/eidnara-memory-mark explicit_reject ${idA} --yes`));
        const tool = await see.say("5.6 the memory tool", "Take the first file out of your memory's list.", [
            { tool: "eidnara_memory", input: { action: "get", objectIds: [idA] } },
            { tool: "eidnara_memory", input: { action: "archive", objectId: idA, reason: "the user asked for it" } },
        ], "Tried.");
        note("5.6 the memory tool", `eidnara_memory get, then archive, of ${idA}`, tool.results);
        await see.close();
        await (await first("5.6 next session", "a new session behind the marks and the tool")).close();

        // The commands of the README's sections on erasing and deleting.
        note("5.7 show", "workspace show", rig.hostCli("workspace", "show", "--workspace", "any", "--directory", root));
        note("5.8 erase", "workspace erase-record of the record of ops/secret-plan.md", rig.hostCli("workspace", "erase-record", "--workspace", "any", "--directory", root, "--key", idSecret, "--operator", "seat-h391"));
        note("5.8 recorded", "the rows behind the erase", recorded());
        await (await first("5.8 next session", "a new session behind the erase")).close();
        note("5.9 delete", "workspace delete-memory", rig.hostCli("workspace", "delete-memory", "--workspace", "any", "--directory", root, "--operator", "seat-h391"));
        note("5.9 delete, again", "the same command once more", rig.hostCli("workspace", "delete-memory", "--workspace", "any", "--directory", root, "--operator", "seat-h391"));
        note("5.9 recorded", "the rows behind the delete", recorded());
        await (await first("5.9 next session", "a new session behind the delete")).close();
        const again = await rig.open(root);
        await name(again, "5.10 named again", "docs/a.md");
        await rig.settle(2_000);
        await again.close();
        note("5.10 recorded", "docs/a.md named and read again behind the delete", recorded());
        await (await first("5.10 next session", "a new session behind that")).close();

        // Where the four paths of the first session still stand.
        await rig.settle(1_000);
        await rig.stack.terminateHost();
        const needles = files.map((file) => ({ name: file, kind: "path", bytes: Buffer.from(file) }));
        const found = scan({ "the daemon's data root": rig.hostRoot }, needles);
        note("5.11 scan", `every file below the daemon's data root (${found.files} files, ${found.bytes} bytes) searched for the eight paths`, found.hits.map((hit) => `${hit.name}: ${hit.file} raw ${hit.raw}, cells ${[...new Set(hit.cells)].join(",")}`));
        note("5.11 files", "the files searched", filesBelow(rig.hostRoot).map((file) => file.slice(rig.hostRoot.length + 1)));
        expect(rows.length).toBeGreaterThan(20);
    } finally {
        rig.record("out.json", rows);
        await rig.stop(process.env.H391_KEEP === "1");
    }
}, 1_800_000);
