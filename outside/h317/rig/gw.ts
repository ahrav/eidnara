// Seat h317: a few lines to one `eidnara-host gateway`, as a host writes them, with each answer printed beside its
// time. bun gw.ts <scenario>. The handle of Bind's answer is put where a line holds HANDLE.
import { spawn } from "node:child_process";
import { createInterface } from "node:readline";
const S = "/data/tsw/tmp/h317.Qb7FF2";
const HOST = `${S}/inst/node_modules/@eidnara/host-linux-x64-gnu/payload/bin/eidnara-host`;
const scenario = process.argv[2] ?? "order";
const principal = process.argv[3] ?? "ben";
const child = spawn(HOST, ["gateway"], { env: { XDG_DATA_HOME: `${S}/d/team`, HOME: `${S}/h/ada`, PATH: "/usr/bin:/bin" }, stdio: ["pipe", "pipe", "pipe"] });
const t0 = Date.now();
const stamp = (): string => `+${String(Date.now() - t0).padStart(4, " ")} ms`;
const answers: Array<Record<string, unknown>> = [];
createInterface({ input: child.stdout }).on("line", (line) => {
    console.log(`${stamp()} < ${line.replace(/"handle":"([0-9a-f]{8})[0-9a-f]+"/, '"handle":"$1…"').slice(0, 700)}`);
    try { answers.push(JSON.parse(line)); } catch { /* not JSON */ }
});
const sleep = (ms: number): Promise<void> => new Promise((r) => setTimeout(r, ms));
let handle = "";
const write = (lines: string[]): void => {
    const text = lines.map((l) => l.replaceAll("HANDLE", handle)).join("\n") + "\n";
    for (const l of lines) console.log(`${stamp()} > ${l.replaceAll("HANDLE", `${handle.slice(0, 8)}…`)}`);
    child.stdin.write(text);
};
const until = async (n: number): Promise<void> => { for (let i = 0; i < 100 && answers.length < n; i++) await sleep(50); };
write([`{"bind":{"request_id":"b-1","versions":[2],"workspace":"quay","principal":"${principal}","host_session":"probe-${scenario}-${Date.now()}","sources":["memory","tide"],"operations":["find","read","reach","end"]}}`]);
await until(1);
handle = String(answers[0]?.handle ?? "");
write([`{"reach":{"request_id":"h-1","handle":"HANDLE","sources":[{"source":"tide","workspace":"tide"}]}}`]);
await until(2);
const find = (id: string): string => `{"find":{"request_id":"${id}","handle":"HANDLE","query":"release gate","sources":["memory","tide"],"limit":5,"deadline_ms":5000}}`;
const read = (id: string): string => `{"read":{"request_id":"${id}","handle":"HANDLE","source":"tide","key":"mem_29c0772f2604e0079554f4bf0669a64e","revision":1,"deadline_ms":5000}}`;
if (scenario === "order") {
    // Three lines in one write: a Find ahead of the end, the end of the source, a Find behind it.
    write([find("f-ahead"), `{"end":{"request_id":"e-1","handle":"HANDLE","source":"tide"}}`, find("f-behind")]);
    await until(5);
    write([`{"reach":{"request_id":"h-2","handle":"HANDLE","sources":[{"source":"tide","workspace":"tide"}]}}`]);
    await until(6);
    write([`{"end":{"request_id":"e-2","handle":"HANDLE","source":"tide"}}`, read("r-behind")]);
    await until(8);
    write([`{"end":{"request_id":"e-3","handle":"HANDLE"}}`]);
    await until(9);
    write([`{"end":{"request_id":"e-4","handle":"HANDLE"}}`, find("f-after-binding")]);
    await until(11);
    write([`{"bind":{"request_id":"b-2","versions":[2],"workspace":"quay","principal":"${principal}","host_session":"probe-again","sources":["memory","tide"],"operations":["find","read","reach","end"]}}`]);
    await until(12);
} else if (scenario === "typo") {
    // The one who takes back misspells the alias: tied for tide.
    write([`{"end":{"request_id":"e-typo","handle":"HANDLE","source":"tied"}}`]);
    await until(3);
    write([find("f-after-typo")]);
    await until(4);
} else if (scenario === "byhand") {
    // A person who was taken off the roster starts a gateway of their own, as any process of the daemon's user can.
    write([read("r-own")]);
    await until(3);
}
child.stdin.end();
await sleep(300);
process.exit(0);
