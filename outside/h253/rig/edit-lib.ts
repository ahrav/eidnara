// Seat h253's changes to h229's lib.ts: a person is a HOME of its own (no lane), Pi's RPC commands are open, OpenCode's own compaction can be asked.
import { readFileSync, writeFileSync } from "node:fs";
let t = readFileSync("lib.ts", "utf8");
const rep = (a: string, b: string): void => {
    if (!t.includes(a)) throw new Error(`not found: ${a.slice(0, 60)}`);
    t = t.replace(a, b);
};
const from = t.indexOf("export interface Lane {");
const to = t.indexOf("export interface PeerRecord {");
t = `${t.slice(0, from)}const PORTS: Record<string, number> = { p1: 18531, p2: 18532, p3: 18533, o1: 18541, o2: 18542, o3: 18543 };
export const peerDir = (person: string): string => \`\${S}/peer-\${person}\`;
export const homeOf = (person: string): string => \`\${S}/\${person}\`;

/** The person's environment, written out whole, as rig/env.sh gives it to a shell: nothing of the seat's own session reaches a harness. */
export function personEnv(person: string, withInstall = true): Record<string, string> {
    const home = homeOf(person);
    mkdirSync(\`\${S}/t/\${person}\`, { recursive: true });
    return {
        HOME: home,
        PATH: \`/opt/node/line-24/bin:\${withInstall ? \`\${home}/eidnara-install/node_modules/.bin:\` : ""}\${S}/g/bin:/usr/local/bin:/usr/bin:/bin\`,
        TERM: "xterm-256color",
        LANG: "C.UTF-8",
        TMPDIR: \`\${S}/t/\${person}\`,
        AWS_ACCESS_KEY_ID: "AKIDH253SCRIPTEDONLY",
        AWS_SECRET_ACCESS_KEY: "h253/scripted+only/secret",
        AWS_REGION: "us-east-1",
        HTTPS_PROXY: \`http://127.0.0.1:\${PORTS[person]}\`,
        NODE_EXTRA_CA_CERTS: \`\${S}/peer-\${person}/cert.pem\`,
    };
}

export function setCell(person: string, label: string): void {
    writeFileSync(\`\${peerDir(person)}/cell\`, label);
}

${t.slice(to)}`;
rep("export function peerRecords(lane: Lane, label: string): PeerRecord[] {\n    const file = `${peerDir(lane)}/logs/${label}.jsonl`;", "export function peerRecords(person: string, label: string): PeerRecord[] {\n    const file = `${peerDir(person)}/logs/${label}.jsonl`;");
rep("    host?: string;\n}", "    host?: string;\n    bytes?: number;\n    messages?: number;\n    marks?: Record<string, number>;\n    toolNames?: string[];\n    cut?: { system?: string; tools?: string[]; lastUser?: string; messages?: Array<{ role: string; kinds: string; chars: number; head: string; marks: string[]; hasSummary: boolean; memory?: string }> };\n}");
rep("    private send(type: string, params: Record<string, unknown>, timeoutMs: number): Promise<Record<string, unknown>> {", "    /** One RPC command of Pi's own, as a client sends it. */\n    rpc(type: string, params: Record<string, unknown> = {}, timeoutMs = 120_000): Promise<Record<string, unknown>> {\n        return this.send(type, params, timeoutMs);\n    }\n\n    private send(type: string, params: Record<string, unknown>, timeoutMs: number): Promise<Record<string, unknown>> {");
rep("    /** One of the product's commands; its answer comes", "    /** OpenCode's own compaction of this session, as `/compact` asks it. */\n    async compact(timeoutMs = 180_000): Promise<string> {\n        let raw: string;\n        let status = 0;\n        try {\n            const response = await fetch(`${this.url}/session/${this.id}/summarize`, { method: \"POST\", headers: { \"content-type\": \"application/json\" }, body: JSON.stringify({ providerID: \"amazon-bedrock\", modelID: MODEL }), signal: AbortSignal.timeout(timeoutMs) });\n            status = response.status;\n            raw = await response.text();\n        } catch (error) {\n            raw = `NO ANSWER: ${String(error).slice(0, 300)}`;\n        }\n        appendFileSync(this.record, `${JSON.stringify({ at: now(), compact: true, status, answer: raw.slice(0, 4000) })}\\n`);\n        return `${status} ${raw.slice(0, 1500)}`;\n    }\n\n    /** The session's messages as OpenCode's server lists them. */\n    async messages(): Promise<Array<{ info?: Record<string, unknown>; parts?: Array<Record<string, unknown>> }>> {\n        const response = await fetch(`${this.url}/session/${this.id}/message`, { signal: AbortSignal.timeout(60_000) });\n        return (await response.json()) as Array<{ info?: Record<string, unknown>; parts?: Array<Record<string, unknown>> }>;\n    }\n\n    /** One of the product's commands; its answer comes");
rep("export const HOST_BIN = `${S}/i/node_modules/@eidnara/host-linux-x64-gnu/payload/bin/eidnara-host`;", "export const HOST_BIN = (person: string): string => `${S}/${person}/eidnara-install/node_modules/@eidnara/host-linux-x64-gnu/payload/bin/eidnara-host`;");
const tm = t.indexOf("/** The tool mode as a host with tools alone runs it");
t = t.slice(0, tm);
writeFileSync("lib.ts", t);
console.log("lib.ts rewritten", t.length);
