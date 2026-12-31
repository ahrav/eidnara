// Seat h391, part 6 once more: the switches of the README, each written into the person's file and into the file of
// the daemon (in this rig the two are two files; in an installation they are one), with the daemon started anew.
// For each: what the session is given, and whether a file that it names and reads is recorded and given later.
import { expect, it } from "bun:test";
import { listed } from "./lines.ts";
import { type Call, namedRows, Rig } from "./lib.ts";

const read = (file: string): Call => ({ tool: "read", input: { path: file } });
const body = (key: string) => `# The file ${key}\n\nh391s${key} is the word of this file.\n`;

const CELLS: Array<{ id: string; file: string; set: Record<string, unknown> }> = [
    { id: "defaults", file: "docs/defaults.md", set: {} },
    { id: "auto_capture false", file: "docs/nocapture.md", set: { memory: { enabled: true, auto_capture: false } } },
    { id: "auto_inject false", file: "docs/noinject.md", set: { memory: { enabled: true, auto_inject: { enabled: false } } } },
    { id: "memory false", file: "docs/off.md", set: { memory: { enabled: false } } },
    { id: "source_capture true", file: "docs/captured.md", set: { source_capture: { enabled: true } } },
];

it("walks the switches", async () => {
    const daemonFile: Record<string, unknown> = { history_summarizer: { module_model: "fixture/deterministic" } };
    const rig = await Rig.start(process.env.H391_NAME ?? "switches", daemonFile);
    const rows: Array<Record<string, unknown>> = [];
    try {
        rig.gitDate = "2026-11-02T09:15:00Z";
        const root = rig.project("switches", Object.fromEntries([["NOTICE.txt", "a project of the walk\n"], ["docs/first.md", body("first")], ...CELLS.map((cell) => [cell.file, body(cell.id.replaceAll(/[^a-z]/g, ""))])]));
        rig.gitDate = null;
        const s0 = await rig.open(root);
        await s0.say("s0.name", "Please read docs/first.md and keep it in mind.", [read("docs/first.md")], "Read.");
        await rig.settle(2_000);
        await s0.close();
        const setDaemon = async (set: Record<string, unknown>) => {
            for (const key of Object.keys(daemonFile)) if (key !== "history_summarizer") delete daemonFile[key];
            Object.assign(daemonFile, set);
            await rig.stack.restartHost();
            await rig.settle(1_500);
        };
        for (const cell of CELLS) {
            await setDaemon(cell.set);
            const session = await rig.open(root, { eidnara: cell.set });
            const warm = await session.say(`${cell.id}.warm`, "Good morning.", [], "Good morning.");
            const first = await session.say(`${cell.id}.first`, "What should I know before I start?", [], "Nothing more.");
            await session.say(`${cell.id}.name`, `Please read ${cell.file} and keep it in mind.`, [read(cell.file)], "Read.");
            await rig.settle(2_000);
            await session.close();
            const recorded = namedRows(rig.dataDir).some((row) => row.path === cell.file);
            await setDaemon({});
            const later = await rig.open(root);
            await later.say(`${cell.id}.later-warm`, "Good morning.", [], "Good morning.");
            const given = await later.say(`${cell.id}.later`, "What should I know before I start?", [], "Nothing more.");
            await later.close();
            rows.push({
                cell: cell.id,
                set: cell.set,
                firstRequestBlockBytes: warm.block.length,
                secondRequestBlockBytes: first.block.length,
                givenInTheSession: first.named.map(listed),
                notices: [...warm.notices, ...first.notices],
                named: cell.file,
                recorded,
                givenToALaterSessionWithDefaults: given.named.map(listed),
            });
            rig.record("switches.json", rows);
            console.log(JSON.stringify(rows.at(-1)));
        }
        // What a mark on a named file's id shows: every event of Pi's stream behind the command, for ten seconds.
        const id = namedRows(rig.dataDir).find((row) => row.path === "docs/first.md")?.object_id ?? "nfu_missing";
        const session = await rig.open(root);
        await session.say("mark.warm", "Good morning.", [], "Good morning.");
        for (const line of [`/eidnara-memory-mark mark_stale ${id}`, `/eidnara-memory-mark mark_stale ${id} --yes`, "/eidnara-memory-mark list docs/first.md"]) {
            const events: string[] = [];
            const stop = session.rpc.onEvent((event) => events.push(JSON.stringify(event).slice(0, 900)));
            const response = await session.rpc.sendCommand("prompt", { message: line }).catch((error) => `ERROR ${String(error)}`);
            await Bun.sleep(10_000);
            stop();
            rows.push({ cell: "a mark on a named file's id", line, response: JSON.stringify(response).slice(0, 600), events });
            rig.record("switches.json", rows);
            console.log(`${line}\n  response ${JSON.stringify(response).slice(0, 300)}\n  ${events.length} event(s): ${events.join("\n  ").slice(0, 1500)}`);
        }
        await session.close();
        expect(rows.length).toBeGreaterThan(5);
    } finally {
        rig.record("switches.json", rows);
        await rig.stop(process.env.H391_KEEP === "1");
    }
}, 1_800_000);
