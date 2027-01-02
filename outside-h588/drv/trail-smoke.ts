// The prototype's log beside the tip's for the same lines: a Find of `team`, a Read of it, a Find of memory and team,
// the `end` of `team`, and the same three behind it.
import { grantee, findLine, readLine, endLine } from "./wire";
const root = "/data/tsw/tmp/h588.M4aabc/d1";
for (const [name, bin, env] of [
    ["tip", undefined, undefined],
    ["prototype, trail off", "/data/tsw/tmp/h588.M4aabc/bin/eidnara-host-trail", undefined],
    ["prototype, trail on", "/data/tsw/tmp/h588.M4aabc/bin/eidnara-host-trail", { EIDNARA_GATEWAY_TRAIL: "1" }],
] as const) {
    const g = await grantee(root, { own: "ws-bob", granted: "ws-arch", principal: "bob", tag: "trail-smoke", bin, env });
    const found = await g.gw.ask(findLine(g.handle, "zorvath", [g.alias], "find-team"));
    const first = found.json.results[0];
    await g.gw.ask(readLine(g.handle, g.alias, first.key, first.revision, "read-team"));
    await g.gw.ask(findLine(g.handle, "zorvath", ["memory", g.alias], "find-memory-team"));
    await g.gw.ask(endLine(g.handle, g.alias, "end-team"));
    await g.gw.ask(findLine(g.handle, "zorvath", [g.alias], "find-team-behind"));
    await g.gw.ask(readLine(g.handle, g.alias, first.key, first.revision, "read-team-behind"));
    await g.gw.ask(findLine(g.handle, "zorvath", ["memory", g.alias], "find-memory-team-behind"));
    g.gw.closeInput();
    await g.gw.exit();
    console.log(`== ${name}`);
    for (const l of g.gw.log()) console.log(JSON.stringify(l));
}
