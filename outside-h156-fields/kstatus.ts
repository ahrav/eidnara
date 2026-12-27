import { open } from "./lib";
const s = await open("pi", `h156-status-${Date.now()}`);
const r = await s.call({ method: "status" });
console.log(JSON.stringify(r.kernel));
console.log(JSON.stringify(await s.call({ method: "memory.capture.status" })));
await s.close();
process.exit(0);
