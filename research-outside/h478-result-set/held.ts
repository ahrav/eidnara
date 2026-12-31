// Outside seat h478: what a host does with a held Find result, by the contract's client rules (the rule "For a task
// that will start again" and the example `resumed_task` of the conformance crate): a Read of each saved pair, a follow
// of `changed` at most three times, and a new Find by the saved query behind `missing` or content marked `outdated`.
import type { Called, Gateway } from "./rig";

export interface Pair {
    key: string;
    revision: number;
}

export interface Refreshed {
    /** The word that the first Read of each held pair answered. */
    words: string[];
    /** The pairs the host goes on with behind its follows, in held order; a pair that read `missing` is left out. */
    used: Pair[];
    /** Whether a Read told the host of anything: `changed`, `missing`, or content marked `outdated`. */
    told: boolean;
    /** Whether the rule sends the host to a new Find: a pair read `missing`, or content marked `outdated`. */
    findsAgain: boolean;
    reads: number;
    ms: number;
    sent: number;
    received: number;
    answers: unknown[];
}

const MAX_FOLLOWS = 3;

export async function refresh(gateway: Gateway, held: Pair[]): Promise<Refreshed> {
    const out: Refreshed = {
        words: [],
        used: [],
        told: false,
        findsAgain: false,
        reads: 0,
        ms: 0,
        sent: 0,
        received: 0,
        answers: [],
    };
    for (const pair of held) {
        let { key, revision } = pair;
        let first = "";
        for (let follow = 0; follow <= MAX_FOLLOWS; follow++) {
            const read: Called = await gateway.read(key, revision);
            out.reads++;
            out.ms += read.ms;
            out.sent += read.sent;
            out.received += read.received;
            out.answers.push(read.answer);
            const word = read.answer.outcome as string;
            if (follow === 0) first = word;
            if (word === "content") {
                out.used.push({ key, revision });
                if (read.answer.provenance?.label === "outdated") {
                    out.told = true;
                    out.findsAgain = true;
                }
                break;
            }
            if (word === "changed") {
                out.told = true;
                key = read.answer.key;
                revision = read.answer.revision;
                continue;
            }
            out.told = true;
            if (word === "missing") out.findsAgain = true;
            break;
        }
        out.words.push(first);
    }
    return out;
}

export function pairsOf(found: Called): Pair[] {
    return (found.answer.results as Pair[]).map(({ key, revision }) => ({ key, revision }));
}

export function same(a: Pair[], b: Pair[]): boolean {
    return a.length === b.length && a.every((pair, at) => pair.key === b[at].key && pair.revision === b[at].revision);
}

export function sameSet(a: Pair[], b: Pair[]): boolean {
    const names = (pairs: Pair[]) => pairs.map((pair) => `${pair.key}@${pair.revision}`).sort().join(" ");
    return names(a) === names(b);
}
