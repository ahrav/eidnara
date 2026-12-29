// Seat h293: stops the daemon of a cell that was kept and removes its data root: bun stop-cell.ts <lane> <port> <cell> [variant]
import { rmSync } from "node:fs";
import { eidnara, personEnv, S } from "./lib";
const [lane, port, cell] = process.argv.slice(2) as [string, string, string];
const V = process.env.H293_VARIANT ?? "";
const dataRoot = `${S}/d/${cell}`;
const env = personEnv({ name: lane, port: Number(port) }, dataRoot, `${S}/h${V}`, `${S}/c/${cell}`);
const said = eidnara(["daemon", "stop"], env, `${S}/w/${cell}/repo`).out;
console.log(said.split("\n").filter((l) => l.trim()).join(" | ").slice(0, 300));
if (/stopped/.test(said) && dataRoot.startsWith(`${S}/d/`) && cell.length > 0) {
    rmSync(dataRoot, { recursive: true, force: true });
    console.log(`removed ${dataRoot}`);
}
