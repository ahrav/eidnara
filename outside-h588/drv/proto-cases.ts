// The three cases that decide the prototype, through the real binaries: the answers of the tip's gateway and of the
// prototype's to the same lines, written in one write. The first line of each case is a Find of the big workspace
// alone, which is in work while the gateway reads the lines behind it.
import { Gw } from "./gw";
import { bindLine, reachLine, handleOf, findLine, readLine, endLine } from "./wire";

const root = "/data/tsw/tmp/h588.M4aabc/d1";
const bins: [string, string | undefined][] = [
    ["tip", undefined],
    ["prototype", "/data/tsw/tmp/h588.M4aabc/bin/eidnara-host-proto"],
];
const short = (line: string) => line.replace(/"label":"inferred","provenance":\{[^}]*\}/g, "…").replace(/mem_([0-9a-f]{6})[0-9a-f]+/g, "mem_$1…");

async function bound(bin: string | undefined, operations: string[]) {
    const gw = new Gw(root, { tag: "cases", bin });
    const handle = handleOf(
        await gw.ask(bindLine({ workspace: "ws-arch", principal: "bob", sources: ["memory", "team", "shop"], operations })),
    );
    const reached = await gw.ask(reachLine(handle, { team: "ws-big", shop: "ws-team" }));
    if (reached.json?.outcome !== "reached") throw new Error(reached.line);
    const found = await gw.ask(findLine(handle, "zorvath", ["team"], "warm"));
    return { gw, handle, key: found.json.results[0].key as string, revision: found.json.results[0].revision as number };
}

async function run(name: string, operations: string[], lines: (h: string, key: string, revision: number) => object[]) {
    console.log(`\n## ${name}`);
    for (const [label, bin] of bins) {
        const b = await bound(bin, operations);
        const sent = lines(b.handle, b.key, b.revision);
        const have = b.gw.answers.length;
        const w = b.gw.send(sent);
        await b.gw.until(have + sent.length, 30000);
        console.log(`-- ${label}`);
        for (const a of b.gw.answers.slice(have)) console.log(`${(a.at - w.before).toFixed(1).padStart(7)} ms  ${short(a.line).slice(0, 330)}`);
        b.gw.closeInput();
        await b.gw.exit();
    }
}

const all = ["find", "read", "reach", "end"];
await run("1. a line that names the ended source and another one", all, (h, key, revision) => [
    findLine(h, "zorvath", ["team"], "in-work"),
    findLine(h, "zorvath", ["memory", "team", "shop"], "mixed-ahead"),
    findLine(h, "zorvath", ["team"], "team-alone-ahead"),
    readLine(h, "team", key, revision, "read-ahead"),
    endLine(h, "team", "end-team"),
    findLine(h, "zorvath", ["memory", "team", "shop"], "mixed-behind"),
]);
await run("2a. an `end` under another handle behind the lines", all, (h, key, revision) => [
    findLine(h, "zorvath", ["team"], "in-work"),
    findLine(h, "zorvath", ["team"], "ahead"),
    endLine("0000000000000000000000000000000000000000000000000000000000000000", "team", "end-other-handle"),
    findLine(h, "zorvath", ["team"], "behind"),
]);
await run("2b. an `end` on a binding whose Bind listed no `end`", ["find", "read", "reach"], (h, key, revision) => [
    findLine(h, "zorvath", ["team"], "in-work"),
    findLine(h, "zorvath", ["team"], "ahead"),
    endLine(h, "team", "end-not-listed"),
    findLine(h, "zorvath", ["team"], "behind"),
]);
await run("2c. an `end` of a name that the binding does not list, and one of `memory`", all, (h, key, revision) => [
    findLine(h, "zorvath", ["team"], "in-work"),
    findLine(h, "zorvath", ["team"], "ahead"),
    endLine(h, "tema", "end-typo"),
    endLine(h, "memory", "end-memory"),
    findLine(h, "zorvath", ["team"], "behind"),
]);
await run("3a. two `end`s in a row, of two aliases", all, (h, key, revision) => [
    findLine(h, "zorvath", ["team"], "in-work"),
    findLine(h, "zorvath", ["memory", "team", "shop"], "ahead-of-both"),
    endLine(h, "team", "end-team"),
    endLine(h, "shop", "end-shop"),
    findLine(h, "zorvath", ["memory", "team", "shop"], "behind-both"),
]);
await run("3b. an alias's `end`, a line, the binding's `end` twice, a line", all, (h, key, revision) => [
    findLine(h, "zorvath", ["team"], "in-work"),
    findLine(h, "zorvath", ["memory", "team"], "ahead-of-both"),
    endLine(h, "team", "end-team"),
    findLine(h, "zorvath", ["memory", "team"], "between"),
    endLine(h, undefined, "end-binding"),
    endLine(h, undefined, "end-binding-again"),
    findLine(h, "zorvath", ["memory"], "behind-all"),
]);
