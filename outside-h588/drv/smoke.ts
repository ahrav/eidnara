// Smoke: bind a writer to ws-team, put two records, then a grantee of another workspace reaches it under the alias
// `team`, finds, reads, ends the alias and asks again. Prints every line sent and answered.
import { Gw } from "./gw";
import { bindLine, putLine, handleOf, grantee, findLine, readLine, endLine } from "./wire";

const root = process.argv[2];
const writer = new Gw(root, { tag: "smoke-writer" });
const bound = await writer.ask(
    bindLine({ workspace: "ws-team", principal: "alice", sources: ["memory"], operations: ["find", "read", "write"] }),
);
console.log("bind:", bound.line);
const handle = handleOf(bound);
for (const [i, text] of ["zorvath rule one: the staging password rotation is ninety days", "plain filler row"].entries()) {
    const a = await writer.ask(putLine(handle, `smoke-${i}`, text));
    console.log("put:", a.line);
}
writer.closeInput();
console.log("writer exit:", await writer.exit());

const { gw, handle: h, alias } = await grantee(root, { own: "ws-bob", granted: "ws-team", principal: "bob" });
const found = await gw.ask(findLine(h, "zorvath", [alias]));
console.log("find:", found.line);
const first = found.json.results[0];
const read = await gw.ask(readLine(h, alias, first.key, first.revision));
console.log("read:", read.line);
const ended = await gw.ask(endLine(h, alias));
console.log("end:", ended.line);
console.log("find behind:", (await gw.ask(findLine(h, "zorvath", [alias]))).line);
console.log("read behind:", (await gw.ask(readLine(h, alias, first.key, first.revision))).line);
console.log("find memory+team behind:", (await gw.ask(findLine(h, "zorvath", ["memory", alias]))).line);
gw.closeInput();
console.log("exit:", await gw.exit());
console.log("log:");
for (const l of gw.log()) console.log("  ", JSON.stringify(l));
