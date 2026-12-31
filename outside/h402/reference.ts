// Outside seat h402: the reference of the enumeration, written a second time and apart from the Rust test, to count
// the beginnings of a history by class. It runs no daemon: it says what the documents ask of a write, what Section
// 7.21 as it stands answers (a write that names nothing), and what the prototype's rule answers (a write that names
// what its host has shown), for hosts that name each result and for the plugins, which read nothing behind a pass
// that brought no answer.
//
// Run: bun reference.ts <requests>

type Shown = "Whole" | "Not" | "Cut";
type Step = "Says" | "CallsListed" | "CallsOther" | "BreaksOff";
type Said = "asked" | "ended" | "broke" | "listed" | "other";

const SHOWN: Shown[] = ["Whole", "Not", "Cut"];
const STEPS: Step[] = ["Says", "CallsListed", "CallsOther", "BreaksOff"];

/** Whether the step that answers `said` is a transient answer: a listed result waits until a step of the model ends behind it. */
function isAnAnswer(said: Said[]): boolean {
    let waits = false;
    for (const one of said) {
        if (one === "listed") waits = true;
        else if (one === "ended") waits = false;
    }
    return waits;
}

function step(said: Said[], taken: Step): void {
    if (taken === "Says") said.push("ended", "asked");
    else if (taken === "BreaksOff") said.push("broke", "asked");
    else said.push("ended", taken === "CallsListed" ? "listed" : "other");
}

function histories(requests: number): [Shown, Step][][] {
    let all: [Shown, Step][][] = [[]];
    for (let at = 0; at < requests; at += 1) {
        const longer: [Shown, Step][][] = [];
        for (const history of all)
            for (const shown of SHOWN)
                if (at > 0 || shown !== "Cut") for (const taken of STEPS) longer.push([...history, [shown, taken]]);
        all = longer;
    }
    return all;
}

const requests = Number(process.argv[2] ?? 3);
const asked = new Set<string>();
const count = new Map<string, number>();
const add = (key: string) => count.set(key, (count.get(key) ?? 0) + 1);

for (const history of histories(requests)) {
    const said: Said[] = ["asked"];
    let served: { rows: number; isCut: boolean } | undefined;
    history.forEach(([shown, taken], at) => {
        if (shown === "Whole") served = { rows: said.length, isCut: false };
        if (shown === "Cut") served = { rows: said.length - (said.at(-1) === "asked" ? 1 : 2), isCut: true };
        const key = JSON.stringify([history.slice(0, at), shown]);
        if (!asked.has(key)) {
            asked.add(key);
            const rows = served?.rows ?? 0;
            const answer = isAnAnswer(said);
            const waitedAtEnd = isAnAnswer(said.slice(0, rows));
            const listedBehind = said.slice(rows).includes("listed");
            const kind = answer ? "answer" : "other";
            add(`${shown} ${kind}`);
            // Section 7.21 as it stands: the newest committed window went to the array's end and a result waits there.
            const asItStands = served !== undefined && !served.isCut && waitedAtEnd;
            add(`${shown} ${kind} names-nothing ${asItStands ? "refused" : "taken"}`);
            const mayHide = waitedAtEnd || listedBehind;
            add(`${shown} ${kind} names-each ${mayHide ? "refused" : "taken"}`);
            const plugin = shown === "Not" || mayHide;
            add(`${shown} ${kind} as-a-plugin ${plugin ? "refused" : "taken"}`);
            if (!answer && mayHide) {
                const why = waitedAtEnd && listedBehind ? "both" : waitedAtEnd ? "a wait at the shown end, answered behind it" : "a listed result behind the shown end, answered behind it";
                add(`${shown} other refused because: ${why}`);
            }
        }
        step(said, taken);
    });
}

console.log(`requests ${requests}: ${histories(requests).length} histories, ${asked.size} beginnings`);
for (const key of [...count.keys()].sort()) console.log(`${String(count.get(key)).padStart(7)}  ${key}`);
