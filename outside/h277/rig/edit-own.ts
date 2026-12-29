// The cells of a memory kept for one person: the person's name comes from the environment of the run (H277_PRINCIPAL),
// which the wrapper also writes into the user's file as `principal`. The host binds under that name, and the operator's
// erase names it, as the README asks for a memory kept for one principal.
import { readFileSync, writeFileSync } from "node:fs";
const swapIn = (file: string, pairs: Array<[string, string]>): void => {
    let t = readFileSync(file, "utf8");
    for (const [from, to] of pairs) {
        if (!t.includes(from)) throw new Error(`not found in ${file}: ${from.slice(0, 70)}`);
        t = t.replace(from, to);
    }
    writeFileSync(file, t);
};
swapIn("/data/tsw/tmp/h277.Cm7obu/rig/hands.ts", [
    [`export const erase = (key: string): Promise<string> => hostRun(["workspace", "erase-record", "--workspace", "any", "--directory", repo, "--key", key, "--operator", "op-h277"]);`,
     `export const PRINCIPAL = process.env.H277_PRINCIPAL;\nexport const erase = (key: string): Promise<string> => hostRun(["workspace", "erase-record", "--workspace", "any", "--directory", repo, "--key", key, "--operator", "op-h277", ...(PRINCIPAL ? ["--principal", PRINCIPAL] : [])]);`],
    [`principal: "me", host_session: "tools-h277"`, `principal: PRINCIPAL ?? "me", host_session: "tools-h277"`],
]);
swapIn("/data/tsw/tmp/h277.Cm7obu/rig/cells.ts", [
    [`    // ---- a rule marked stale ----`,
     `    // ---- a rule kept for one person (the user's file names a principal; run with H277_PRINCIPAL) ----\n    "own-correct-correct": { code: "oa", kind: "rule kept for one person", pair: "correct + correct (other words)", what: "the person's Pi types birch, the person's OpenCode types cedar", typed: true, setup: typedRules, acts: (w, i) => [w.piTyped(rule(i.topic, "birch")), w.ocTyped(rule(i.topic, "cedar"))] },\n    "own-erase-correct": { code: "ob", kind: "rule kept for one person", pair: "erase + correct", what: "operator erases with --principal, Pi types birch", typed: true, setup: typedRules, acts: (w, i) => [op(i.first), w.piTyped(rule(i.topic, "birch"))] },\n    "own-mark-correct": { code: "oc", kind: "rule kept for one person", pair: "mark (stale) + correct", what: "OpenCode marks stale, Pi types birch", typed: true, setup: typedRules, acts: (w, i) => [w.ocMark("mark_stale", i.first), w.piTyped(rule(i.topic, "birch"))] },\n    // ---- a rule marked stale ----`],
]);
console.log("changed");
