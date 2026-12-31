// gw.ts: seat h411's driver of a real `eidnara-host gateway` process, by the lines of docs/portable-contract.md.
//
//   bun gw.ts <eidnara-host> <data root> <principal> <project dir or -> '<json array of requests>'
//
// It starts one gateway, sends a Bind of version 2 that lists find, read and write for `memory` (mapped to the project
// where one is given), and then each request with the binding's handle put in. A request is the object of a line
// without `handle`, as {"write":{"request_id":"w1","source":"memory","write_id":"lamp","deadline_ms":5000,"put":{...}}}.
// One JSON line an answer on standard output. A new process is a host and a gateway started again.
const [hostBin, root, principal, project, requestsJson] = process.argv.slice(2);
const HOME = process.env.HOME as string;
const S = (await Bun.file(`${HOME}/research/outside/scratch-path.txt`).text()).trim();
const gateway = Bun.spawn([hostBin, "gateway"], {
    env: {
        PATH: "/usr/bin:/bin",
        HOME: `${S}/home`,
        XDG_CONFIG_HOME: `${S}/cfg`,
        XDG_DATA_HOME: root,
    },
    stdin: "pipe",
    stdout: "pipe",
    stderr: "pipe",
});
const reader = gateway.stdout.getReader();
const decoder = new TextDecoder();
let held = "";
async function line(): Promise<string> {
    for (;;) {
        const at = held.indexOf("\n");
        if (at >= 0) {
            const text = held.slice(0, at);
            held = held.slice(at + 1);
            return text;
        }
        const { value, done } = await reader.read();
        if (done) return held.length > 0 ? held : `{"ended":true}`;
        held += decoder.decode(value);
    }
}
function send(object: unknown) {
    gateway.stdin.write(`${JSON.stringify(object)}\n`);
    gateway.stdin.flush();
}
send({
    bind: {
        request_id: "bind",
        versions: [2],
        workspace: "ws-h411",
        principal,
        host_session: "gw-session",
        sources: ["memory"],
        operations: ["find", "read", "write"],
        ...(project === "-" ? {} : { directory: project, existing_project: true }),
    },
});
const bound = JSON.parse(await line()) as { handle?: string };
if (bound.handle === undefined) {
    console.log(JSON.stringify({ bind: bound }));
} else {
    for (const request of JSON.parse(requestsJson) as Record<string, Record<string, unknown>>[]) {
        const [[word, body]] = Object.entries(request);
        send({ [word]: { ...body, handle: bound.handle } });
        console.log(await line());
    }
}
gateway.stdin.end();
await gateway.exited;
process.exit(0);
