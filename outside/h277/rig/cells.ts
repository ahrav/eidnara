// Seat h277: the cells of the walk. A cell is one kind of memory under one pair of acts of two hands.
// Values: amber is what a memory starts with, umber a second note's, birch/cedar/dusk the two hands' new values,
// zinc what an observation reports. Topics are made-up words, one a run.
import { spawnSync } from "node:child_process";
import { type Act, erase, idsIn, type OcSession, type PiSession, repo, seed, type ToolHost } from "./hands";

export interface Item { topic: string; first: string; revision?: number; head?: string; others?: string[] }
export interface World {
    pi: PiSession; oc: OcSession; obs: PiSession; host: ToolHost;
    piTyped(s: string): Act; ocTyped(s: string): Act;
    piTool(j: Record<string, unknown>): Act; ocTool(j: Record<string, unknown>): Act;
    piMark(event: string, id: string, more?: string): Act; ocMark(event: string, id: string, more?: string): Act;
    obsCmd(line: string): Promise<string>; obsTool(j: Record<string, unknown>): Promise<string>;
    settle(fromLine: number): Promise<void>; peerLines(): number;
    listOf(topic: string): Promise<Array<{ id: string; line: string }>>;
}
export interface Cell { code: string; kind: string; pair: string; what: string; typed?: boolean; lead?: number; setup(w: World, topics: string[]): Promise<Item[]>; acts(w: World, item: Item): [Act, Act] }

const rule = (t: string, v: string): string => `For ${t} we use ${v}.`;
const plan = (t: string, v: string): string => `We plan to move ${t} to ${v} next week.`;
const note = (t: string, v: string): Record<string, unknown> => ({ content: rule(t, v), category: "ARCHITECTURE" });
const finding = (t: string, v: string): Record<string, unknown> => ({ content: rule(t, v), category: "FINDING", evidence: `rg -n ${t} src/ printed src/${t}.rs:12: ${v}` });
const hostMemory = (t: string, v: string): Record<string, unknown> => ({ category: "FACT", summary: rule(t, v), rationale: "", source_kind: "assistant", lineage: "host_h277" });
const chunks = <T>(xs: T[], n: number): T[][] => xs.length === 0 ? [] : [xs.slice(0, n), ...chunks(xs.slice(n), n)];
const readmeOid = (): string => spawnSync("git", ["rev-parse", "HEAD:README.md"], { cwd: repo, encoding: "utf8" }).stdout.trim();

/** Rules typed by the person in an earlier window (the reader's), a few a message, read by capture. */
async function typedSetup(w: World, topics: string[], say: (t: string) => string): Promise<void> {
    for (const part of chunks(topics, 4)) {
        const from = w.peerLines();
        await w.obs.prompt(part.map(say).join(" "));
        await w.settle(from);
    }
}
async function itemsByList(w: World, topics: string[]): Promise<Item[]> {
    const items: Item[] = [];
    for (const topic of topics) {
        const rows = await w.listOf(topic);
        items.push({ topic, first: rows[0]?.id ?? "", head: rows[0]?.id ?? "", revision: 1 });
    }
    return items;
}
const typedRules = async (w: World, topics: string[]): Promise<Item[]> => { await typedSetup(w, topics, (t) => rule(t, "amber")); return itemsByList(w, topics); };
const none = async (_w: World, topics: string[]): Promise<Item[]> => topics.map((topic) => ({ topic, first: "" }));
async function corrected(w: World, topics: string[]): Promise<Item[]> {
    const firsts = await typedRules(w, topics);
    await typedSetup(w, topics, (t) => rule(t, "umber"));
    const heads = await itemsByList(w, topics);
    return firsts.map((f, i) => ({ ...f, head: heads[i]?.first ?? "", revision: 1 }));
}
async function notes(w: World, topics: string[], make = note): Promise<Item[]> {
    const items: Item[] = [];
    for (const topic of topics) items.push({ topic, first: idsIn(await w.obsTool({ action: "create", ...make(topic, "amber") }))[0] ?? "", revision: 1 });
    return items;
}
async function notePairs(w: World, topics: string[]): Promise<Item[]> {
    const items = await notes(w, topics);
    for (const item of items) item.others = [idsIn(await w.obsTool({ action: "create", ...note(item.topic, "umber") }))[0] ?? ""];
    return items;
}
async function seeded(_w: World, topics: string[]): Promise<Item[]> {
    const items: Item[] = [];
    for (const topic of topics) {
        const said = await seed({ put: { name: topic, memory: hostMemory(topic, "amber") } });
        const printed = /\{"object_id":"(mem_[0-9a-f]{32})","revision":(\d+)\}/.exec(said);
        items.push({ topic, first: printed?.[1] ?? "", revision: Number(printed?.[2] ?? 1) });
    }
    return items;
}
async function stale(w: World, topics: string[]): Promise<Item[]> {
    const items = await typedRules(w, topics);
    for (const item of items) await w.obsCmd(`/eidnara-memory-mark mark_stale ${item.first} --yes`);
    return items;
}
async function contested(w: World, topics: string[]): Promise<Item[]> {
    const items = await typedRules(w, topics);
    for (const part of chunks(topics, 4)) {
        const from = w.peerLines();
        await w.obs.prompt(`SAY ${part.map((t) => `Observed that ${t} uses zinc.`).join(" ")}`);
        await w.settle(from);
    }
    for (const item of items) item.head = (await w.listOf(item.topic)).find((row) => /contested/.test(row.line))?.id ?? item.first;
    return items;
}
const op = (key: string): Act => ({ hand: "operator", act: `eidnara-host workspace erase-record --workspace any --directory <repo> --key ${key} --operator op-h277`, run: () => erase(key) });
const hostCorrect = (item: Item, v: string): Act => ({ hand: "host", act: `eidnara-host gateway --seed correct ${item.first}@${item.revision} -> ${v}`, run: () => seed({ correct: { predecessor: { object_id: item.first, revision: item.revision }, memory: hostMemory(item.topic, v) } }) });
const hostRetire = (item: Item): Act => ({ hand: "host", act: `eidnara-host gateway --seed retire ${item.first}@${item.revision}`, run: () => seed({ retire: { memory: { object_id: item.first, revision: item.revision } } }) });

export const CELLS: Record<string, Cell> = {
    // ---- a typed rule ----
    "rule-correct-correct": { code: "ra", kind: "typed rule", pair: "correct + correct (other words)", what: "Pi types birch, OpenCode types cedar", typed: true, setup: typedRules, acts: (w, i) => [w.piTyped(rule(i.topic, "birch")), w.ocTyped(rule(i.topic, "cedar"))] },
    "rule-correct-reject": { code: "rb", kind: "typed rule", pair: "correct + archive (explicit_reject)", what: "Pi types birch, OpenCode rejects the rule", typed: true, setup: typedRules, acts: (w, i) => [w.piTyped(rule(i.topic, "birch")), w.ocMark("explicit_reject", i.first)] },
    "rule-mark-correct": { code: "rc", kind: "typed rule", pair: "mark (stale) + correct", what: "OpenCode marks stale, Pi types birch", typed: true, setup: typedRules, acts: (w, i) => [w.ocMark("mark_stale", i.first), w.piTyped(rule(i.topic, "birch"))] },
    "rule-erase-correct": { code: "rd", kind: "typed rule", pair: "erase + correct", what: "operator erases, Pi types birch", typed: true, setup: typedRules, acts: (w, i) => [op(i.first), w.piTyped(rule(i.topic, "birch"))] },
    "rule-same-words": { code: "re", kind: "typed rule", pair: "the same correction twice", what: "Pi and OpenCode both type birch", typed: true, setup: typedRules, acts: (w, i) => [w.piTyped(rule(i.topic, "birch")), w.ocTyped(rule(i.topic, "birch"))] },
    "rule-new-same-words": { code: "rf", kind: "no memory yet", pair: "the same new rule twice", what: "Pi and OpenCode both type amber", typed: true, setup: none, acts: (w, i) => [w.piTyped(rule(i.topic, "amber")), w.ocTyped(rule(i.topic, "amber"))] },
    "rule-new-other-words": { code: "rj", kind: "no memory yet", pair: "two new rules that say the opposite", what: "Pi types amber, OpenCode types cedar", typed: true, setup: none, acts: (w, i) => [w.piTyped(rule(i.topic, "amber")), w.ocTyped(rule(i.topic, "cedar"))] },
    "rule-typed-vs-tool": { code: "rg", kind: "typed rule", pair: "typed correction + tool revise", what: "Pi types birch, OpenCode's agent revises to cedar", typed: true, setup: typedRules, acts: (w, i) => [w.piTyped(rule(i.topic, "birch")), w.ocTool({ action: "revise", objectId: i.first, content: rule(i.topic, "cedar"), category: "PROJECT_RULES" })] },
    "rule-mark-mark": { code: "rh", kind: "typed rule", pair: "the same mark twice", what: "Pi and OpenCode both mark stale", setup: typedRules, acts: (w, i) => [w.piMark("mark_stale", i.first), w.ocMark("mark_stale", i.first)] },
    "rule-typed-vs-create": { code: "ri", kind: "typed rule", pair: "typed correction + tool create", what: "Pi types birch, OpenCode's agent is asked to remember cedar", typed: true, setup: typedRules, acts: (w, i) => [w.piTyped(rule(i.topic, "birch")), w.ocTool({ action: "create", ...note(i.topic, "cedar") })] },
    // ---- a rule corrected once ----
    "corr-correct-correct": { code: "ca", kind: "rule corrected once", pair: "correct + correct (other words)", what: "Pi types birch, OpenCode types cedar", typed: true, setup: corrected, acts: (w, i) => [w.piTyped(rule(i.topic, "birch")), w.ocTyped(rule(i.topic, "cedar"))] },
    "corr-mark-correct": { code: "cb", kind: "rule corrected once", pair: "mark (stale, newest id) + correct", what: "OpenCode marks the newest id stale, Pi types birch", typed: true, setup: corrected, acts: (w, i) => [w.ocMark("mark_stale", i.head ?? i.first), w.piTyped(rule(i.topic, "birch"))] },
    "corr-erase-correct": { code: "cc", kind: "rule corrected once", pair: "erase (by the first id) + correct", what: "operator erases under the rule's first id, Pi types birch", typed: true, setup: corrected, acts: (w, i) => [op(i.first), w.piTyped(rule(i.topic, "birch"))] },
    "corr-correct-reject": { code: "cd", kind: "rule corrected once", pair: "correct + archive (explicit_reject of the newest id)", what: "Pi types birch, OpenCode rejects the newest version", typed: true, setup: corrected, acts: (w, i) => [w.piTyped(rule(i.topic, "birch")), w.ocMark("explicit_reject", i.head ?? i.first)] },
    "finding-revise-archive": { code: "fc", kind: "finding with evidence", pair: "correct + archive", what: "Pi's agent revises to birch with evidence, OpenCode's agent archives", setup: (w, t) => notes(w, t, finding), acts: (w, i) => [w.piTool({ action: "revise", objectId: i.first, ...finding(i.topic, "birch") }), w.ocTool({ action: "archive", objectId: i.first })] },
    "plan-erase-change": { code: "pc", kind: "plan (open work)", pair: "erase + correct", what: "operator erases the plan, Pi changes it to birch", typed: true, setup: async (w, t) => { await typedSetup(w, t, (x) => plan(x, "amber")); return itemsByList(w, t); }, acts: (w, i) => [op(i.first), w.piTyped(plan(i.topic, "birch"))] },
    // ---- a note of the agent's memory tool ----
    "note-revise-revise": { code: "na", kind: "tool note", pair: "correct + correct (other words)", what: "Pi's agent revises to birch, OpenCode's to cedar", setup: notes, acts: (w, i) => [w.piTool({ action: "revise", objectId: i.first, ...note(i.topic, "birch") }), w.ocTool({ action: "revise", objectId: i.first, ...note(i.topic, "cedar") })] },
    "note-revise-archive": { code: "nb", kind: "tool note", pair: "correct + archive", what: "Pi's agent revises to birch, OpenCode's archives", setup: notes, acts: (w, i) => [w.piTool({ action: "revise", objectId: i.first, ...note(i.topic, "birch") }), w.ocTool({ action: "archive", objectId: i.first })] },
    "note-mark-revise": { code: "nc", kind: "tool note", pair: "mark (stale) + correct", what: "OpenCode's person marks stale, Pi's agent revises to birch", setup: notes, acts: (w, i) => [w.ocMark("mark_stale", i.first), w.piTool({ action: "revise", objectId: i.first, ...note(i.topic, "birch") })] },
    "note-merge-archive": { code: "nd", kind: "two tool notes", pair: "merge + archive one of the two", what: "Pi's agent merges both into birch, OpenCode's archives the first", setup: notePairs, acts: (w, i) => [w.piTool({ action: "merge", objectIds: [i.first, ...(i.others ?? [])], ...note(i.topic, "birch") }), w.ocTool({ action: "archive", objectId: i.first })] },
    "note-erase-revise": { code: "ne", kind: "tool note", pair: "erase + correct", what: "operator erases, Pi's agent revises to birch", setup: notes, acts: (w, i) => [op(i.first), w.piTool({ action: "revise", objectId: i.first, ...note(i.topic, "birch") })] },
    "note-same-words": { code: "nf", kind: "tool note", pair: "the same correction twice", what: "both agents revise to birch", setup: notes, acts: (w, i) => [w.piTool({ action: "revise", objectId: i.first, ...note(i.topic, "birch") }), w.ocTool({ action: "revise", objectId: i.first, ...note(i.topic, "birch") })] },
    "note-new-same-words": { code: "ng", kind: "no memory yet", pair: "the same new note twice", what: "both agents create amber", setup: none, acts: (w, i) => [w.piTool({ action: "create", ...note(i.topic, "amber") }), w.ocTool({ action: "create", ...note(i.topic, "amber") })] },
    "note-typed-vs-tool": { code: "nh", kind: "tool note", pair: "typed correction + tool revise", what: "Pi's person types birch, OpenCode's agent revises to cedar", typed: true, setup: notes, acts: (w, i) => [w.piTyped(rule(i.topic, "birch")), w.ocTool({ action: "revise", objectId: i.first, ...note(i.topic, "cedar") })] },
    // ---- a finding with its evidence ----
    "finding-revise-revise": { code: "fa", kind: "finding with evidence", pair: "correct + correct (other words)", what: "Pi's agent revises to birch, OpenCode's to cedar, each with evidence", setup: (w, t) => notes(w, t, finding), acts: (w, i) => [w.piTool({ action: "revise", objectId: i.first, ...finding(i.topic, "birch") }), w.ocTool({ action: "revise", objectId: i.first, ...finding(i.topic, "cedar") })] },
    "finding-dispute-revise": { code: "fb", kind: "finding with evidence", pair: "mark (disputed) + correct", what: "OpenCode's person disputes with a file, Pi's agent revises to birch", setup: (w, t) => notes(w, t, finding), acts: (w, i) => [w.ocMark("mark_disputed", i.first, ` --path README.md@${readmeOid()}`), w.piTool({ action: "revise", objectId: i.first, ...finding(i.topic, "birch") })] },
    // ---- a plan (open work) ----
    "plan-change-change": { code: "pa", kind: "plan (open work)", pair: "correct + correct (other words)", what: "Pi changes the plan to birch, OpenCode to cedar", typed: true, setup: async (w, t) => { await typedSetup(w, t, (x) => plan(x, "amber")); return itemsByList(w, t); }, acts: (w, i) => [w.piTyped(plan(i.topic, "birch")), w.ocTyped(plan(i.topic, "cedar"))] },
    "plan-mark-change": { code: "pb", kind: "plan (open work)", pair: "mark (stale) + correct", what: "OpenCode marks the plan stale, Pi changes it to birch", typed: true, setup: async (w, t) => { await typedSetup(w, t, (x) => plan(x, "amber")); return itemsByList(w, t); }, acts: (w, i) => [w.ocMark("mark_stale", i.first), w.piTyped(plan(i.topic, "birch"))] },
    // ---- a record that a host seeded ----
    "seed-correct-revise": { code: "sa", kind: "host-seeded record", pair: "correct + correct (other words)", what: "the host corrects to birch, Pi's agent revises to cedar", setup: seeded, acts: (w, i) => [hostCorrect(i, "birch"), w.piTool({ action: "revise", objectId: i.first, ...note(i.topic, "cedar") })] },
    "seed-retire-revise": { code: "sb", kind: "host-seeded record", pair: "correct + archive (retire)", what: "the host retires, OpenCode's agent revises to cedar", setup: seeded, acts: (w, i) => [hostRetire(i), w.ocTool({ action: "revise", objectId: i.first, ...note(i.topic, "cedar") })] },
    "seed-erase-correct": { code: "sc", kind: "host-seeded record", pair: "erase + correct", what: "operator erases, the host corrects to birch", setup: seeded, acts: (_w, i) => [op(i.first), hostCorrect(i, "birch")] },
    "seed-correct-correct": { code: "sd", kind: "host-seeded record", pair: "correct + correct (two hosts)", what: "one host corrects to birch, a second to cedar", setup: seeded, acts: (_w, i) => [hostCorrect(i, "birch"), hostCorrect(i, "cedar")] },
    "seed-mark-correct": { code: "se", kind: "host-seeded record", pair: "mark (stale) + correct", what: "Pi's person marks stale, the host corrects to birch", setup: seeded, acts: (w, i) => [w.piMark("mark_stale", i.first), hostCorrect(i, "birch")] },
    // ---- a rule kept for one person (the user's file names a principal; run with H277_PRINCIPAL) ----
    "own-correct-correct": { code: "oa", kind: "rule kept for one person", pair: "correct + correct (other words)", what: "the person's Pi types birch, the person's OpenCode types cedar", typed: true, setup: typedRules, acts: (w, i) => [w.piTyped(rule(i.topic, "birch")), w.ocTyped(rule(i.topic, "cedar"))] },
    "own-erase-correct": { code: "ob", kind: "rule kept for one person", pair: "erase + correct", what: "operator erases with --principal, Pi types birch", typed: true, setup: typedRules, acts: (w, i) => [op(i.first), w.piTyped(rule(i.topic, "birch"))] },
    "own-mark-correct": { code: "oc", kind: "rule kept for one person", pair: "mark (stale) + correct", what: "OpenCode marks stale, Pi types birch", typed: true, setup: typedRules, acts: (w, i) => [w.ocMark("mark_stale", i.first), w.piTyped(rule(i.topic, "birch"))] },
    // ---- a rule marked stale ----
    "stale-restate-correct": { code: "ta", kind: "rule marked stale", pair: "restate + correct", what: "Pi types the stale words again, OpenCode types cedar", typed: true, setup: stale, acts: (w, i) => [w.piTyped(rule(i.topic, "amber")), w.ocTyped(rule(i.topic, "cedar"))] },
    "stale-reject-restate": { code: "tb", kind: "rule marked stale", pair: "archive (explicit_reject) + restate", what: "OpenCode rejects the stale rule, Pi types its words again", typed: true, setup: stale, acts: (w, i) => [w.ocMark("explicit_reject", i.first), w.piTyped(rule(i.topic, "amber"))] },
    // ---- a rule with an open contest ----
    "contest-settle-settle": { code: "xa", kind: "rule with an open contest", pair: "correct + correct (two ways to settle)", what: "Pi repeats amber, OpenCode takes the observed zinc", typed: true, setup: contested, acts: (w, i) => [w.piTyped(rule(i.topic, "amber")), w.ocTyped(rule(i.topic, "zinc"))] },
    "contest-mark-settle": { code: "xb", kind: "rule with an open contest", pair: "mark (stale) + correct", what: "OpenCode marks the contested rule stale, Pi types zinc", typed: true, setup: contested, acts: (w, i) => [w.ocMark("mark_stale", i.head ?? i.first), w.piTyped(rule(i.topic, "zinc"))] },
};
