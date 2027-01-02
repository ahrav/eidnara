// The answer, word for word, of a gateway that stands to a Find written behind an archive's exit, and behind the restore.
import { grantee, findLine } from "./wire";
import { BIN, envOf } from "./gw";
const root = "/data/tsw/tmp/h588.M4aabc/d1";
const g = await grantee(root, { own: "ws-bob", granted: "ws-arch", principal: "bob", tag: "archive-line" });
const run = (act: string) => Bun.spawnSync([BIN, "workspace", act, "--workspace", "ws-arch", "--operator", "h588"], { env: envOf(root), stdin: "ignore" });
console.log("before:", (await g.gw.ask(findLine(g.handle, "zorvath", [g.alias], "before"))).line.slice(0, 160));
console.log("archive:", run("archive").stdout.toString().trim());
console.log("behind the archive:", (await g.gw.ask(findLine(g.handle, "zorvath", [g.alias], "behind"))).line);
console.log("behind, memory and alias:", (await g.gw.ask(findLine(g.handle, "zorvath", ["memory", g.alias], "behind-both"))).line.slice(0, 400));
console.log("restore:", run("restore").stdout.toString().trim());
console.log("behind the restore:", (await g.gw.ask(findLine(g.handle, "zorvath", [g.alias], "restored"))).line.slice(0, 160));
g.gw.closeInput();
await g.gw.exit();
for (const l of g.gw.log()) console.log(JSON.stringify(l));
