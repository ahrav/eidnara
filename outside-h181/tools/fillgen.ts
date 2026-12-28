// fillgen.ts DATA_ROOT BIN N SEED [WORKSPACE]: writes N made-up memories into one unmapped workspace through the
// gateway's prototype `write` (put), for the scale runs of seat h181. Nine records of ten hold one or two made-up
// tokens of their own beside common words; one of ten holds common words alone.
import { Gw } from "./gw.ts";

const [dataRoot, bin, count, seedText, workspace = "ws-scale"] = process.argv.slice(2) as [string, string, string, string, string?];
let state = Number(seedText) >>> 0;
const random = (): number => {
    state = (state + 0x6d2b79f5) >>> 0;
    let t = state;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
};
const pick = <T>(list: readonly T[]): T => list[Math.floor(random() * list.length)] as T;
const COMMON = "the a of to in on for with from by at is are was be keep never always every each all no not only when before after until under over between service worker queue cache store index table column row key value limit batch job task owner team rule name prefix suffix file path region cluster node replica shard tenant port deploy test review module config timeout retry schema log metric alert build release branch merge client server request answer error budget window stage canary nightly weekly daily export import report digest list bucket topic stream route proxy gateway ledger journal relay mirror engine loader router reader writer runs holds reads writes sends takes needs uses owns names calls checks drops moves ships rotates listens rebuilds formats lints".split(" ");
const SYLLABLES = "zor vek im qua bry nol tes rin dax ulm pav kel sho fen gar hib jut lom nyx orr pim quo rav sib tud uvo wex yar zim bax cul dro".split(" ");
const rare = (): string => pick(SYLLABLES) + pick(SYLLABLES) + pick(SYLLABLES);
const words = (n: number): string => Array.from({ length: n }, () => pick(COMMON)).join(" ");
const CATEGORIES = ["PROJECT_RULES", "ARCHITECTURE", "CONSTRAINTS", "CONFIG_VALUES", "NAMING"];
const text = (i: number): string => {
    const kind = random();
    if (kind < 0.1) return `${words(5 + Math.floor(random() * 5))}.`;
    if (kind < 0.55) return `The ${rare()} ${words(2)} ${words(3)} ${100 + Math.floor(random() * 9000)} ${words(2)}.`;
    return `The ${rare()} ${words(3)} the ${rare()} ${words(3)}.`;
};
const gw = new Gw(dataRoot, bin);
const bound = await gw.bind({ versions: [1, 2], workspace, principal: "p-gen", host_session: `gen-${seedText}`, sources: ["memory"], operations: ["find", "read", "write"] });
const started = performance.now();
const outcomes: Record<string, number> = {};
for (let i = 0; i < Number(count); i++) {
    const { answer } = await gw.call("write", { handle: bound.handle, write_id: `gen-${seedText}-${i}`, deadline_ms: 5000, put: { category: pick(CATEGORIES), summary: text(i), rationale: "" } });
    const word = String(answer.outcome ?? answer.refusal);
    outcomes[word] = (outcomes[word] ?? 0) + 1;
}
await gw.close();
console.log(JSON.stringify({ count: Number(count), outcomes, ms: Math.round(performance.now() - started) }));
