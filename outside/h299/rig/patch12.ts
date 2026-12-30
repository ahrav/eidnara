// Seat h299: the cure the README names for a rule that capture may not replace, the person's own mark: bun patch12.ts
import { readFileSync, writeFileSync } from "node:fs";
let st = readFileSync("stories.ts", "utf8");
const end = /\} as unknown as Record<string, Story>\);\s*$/;
if (!end.test(st)) throw new Error("anchor not found: stories end");
st = st.replace(
    end,
    `    s25: {
        title: "a rule of before the name, corrected under the name, and the old rule marked stale by hand",
        harnesses: ["pi", "opencode"],
        epochs: [
            { tag: "e1", name: null, do: ["say:zq25h0", "wait:10", "d:release:zq25d1", "read"] },
            { tag: "e2", name: A, do: ["read", "d:main:zq25d2", "mark:zq25d1", "read"] },
            { tag: "e3", name: A, do: ["read"] },
            { tag: "e4", name: null, do: ["read"] },
        ],
    },
} as unknown as Record<string, Story>);
`,
);
writeFileSync("stories.ts", st);
console.log("patched");
