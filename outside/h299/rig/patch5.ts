// Seat h299: one more story, a name changed while the harness runs and a new session made inside the same process: bun patch5.ts
import { readFileSync, writeFileSync } from "node:fs";
let st = readFileSync("stories.ts", "utf8");
const end = /\} as unknown as Record<string, Story>\);\s*$/;
if (!end.test(st)) throw new Error("anchor not found: stories end");
st = st.replace(
    end,
    `    s17: {
        title: "a name changed while the harness runs, then a new session inside the same process",
        harnesses: ["pi", "opencode"],
        epochs: [
            { tag: "e1", name: A, keepOpen: true, do: ["c:zq17c1", "n:zq17n1", "read"] },
            { tag: "e2", name: B, daemon: "keep", session: "same", do: ["newsession", "read", "c:zq17c2", "read"] },
            { tag: "e3", name: B, session: "new", do: ["read"] },
        ],
    },
} as unknown as Record<string, Story>);
`,
);
writeFileSync("stories.ts", st);
console.log("patched");
