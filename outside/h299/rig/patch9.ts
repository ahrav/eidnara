// Seat h299: how long after the answer OpenCode has to stay open for the last typed rule to be read: bun patch9.ts
import { readFileSync, writeFileSync } from "node:fs";
let st = readFileSync("stories.ts", "utf8");
const end = /\} as unknown as Record<string, Story>\);\s*$/;
if (!end.test(st)) throw new Error("anchor not found: stories end");
const one = (id: string, seconds: number): string => `    ${id}: {
        title: "a rule typed last, the harness closed ${seconds} s behind the answer, then a name",
        harnesses: ["opencode", "pi"],
        epochs: [
            { tag: "e1", name: null, do: ["say:zq19h0", "wait:12", "q:zq19q1"${seconds > 0 ? `, "wait:${seconds}"` : ""}] },
            { tag: "e2", name: A, do: ["status", "wait:10", "read"] },
        ],
    },
`;
st = st.replace(end, `${one("s19a", 0)}${one("s19b", 1)}${one("s19c", 2)}${one("s19d", 4)}${one("s19e", 8)}} as unknown as Record<string, Story>);\n`);
writeFileSync("stories.ts", st);
let s = readFileSync("story.ts", "utf8");
const from = `const allMarks: string[] = [...new Set(story.epochs.flatMap((e) => e.do.filter((a) => /^(c|w|n|say|mark):/.test(a)).map((a) => a.split(":")[1] as string)))];`;
if (!s.includes(from)) throw new Error("anchor not found: allMarks");
s = s.replace(from, from.replace("(c|w|n|say|mark)", "(c|w|n|q|say|mark)"));
writeFileSync("story.ts", s);
console.log("patched");
