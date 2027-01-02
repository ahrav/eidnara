import { Scene, Gateway, content, short, sleep, standing } from "./lib.ts";
const root = process.argv[2];
const sc = new Scene(root);
console.log("start", JSON.stringify(sc.start().json?.reason), "pid", sc.daemonPid());
const g = new Gateway(sc, "g");
const b = await g.bind("ws-a", { operations: ["find", "read", "write", "capture", "infer"] });
console.log(JSON.stringify(b).slice(0, 300));
const cap = (form: object) => g.ask({ capture: { request_id: g.rid(), handle: g.handle, deadline_ms: 5000, ...form } });
console.log("offer", JSON.stringify(await cap({ offer: { parts: [{ id: "m1", by: "user", text: "Always name temporary files with the prefix zq17." }] } })));
let w: any;
for (let i = 0; i < 20; i++) { w = await cap({ work: {} }); if (w.outcome !== "idle" && w.outcome !== "unavailable") break; await sleep(300); }
console.log("SYSTEM-TAIL", w.system.slice(-2500)); console.log("PROMPT", w.prompt); console.log("REST", JSON.stringify({...w, system: undefined, prompt: undefined}));
await g.close();
console.log("stop", JSON.stringify(sc.stop().json?.reason));
