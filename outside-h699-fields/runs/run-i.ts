// run-i.ts: the tag of every record after a random sequence of hand-overs, held against a ledger of this seat's own.
// alice and bob put records of the workspace, correct and retire each other's and their own, type sentences of their own
// (capture) and change them by typing. Then each reader's Find for every word is compared with the ledger: which records
// come back, with which text, and with which `scope`, `author` and `applies_to`. (host.sh)
import { spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import { readFileSync, writeFileSync } from "node:fs";
import { Gateway, HOST, sleep } from "./gw";

const OUT = "/data/tsw/tmp/h699.wuYfzp/run";
const OPS = ["find", "read", "write", "capture", "infer"];
const SEED = Number(process.argv[2] ?? 699);
const COUNT = Number(process.argv[3] ?? 200);
const WS = `ws-h699-i${SEED}`;
const WORDS = ["kolvar", "menith", "sardox", "tulpen", "virexa", "wobnar", "yestil", "zamkor", "bruvik", "cendal", "dorvex", "fenwil"];

let state = SEED >>> 0;
const random = (below: number) => {
    state = (Math.imul(state, 1664525) + 1013904223) >>> 0;
    return Math.floor((state / 2 ** 32) * below);
};
const pick = <T>(list: readonly T[]): T => list[random(list.length)] as T;
const terms = () => [...new Set(Array.from({ length: 1 + random(3) }, () => pick(WORDS)))].sort();

const log = console.log;
console.log = () => undefined;
type Name = "alice" | "bob";
const people: Record<Name, Gateway> = {
    alice: await Gateway.bind("alice", { versions: [1, 2], workspace: WS, principal: "alice", host_session: "i-a", operations: OPS }),
    bob: await Gateway.bind("bob", { versions: [1, 2], workspace: WS, principal: "bob", host_session: "i-b", operations: OPS }),
};
const carol = await Gateway.bind("carol-v1", { versions: [1], workspace: WS, principal: "carol", host_session: "i-c", operations: ["find", "read"] });

interface Shared { token: string; terms: string[]; author: Name; key: string; revision: number; live: boolean; hands: Name[] }
interface Own { token: string; terms: string[]; owner: Name; live: boolean; typed: number }
const shared: Shared[] = [];
const own: Own[] = [];
const done = { put: 0, correct_by_another: 0, correct_by_the_writer: 0, retire: 0, typed: 0, changed: 0, change_not_shown: 0 };
let next = 0;
const token = () => `rec${String(next++).padStart(4, "0")}`;

/** One typed sentence through `capture`. The scripted reading names the memory shown that holds `replaces`, where one is. */
async function type(who: Gateway, text: string, replaces?: string): Promise<boolean> {
    await who.capture({ offer: { parts: [{ id: `p${next}-${random(1_000_000)}`, by: "user", text }] } }, true);
    for (let tries = 0; tries < 80; tries += 1) {
        const work = await who.capture({ work: {} }, true);
        if (work.outcome !== "work") {
            await sleep(50);
            continue;
        }
        const { messages, existing_memories } = JSON.parse(work.prompt) as {
            messages: { id: string; text: string }[];
            existing_memories: { id: string; content: string; can_replace?: boolean }[];
        };
        const held = replaces ? existing_memories.find(({ content, can_replace }) => can_replace && content.includes(replaces)) : undefined;
        const decisions = messages.map((message) => ({
            message_id: message.id,
            memories: [{ category: "PROJECT_RULES", content: message.text, quote: message.text, speaker: "user", lifetime: "lasting", ...(held ? { replaces: held.id } : {}) }],
        }));
        await who.capture({ result: { work_id: work.work_id, output: JSON.stringify({ version: 1, decisions }) } }, true);
        return held !== undefined;
    }
    throw new Error("no work");
}

for (let at = 0; at < COUNT; at += 1) {
    const roll = random(100);
    const name = pick(["alice", "bob"] as const);
    const live = shared.filter((record) => record.live);
    const mine = own.filter((record) => record.live && record.owner === name);
    if (roll < 25 || (roll < 53 && live.length === 0)) {
        const record = { token: token(), terms: terms(), author: name, key: "", revision: 1, live: true };
        const answer = await people[name].write({ put: { content: { category: "PROJECT_RULES", summary: `${record.terms.join(" ")} ${record.token}.`, rationale: "" } } });
        if (answer.outcome !== "written") throw new Error(JSON.stringify(answer));
        shared.push({ ...record, key: answer.key, revision: answer.revision, hands: [name] });
        done.put += 1;
    } else if (roll < 45) {
        const record = pick(live);
        const changed = terms();
        const answer = await people[name].write({ correct: { key: record.key, revision: record.revision, content: { category: "PROJECT_RULES", summary: `${changed.join(" ")} ${record.token}.`, rationale: "" } } });
        if (answer.outcome !== "written") throw new Error(JSON.stringify(answer));
        done[record.author === name ? "correct_by_the_writer" : "correct_by_another"] += 1;
        // With H699_MUTANT=1 the ledger is wrong on purpose: it keeps the first writer as the author behind a correction.
        record.hands.push(name);
        Object.assign(record, { terms: changed, author: process.env.H699_MUTANT === "1" ? record.author : name, revision: answer.revision });
    } else if (roll < 53) {
        const record = pick(live);
        const answer = await people[name].write({ retire: { key: record.key, revision: record.revision } });
        if (answer.outcome !== "written") throw new Error(JSON.stringify(answer));
        record.live = false;
        done.retire += 1;
    } else if (roll < 83 || mine.length === 0) {
        const record = { token: token(), terms: terms(), owner: name, live: true };
        await type(people[name], `${record.terms.join(" ")} ${record.token}.`);
        own.push({ ...record, typed: 1 });
        done.typed += 1;
    } else {
        const record = pick(mine);
        const changed = terms();
        const replaced = await type(people[name], `From now on ${changed.join(" ")} ${record.token}.`, record.token);
        // Where the work did not show the old sentence, the new one stands beside it as a record of its own.
        if (replaced) Object.assign(record, { terms: changed, typed: record.typed + 1 });
        else own.push({ token: record.token, terms: changed, owner: name, live: true, typed: 1 });
        done[replaced ? "changed" : "change_not_shown"] += 1;
    }
}

const totals = { finds: 0, cut: 0, results: 0, sets_equal: 0, sets_differ: 0, of_another: 0, find_and_read_tags_differ: 0 };
const differences: unknown[] = [];
const readers: [string, Gateway, Name | undefined, boolean][] = [["alice", people.alice, "alice", true], ["bob", people.bob, "bob", true], ["carol-v1", carol, undefined, false]];
for (const [reader, who, name, isTwo] of readers) {
    for (const word of WORDS) {
        const found = await who.find(word, 32);
        totals.finds += 1;
        const results = found.results ?? [];
        if (results.length === 32) {
            totals.cut += 1;
            continue;
        }
        const got: string[] = [];
        for (const result of results) {
            const read = await who.read(result.key, result.revision);
            const summary: string = read.content?.summary ?? "";
            const tag = read.provenance ?? {};
            const inFind = result.provenance ?? {};
            if (isTwo && (inFind.scope !== tag.scope || inFind.author !== tag.author || inFind.applies_to !== tag.applies_to)) totals.find_and_read_tags_differ += 1;
            const held = WORDS.filter((term) => summary.includes(term)).sort();
            got.push(`${/rec\d{4}/.exec(summary)?.[0]}|${held.join(",")}|${tag.scope}|${tag.author ?? "-"}|${tag.applies_to ?? "-"}`);
            totals.results += 1;
        }
        const want = [
            ...shared.filter((record) => record.live && record.terms.includes(word)).map((record) => `${record.token}|${record.terms.join(",")}|workspace|${isTwo ? record.author : "-"}|-`),
            ...own.filter((record) => record.live && record.owner === name && record.terms.includes(word)).map((record) => `${record.token}|${record.terms.join(",")}|principal|${name}|${name}`),
        ];
        totals.of_another += got.filter((line) => line.includes("|principal|") && !line.endsWith(`|${name}`)).length;
        if (JSON.stringify([...got].sort()) === JSON.stringify([...want].sort())) totals.sets_equal += 1;
        else {
            totals.sets_differ += 1;
            differences.push({ reader, word, only_got: got.filter((line) => !want.includes(line)), only_want: want.filter((line) => !got.includes(line)), report: found.sources?.[0] });
        }
    }
}
// The export: every hand that wrote a revision stands in the file as the digest of its name, in the order of the ledger.
const term = (name: string): string => {
    const length = Buffer.alloc(8);
    length.writeBigUInt64BE(BigInt(Buffer.byteLength(name)));
    return `principal:${createHash("sha256").update("eidnara.principal.v1").update(length).update(name).digest("hex")}`;
};
const file = `${OUT}/export-i-${SEED}.jsonl`;
const workspace = (...args: string[]) => spawnSync(HOST, ["workspace", ...args, "--workspace", WS, "--operator", "op-h699"], { encoding: "utf8" }).stdout.split("\n")[0];
const commands = [workspace("archive"), workspace("export", "--to", file), workspace("restore")];
interface Line { object_id: string; replaces?: string; state: string; summary: string; rationale: string; own?: string; author?: string }
const lines = readFileSync(file, "utf8").trim().split("\n").slice(1, -1).map((line) => JSON.parse(line) as Line);
const keyOf = new Map<string, string>();
const chains = new Map<string, Line[]>();
for (const line of lines) {
    const key = line.replaces ? (keyOf.get(line.replaces) ?? line.replaces) : line.object_id;
    keyOf.set(line.object_id, key);
    chains.set(key, [...(chains.get(key) ?? []), line]);
}
const states = (count: number, last: string) => Array.from({ length: count }, (_, at) => (at < count - 1 ? "corrected" : last));
const exported = { revisions: lines.length, shared_records: 0, shared_chains_equal: 0, own_records: 0, own_chains_equal: 0, hands: 0, hands_equal: 0, said_at_on_typed: 0 };
const unequal: unknown[] = [];
for (const record of shared) {
    const chain = chains.get(record.key) ?? [];
    exported.shared_records += 1;
    exported.hands += record.hands.length;
    exported.hands_equal += record.hands.filter((name, at) => chain[at]?.author === term(name)).length;
    const want = { authors: record.hands.map(term), states: states(record.hands.length, record.live ? "live" : "retired"), own: 0 };
    const got = { authors: chain.map((line) => line.author), states: chain.map((line) => line.state), own: chain.filter((line) => line.own !== undefined).length };
    if (JSON.stringify(got) === JSON.stringify(want)) exported.shared_chains_equal += 1;
    else unequal.push({ token: record.token, got, want });
}
for (const record of own) {
    const found = [...chains.values()].filter((chain) => chain[0]?.own === term(record.owner) && chain[0].summary.includes(record.token));
    const chain = found[0] ?? [];
    exported.own_records += 1;
    exported.hands += record.typed;
    exported.hands_equal += chain.filter((line) => line.author === term(record.owner)).length;
    exported.said_at_on_typed += chain.filter((line) => line.rationale.includes("said_at_ms")).length;
    const want = { chains: 1, authors: Array.from({ length: record.typed }, () => term(record.owner)), states: states(record.typed, "live"), own: record.typed };
    const got = { chains: found.length, authors: chain.map((line) => line.author), states: chain.map((line) => line.state), own: chain.filter((line) => line.own === term(record.owner)).length };
    if (JSON.stringify(got) === JSON.stringify(want)) exported.own_chains_equal += 1;
    else unequal.push({ token: record.token, got, want });
}
console.log = log;
console.log(JSON.stringify({ commands, exported, first_unequal: unequal.slice(0, 3) }, null, 1));
console.log(JSON.stringify({ seed: SEED, operations: COUNT, done, shared_live: shared.filter((record) => record.live).length, own_live: own.filter((record) => record.live).length, totals, first_differences: differences.slice(0, 4) }, null, 1));
writeFileSync(`${OUT}/run-i-${SEED}.json`, JSON.stringify({ seed: SEED, done, shared, own, totals, differences, commands, exported, unequal }, null, 1));
for (const who of [...Object.values(people), carol]) await who.close();
