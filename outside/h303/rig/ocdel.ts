// Seat h303: one OpenCode session deleted through a running server of OpenCode's, as its terminal's delete does. bun ocdel.ts <person> <session id>
import { sleep } from "./lib";
import { open } from "./sess";
const [person, id] = process.argv.slice(2) as [string, string];
const s = await open(person, "ocdel");
const response = await fetch(`${s.oc?.url}/session/${id}`, { method: "DELETE" });
console.log(`DELETE /session/${id}: ${response.status} ${(await response.text()).slice(0, 100)}`);
await sleep(4000);
await s.quit();
process.exit(0);
