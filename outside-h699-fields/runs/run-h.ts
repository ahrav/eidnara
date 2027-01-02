// run-h.ts: one Find over two scopes (the binding's own records and the workspace's), held against a ledger of this seat's
// own: every record that a reader may see, ranked as the contract states for this build (more distinct terms first, then
// the newest first), cut at the limit. Records of the two people, of a third, and of a second workspace under equal names
// are written in one random order; each is one commit. (host.sh; the matching walk is the one of #2799.)
import { writeFileSync } from "node:fs";
import { Gateway, sleep } from "./gw";

const OUT = "/data/tsw/tmp/h699.wuYfzp/run";
const OPS = ["find", "read", "write", "capture", "infer"];
const SEED = Number(process.argv[2] ?? 699);
const COUNT = Number(process.argv[3] ?? 120);
const WS = `ws-h699-h${SEED}`;
const OTHER = `ws-h699-h${SEED}-other`;
const WORDS = ["kolvar", "menith", "sardox", "tulpen", "virexa", "wobnar"];

let state = SEED >>> 0;
const random = (below: number) => {
    state = (Math.imul(state, 1664525) + 1013904223) >>> 0;
    return Math.floor((state / 2 ** 32) * below);
};

const quiet = { log: console.log };
console.log = () => undefined;
const people = {
    alice: await Gateway.bind("alice", { versions: [1, 2], workspace: WS, principal: "alice", host_session: "h-a", operations: OPS }),
    bob: await Gateway.bind("bob", { versions: [1, 2], workspace: WS, principal: "bob", host_session: "h-b", operations: OPS }),
    dora: await Gateway.bind("dora", { versions: [1, 2], workspace: WS, principal: "dora", host_session: "h-d", operations: OPS }),
    carol: await Gateway.bind("carol-v1", { versions: [1], workspace: WS, principal: "carol", host_session: "h-c", operations: ["find", "read"] }),
    alice_elsewhere: await Gateway.bind("alice-elsewhere", { versions: [1, 2], workspace: OTHER, principal: "alice", host_session: "h-a", operations: OPS }),
};

/** The scripted reading: the part's whole text as the user's own statement. */
async function capture(who: Gateway, text: string, id: string): Promise<void> {
    await who.capture({ offer: { parts: [{ id, by: "user", text }] } }, true);
    for (let tries = 0; tries < 50; tries += 1) {
        const work = await who.capture({ work: {} }, true);
        if (work.outcome !== "work") {
            await sleep(100);
            continue;
        }
        const { messages } = JSON.parse(work.prompt) as { messages: { id: string; text: string }[] };
        const decisions = messages.map((message) => ({
            message_id: message.id,
            memories: [{ category: "PROJECT_RULES", content: message.text, quote: message.text, speaker: "user", lifetime: "lasting" }],
        }));
        await who.capture({ result: { work_id: work.work_id, output: JSON.stringify({ version: 1, decisions }) } }, true);
        return;
    }
    throw new Error(`no work for ${id}`);
}

type Kind = "shared" | "alice" | "bob" | "dora" | "other_shared" | "other_alice";
const KINDS: Kind[] = ["shared", "shared", "alice", "alice", "bob", "dora", "other_shared", "other_alice"];
const ledger: { at: number; token: string; kind: Kind; terms: string[]; text: string }[] = [];
for (let at = 0; at < COUNT; at += 1) {
    const kind = KINDS[random(KINDS.length)] as Kind;
    const terms = [...new Set(Array.from({ length: 1 + random(3) }, () => WORDS[random(WORDS.length)] as string))];
    const token = `rec${String(at).padStart(4, "0")}`;
    const text = `${terms.join(" ")} ${token}.`;
    ledger.push({ at, token, kind, terms, text });
    const put = { put: { content: { category: "PROJECT_RULES", summary: text, rationale: "" } } };
    /** A write that did not take effect ends the run: the ledger would no longer hold what the store holds. */
    const written = async (who: Gateway) => {
        const answer = await who.write(put, `h-${SEED}-${at}`);
        if (answer.outcome !== "written") throw new Error(`record ${at} was not written: ${JSON.stringify(answer)}`);
    };
    if (kind === "shared") await written(random(2) ? people.alice : people.bob);
    else if (kind === "other_shared") await written(people.alice_elsewhere);
    else if (kind === "other_alice") await capture(people.alice_elsewhere, text, `p${at}`);
    else await capture(people[kind], text, `p${at}`);
}

/** The token of each result of a Find, by a Read of its pair. */
const tokenOf = new Map<string, string>();
async function tokens(who: Gateway, results: { key: string; revision: number }[]): Promise<string[]> {
    const out: string[] = [];
    for (const { key, revision } of results) {
        let token = tokenOf.get(key);
        if (token === undefined) {
            const read = await who.read(key, revision);
            token = /rec\d{4}/.exec(read.content?.summary ?? "")?.[0] ?? `unread:${read.outcome}`;
            tokenOf.set(key, token);
        }
        out.push(token);
    }
    return out;
}

const queries: string[][] = [];
for (const word of WORDS) queries.push([word]);
for (let first = 0; first < WORDS.length; first += 1) for (let second = first + 1; second < WORDS.length; second += 2) queries.push([WORDS[first] as string, WORDS[second] as string]);
queries.push(["kolvar", "menith", "sardox"], ["tulpen", "virexa", "wobnar", "kolvar"]);
const LIMITS = [1, 3, 8, 32];
const readers: [string, Gateway, Kind[]][] = [
    // With H699_MUTANT=1 the ledger is wrong on purpose (it counts dora's records as alice's to see), so that the run shows that a difference is seen.
    ["alice", people.alice, process.env.H699_MUTANT === "1" ? ["shared", "alice", "dora"] : ["shared", "alice"]],
    ["bob", people.bob, ["shared", "bob"]],
    ["carol-v1", people.carol, ["shared"]],
];
const totals = { finds: 0, equal: 0, incomplete: 0, of_another: 0 };
const differences: unknown[] = [];
for (const [name, who, sees] of readers) {
    const visible = ledger.filter(({ kind }) => sees.includes(kind));
    for (const query of queries) {
        const expected = visible
            .map((record) => ({ ...record, held: query.filter((term) => record.terms.includes(term)).length }))
            .filter(({ held }) => held > 0)
            .sort((left, right) => right.held - left.held || right.at - left.at);
        for (const limit of LIMITS) {
            const found = await who.find(query.join(" "), limit);
            const got = await tokens(who, found.results ?? []);
            const want = expected.slice(0, limit).map(({ token }) => token);
            totals.finds += 1;
            const report = found.sources?.[0] ?? {};
            if (report.outcome !== "complete" || report.freshness !== "current") totals.incomplete += 1;
            const kinds = got.map((token) => ledger.find((record) => record.token === token)?.kind ?? "unknown");
            totals.of_another += kinds.filter((kind) => !sees.includes(kind as Kind)).length;
            if (JSON.stringify(got) === JSON.stringify(want)) totals.equal += 1;
            else differences.push({ reader: name, query, limit, got, want, report });
        }
    }
}
console.log = quiet.log;
const written = Object.fromEntries(KINDS.filter((kind, at) => KINDS.indexOf(kind) === at).map((kind) => [kind, ledger.filter((record) => record.kind === kind).length]));
console.log(JSON.stringify({ seed: SEED, records: COUNT, written, queries: queries.length, limits: LIMITS, readers: readers.length, totals, first_differences: differences.slice(0, 5) }, null, 1));
writeFileSync(`${OUT}/run-h-${SEED}.json`, JSON.stringify({ seed: SEED, ledger, totals, differences }, null, 1));
for (const who of Object.values(people)) await who.close();
