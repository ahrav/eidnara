// Seat h299: one more story, a session that has a block and is opened again under other names: bun patch8.ts
import { readFileSync, writeFileSync } from "node:fs";
let st = readFileSync("stories.ts", "utf8");
const end = /\} as unknown as Record<string, Story>\);\s*$/;
if (!end.test(st)) throw new Error("anchor not found: stories end");
st = st.replace(
    end,
    `    s18: {
        title: "a session that has a block, opened again under another name, under none, and under its own",
        harnesses: ["pi", "opencode"],
        epochs: [
            { tag: "e1", name: A, do: ["c:zq18c1", "n:zq18n1"] },
            { tag: "e2", name: A, do: ["say:zq18h2", "read"] },
            { tag: "e3", name: B, session: "resume:e2", do: ["read", "say:zq18h3", "read"] },
            { tag: "e4", name: null, session: "resume:e2", do: ["say:zq18h4", "read"] },
            { tag: "e5", name: A, session: "resume:e2", do: ["say:zq18h5", "read"] },
        ],
    },
} as unknown as Record<string, Story>);
`,
);
writeFileSync("stories.ts", st);
console.log("patched");
