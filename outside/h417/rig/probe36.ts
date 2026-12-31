// Seat h339: row 3.6 in a harness. gil's agent asks the memory tool twice, with three writes of another workspace
// between the two asks; what of the answer moved? bun probe36.ts <tag of a world whose root m runs>
import { World } from "./ctx";
import { checkout, endPeers, pi, S } from "./people";
const tag = process.argv[2] ?? "e1";
const w = new World(`${tag}`);
try {
    await w.root("m");
    const gil = await w.who("y:gil");
    const proj = checkout(`${S}/w/${tag}/globex-app`, gil.env);
    const s = await pi(gil, proj, `${tag}-36-gil`);
    const ask = async (): Promise<string> => (await s.prompt(`Call the tool eidnara_memory with: ${JSON.stringify({ action: "list" })}`)).replace(/\s+/g, " ").slice(0, 260);
    const create = async (text: string): Promise<string> => (await s.prompt(`Call the tool eidnara_memory with: ${JSON.stringify({ action: "create", category: "ARCHITECTURE", content: text })}`)).replace(/\s+/g, " ").slice(0, 200);
    console.log("first create:", await create("globex keeps its own counsel zq9g1"));
    console.log("list:", await ask());
    for (let i = 1; i <= 3; i += 1) console.log("acme's operator writes:", w.note("m", "acme", `count-${i}`, `acme writes note ${i} zq9c${i}`, "ann").out.slice(0, 70));
    console.log("list again:", await ask());
    console.log("second create:", await create("globex keeps a second counsel zq9g2"));
    const status = (await s.command("/eidnara-status")).join("\n");
    console.log("status lines with a count:", status.split("\n").filter((l) => /commit|knownAsOf|Memories|seq/i.test(l)).join(" | ").slice(0, 300));
    await s.quit();
} finally {
    endPeers();
}
process.exit(0);
