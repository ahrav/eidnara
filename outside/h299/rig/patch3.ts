// Seat h299: the third round's changes to the rig, applied once: bun patch3.ts
import { readFileSync, writeFileSync } from "node:fs";
const must = (text: string, anchor: string, name: string): void => {
    if (!text.includes(anchor)) throw new Error(`anchor not found: ${name}`);
};
let t = readFileSync("lib.ts", "utf8");
const a = `    async quit(timeoutMs = 30_000): Promise<void> {
        if (this.child.exitCode !== null || this.child.signalCode !== null) return;`;
must(t, a, "pi quit");
t = t.replace(
    a,
    `    /** The /new of Pi inside the running process; answers with the state of the new session. */
    async newSession(): Promise<Record<string, unknown>> {
        await this.send("new_session", {}, 60_000);
        return this.send("get_state", {}, 60_000);
    }

${a}`,
);
const b = `    /** The person deletes the session in OpenCode, as its list does: DELETE /session/<id>. */`;
must(t, b, "oc remove");
t = t.replace(
    b,
    `    /** A new session on the running server, as the /new of the terminal makes one. */
    async newSession(): Promise<string> {
        const made = (await (await fetch(\`\${this.url}/session\`, { method: "POST", headers: { "content-type": "application/json" }, body: "{}" })).json()) as { id?: string };
        this.id = made.id ?? "";
        return this.id;
    }

${b}`,
);
writeFileSync("lib.ts", t);

let s = readFileSync("story.ts", "utf8");
const k = `    } else if (kind === "n") {`;
must(s, k, "act n");
s = s.replace(
    k,
    `    } else if (kind === "q") {
        // A rule typed as the last thing before the harness is closed: no wait for its capture.
        const answer = await open.prompt(\`We always keep the zqwalk rule \${arg} in mind.\`);
        seen.push({ ...base, answer: short(answer, 200), onDisk: ownerLine(root, arg), ms: Date.now() - t });
    } else if (kind === "newsession") {
        if (open.pi) {
            const state = (await open.pi.newSession()) as { data?: { sessionId?: string; sessionFile?: string } };
            open.id = state.data?.sessionId ?? "";
            open.file = state.data?.sessionFile;
        } else if (open.oc) open.id = await open.oc.newSession();
        prevSession[open.harness] = lastSession[open.harness];
        lastSession[open.harness] = { id: open.id, file: open.file };
        seen.push({ ...base, session: open.id });
${k}`,
);
writeFileSync("story.ts", s);

let st = readFileSync("stories.ts", "utf8");
const end = /\} as unknown as Record<string, Story>\);\s*$/;
if (!end.test(st)) throw new Error("anchor not found: stories end");
st = st.replace(
    end,
    `    s14: {
        title: "a rule typed as the last thing before the harness closed, then a name",
        harnesses: ["pi", "opencode"],
        epochs: [
            { tag: "e1", name: null, do: ["say:zq14h0", "wait:12", "c:zq14c1", "q:zq14q1"] },
            { tag: "e2", name: A, do: ["status", "wait:10", "read"] },
            { tag: "e3", name: A, do: ["read"] },
            { tag: "e4", name: null, do: ["status", "wait:10", "read"] },
        ],
    },
    s15: {
        title: "a name taken out while the harness runs and a session is open, then the harness restarted",
        harnesses: ["pi", "opencode"],
        epochs: [
            { tag: "e1", name: A, keepOpen: true, do: ["c:zq15c1", "read"] },
            { tag: "e2", name: null, daemon: "restart-under", session: "same", do: ["c:zq15c2", "read"] },
            { tag: "e3", name: null, session: "resume", do: ["read", "c:zq15c3", "read"] },
            { tag: "e4", name: null, session: "new", do: ["read"] },
        ],
    },
    s16: {
        title: "a name set while the harness runs, then a new session inside the same process",
        harnesses: ["pi", "opencode"],
        epochs: [
            { tag: "e1", name: null, keepOpen: true, do: ["c:zq16c1", "read"] },
            { tag: "e2", name: A, daemon: "keep", session: "same", do: ["newsession", "c:zq16c2", "read"] },
            { tag: "e3", name: A, session: "new", do: ["read"] },
        ],
    },
} as unknown as Record<string, Story>);
`,
);
writeFileSync("stories.ts", st);
console.log("patched");
