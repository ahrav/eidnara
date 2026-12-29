// Seat h252: a summarizer that quotes no message (the file "plainsummary" in the peer's directory), and a step that sets a flag file.
import { readFileSync, writeFileSync } from "node:fs";
const edit = (file: string, from: string, to: string): void => {
    const t = readFileSync(file, "utf8");
    if (!t.includes(from)) throw new Error(`${file}: not found: ${from.slice(0, 60)}`);
    writeFileSync(file, t.replace(from, to));
};
edit("/data/tsw/tmp/h252.y1G6YZ/rig/peer.ts", 'const text = esc(group.map(([, , x]) => x.slice(0, 60)).join("; ").slice(0, 160));', 'const text = existsSync(join(DIR, "plainsummary")) ? "The user asked about several modules and the agent described each." : esc(group.map(([, , x]) => x.slice(0, 60)).join("; ").slice(0, 160));');
edit("/data/tsw/tmp/h252.y1G6YZ/rig/steps.ts", "        } else if (step.daemon) {", "        } else if (typeof step.peerFlag === \"string\") {\n            writeFileSync(`${S}/peer-${lane.name}/${step.peerFlag}`, \"1\");\n            steps.push({ session: session.name, step: `the scripted model's flag ${step.peerFlag} is set`, at: now() });\n        } else if (step.daemon) {");
console.log("patched");
