// Seat h299: a control for the prototype, a session opened again in another folder (Pi alone): bun patch10.ts
import { readFileSync, writeFileSync } from "node:fs";
let s = readFileSync("story.ts", "utf8");
const swap = (from: string, to: string): void => {
    if (!s.includes(from)) throw new Error(`anchor not found: ${from.slice(0, 60)}`);
    s = s.replace(from, to);
};
swap("async function openHarness(harness: Harness, label: string, resume: boolean, from?: string): Promise<Open> {", "async function openHarness(harness: Harness, label: string, resume: boolean, from?: string, place: string = folder): Promise<Open> {");
swap("const pi = await PiSession.open(folder, env, record,", "const pi = await PiSession.open(place, env, record,");
swap("const oc = await OcSession.open(folder, env, record,", "const oc = await OcSession.open(place, env, record,");
swap(
    "open = await openHarness(harness, label, resume, (e.session ?? \"\").startsWith(\"resume:\") ? (e.session as string).slice(7) : undefined);",
    "const place = (e as { place?: string }).place === \"other\" ? `${work}/proj2` : folder;\n            if (place !== folder && !existsSync(place)) {\n                mkdirSync(place, { recursive: true });\n                run(\"bash\", [\"-c\", \"git init -q -b main . && echo '# other' > README.md && git add -A && git -c user.name=h299 -c user.email=h299@example.invalid commit -qm first\"], env, place);\n            }\n            open = await openHarness(harness, label, resume, (e.session ?? \"\").startsWith(\"resume:\") ? (e.session as string).slice(7) : undefined, place);",
);
writeFileSync("story.ts", s);
let st = readFileSync("stories.ts", "utf8");
const end = /\} as unknown as Record<string, Story>\);\s*$/;
if (!end.test(st)) throw new Error("anchor not found: stories end");
st = st.replace(
    end,
    `    s20: {
        title: "the control: a session opened again in another folder, the name as it was",
        harnesses: ["pi"],
        epochs: [
            { tag: "e1", name: A, do: ["c:zq20c1", "read"] },
            { tag: "e2", name: A, session: "resume:e1", place: "other", do: ["status", "c:zq20c2", "status"] },
        ],
    },
} as unknown as Record<string, Story>);
`,
);
writeFileSync("stories.ts", st);
console.log("patched");
