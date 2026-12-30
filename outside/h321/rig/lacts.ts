// Seat h321: the acts of one person behind a link in one place. bun lacts.ts <p|o|pr|or> <place>
// The old session of the day (start, status, a typed rule, a search, a fold), the neighbour project's first request, an archive by
// the README's copy of `context`, a deletion of the project's memory, the restore of the copy, an update by the README's steps,
// a new session behind it, stop. Every request the scripted model got is in peer-<person>/logs/<place>-*.jsonl.
import { existsSync, readFileSync } from "node:fs";
import { HOST_BIN, now, peerRecords, S, sleep } from "./lib";
import { type Open, short, Walk } from "./walk";

const [person, tag] = process.argv.slice(2) as [string, string];
const w = new Walk(person, `${S}/out/acts-${person}-${tag}.json`, { what: "acts", place: tag });
const day = JSON.parse(readFileSync(`${S}/out/day-${person}.json`, "utf8")) as { oldSession: string };
const shop = `${w.home}/work/shop`;
const depot = `${w.home}/work/depot`;
const host = HOST_BIN(person);
const doctor = `cd "$HOME/eidnara-install" && eidnara doctor --harness ${w.harness}`;
const count = (text: string): string => /(\d+) memor(y|ies) of [^\n,]+/.exec(text)?.[0] ?? (/No memor[^\n]*/.exec(text)?.[0] ?? short(text.replace(/\s+/g, " "), 260));
const wordsOf = (label: string): { rules: string[]; block: number; tools: number; requests: number } => {
    const talk = peerRecords(person, label).filter((r) => r.caller === "conversation");
    const first = talk[0];
    const raw = JSON.stringify(first?.body ?? first?.cut ?? "");
    return {
        rules: [...new Set(raw.match(/zarquon\d\d/g) ?? [])].sort(),
        block: first?.marks?.block ?? 0,
        tools: (first?.toolNames ?? []).filter((n) => /^eidnara_/.test(n)).length,
        requests: talk.length,
    };
};

async function session(label: string, repo: string, ref: string | undefined, work: (s: Open, on: boolean) => Promise<void>): Promise<void> {
    w.repo = repo;
    let s: Open;
    try {
        s = await w.open(label, ref);
    } catch (error) {
        w.note(`${label}: THE SESSION DID NOT OPEN`, { error: short(String(error), 3000) });
        return;
    }
    try {
        await w.typed(s, label, `${label}: a typed message (the start)`, "Let us go on.", 2500);
        const first = wordsOf(label);
        const on = first.block > 0 || first.tools > 0;
        w.note(`${label}: opened`, { ref: s.ref, eidnaraOn: on, firstRequest: first, toldAtOpen: s.told.filter((t) => !/^\[setStatus\]/.test(t)).map((t) => short(t, 1200)), stderrAtOpen: short(s.stderr().slice(-1500), 1500) });
        await work(s, on);
    } catch (error) {
        w.note(`${label}: a step failed`, { error: short(String(error), 1500) });
    }
    await s.quit().catch(() => undefined);
    w.note(`${label}: closed`, { stderrAtClose: short(s.stderr().slice(-1200), 1200), toldInAll: s.told.filter((t) => !/^\[setStatus\]/.test(t)).map((t) => short(t, 600)).slice(0, 12), calls: Walk.callers(peerRecords(person, label)) });
    w.repo = shop;
}
const listed = async (s: Open, label: string, what: string): Promise<void> => {
    const said = await w.command(s, `${label}: /eidnara-memory-mark list (${what})`, "/eidnara-memory-mark list");
    w.note(`${label}: COUNT ${what}`, { count: count(said) });
};
const rule = async (s: Open, label: string, word: string, thing: string, on: boolean): Promise<void> => {
    await w.typed(s, label, `${label}: a typed rule (${word})`, `In this project we always run the ${thing} with the ${word} profile before a merge.`, 400);
    if (on) await w.captured([label], [word], 40_000);
};

w.sh("A01 before the start: eidnara daemon status", "eidnara daemon status 2>&1 | head -n 4");
w.sh("A02 before the start: eidnara doctor", doctor);

// ---- the old session of the day: start, status, a typed rule, a search, a fold
await session(`${tag}-old`, shop, day.oldSession, async (s, on) => {
    const label = `${tag}-old`;
    const summariesAtOpen = peerRecords(person, label).filter((r) => r.caller === "conversation").at(-1)?.marks?.summary ?? 0;
    await w.command(s, `${label}: /eidnara-status`, "/eidnara-status");
    await listed(s, label, "shop, at the start");
    await rule(s, label, "zarquon40", "queue drain", on);
    await w.typed(s, label, `${label}: a search (eidnara_search)`, `CALL eidnara_search {"query":"zarquon05 release tag profile"}`);
    let folded = -1;
    const turns: Array<Record<string, unknown>> = [];
    for (let turn = 1; on && turn <= 8; turn++) {
        const from = peerRecords(person, label).length;
        let answer: string;
        try {
            answer = await s.prompt(`Tell me about the linktopic${turn} module.\nFILL 48 linktopic${turn}`);
        } catch (error) {
            answer = `NO ANSWER: ${String(error).slice(0, 300)}`;
        }
        await sleep(1500);
        const requests = peerRecords(person, label).slice(from).filter((r) => r.caller === "conversation" || r.caller === "refused-too-long");
        turns.push({ turn, at: now(), answerChars: answer.length, requests: requests.map((r) => ({ caller: r.caller, bytes: r.bytes, messages: r.messages, summaries: r.marks?.summary ?? 0, block: r.marks?.block ?? 0 })) });
        const summarizer = peerRecords(person, label).filter((r) => r.caller === "history_summarizer").length;
        if (folded < 0 && summarizer > 0 && requests.some((r) => (r.marks?.summary ?? 0) > summariesAtOpen)) folded = turn;
        if (answer.startsWith("NO ANSWER")) break;
        if (folded > 0) break;
    }
    w.note(`${label}: FOLD`, { eidnaraOn: on, summariesAtOpen, foldedAtTurn: folded, summarizerCalls: peerRecords(person, label).filter((r) => r.caller === "history_summarizer").length, turns });
    await listed(s, label, "shop, behind the rule");
});
w.sh("A03 behind the first session: eidnara daemon status", "eidnara daemon status 2>&1 | head -n 4");
w.sh("A04 workspace show, the project and the neighbour (the tip's build has it)", `"${host}" workspace show --workspace any --directory "${shop}"; echo "exit $?"; "${host}" workspace show --workspace any --directory "${depot}"; echo "exit $?"`);

// ---- the neighbour project under the same root: what its first request and its list hold
const neighbour = async (label: string, what: string): Promise<void> =>
    session(label, depot, undefined, async (s) => {
        await listed(s, label, `depot, ${what}`);
    });
await neighbour(`${tag}-depot1`, "behind the project's first session");

// ---- an archive, as the README has one: the daemon stopped, a whole copy of `context`
w.sh("A05 archive: eidnara daemon stop", "eidnara daemon stop 2>&1 | tail -n 3; eidnara daemon status 2>&1 | head -n 2");
w.sh(
    "A06 archive: cp -a of $XDG_DATA_HOME/eidnara/context (the README's copy)",
    `cd "$HOME" && cp -a "$HOME/.local/share/eidnara/context" "$HOME/context-copy"; echo "cp exit $?"; if [ -L "$HOME/context-copy" ]; then echo "THE COPY IS A LINK -> $(readlink "$HOME/context-copy")"; fi; echo "files in the copy, links not followed: $(find "$HOME/context-copy" -type f 2>/dev/null | wc -l)"; echo "links in the copy: $(find "$HOME/context-copy" -type l 2>/dev/null | wc -l)"; du -sk "$HOME/context-copy" | cut -f1`,
);

// ---- a deletion: the project's memory, while the daemon runs (a session of the neighbour starts it)
await session(`${tag}-del`, depot, undefined, async (s) => {
    const label = `${tag}-del`;
    w.sh("A07 deletion: workspace delete-memory of the project", `"${host}" workspace delete-memory --workspace any --directory "${shop}" --operator op-h321; echo "exit $?"`);
    await sleep(2000);
    await listed(s, label, "depot, behind the project's deletion");
});
await session(`${tag}-shop2`, shop, undefined, async (s) => {
    await listed(s, `${tag}-shop2`, "shop, behind its deletion");
});

// ---- the restore, as the README has one: the daemon stopped, `context` removed, the copy in its place
w.sh("A08 restore: eidnara daemon stop", "eidnara daemon stop 2>&1 | tail -n 3; eidnara daemon status 2>&1 | head -n 2");
w.sh(
    "A09 restore: rm -rf context; cp -a the copy into its place",
    `cd "$HOME" && rm -rf "$HOME/.local/share/eidnara/context"; echo "rm exit $?"; cp -a "$HOME/context-copy" "$HOME/.local/share/eidnara/context"; echo "cp exit $?"; ls -ld "$HOME/.local/share/eidnara/context" "$HOME/.local/share/eidnara/context/kernel" 2>&1 | cut -c1-200`,
);
await session(`${tag}-shop3`, shop, undefined, async (s) => {
    await listed(s, `${tag}-shop3`, "shop, behind the restore");
});
await neighbour(`${tag}-depot2`, "behind the restore");

// ---- an update by the README's steps: stop, node_modules and the lock file out, npm install of the tip's tarballs, stop, the harness's steps
w.sh("A10 update: eidnara daemon stop (step 3)", "eidnara daemon stop 2>&1 | tail -n 3");
const T = "/data/tsw/checkout/dist-tarballs";
w.sh(
    "A11 update: the install (step 4), the tip's five tarballs",
    `cd "$HOME/eidnara-install" && sed -i 's#file:[^"]*/eidnara-#file:${T}/eidnara-#' package.json && rm -rf node_modules package-lock.json && unset HTTPS_PROXY NODE_EXTRA_CA_CERTS && npm install 2>&1 | tail -n 3; echo "npm exit \${PIPESTATUS[0]}"; sha256sum node_modules/@eidnara/host-linux-x64-gnu/payload-manifest.json | cut -c1-16`,
    400_000,
);
w.sh("A12 update: eidnara daemon stop once more (step 5)", "eidnara daemon stop 2>&1 | tail -n 3; eidnara daemon status 2>&1 | head -n 3");
if (w.harness === "pi") {
    w.sh("A13 update: pi install, doctor --force", `cd "$HOME/eidnara-install" && pi install "$PWD/node_modules/@eidnara/pi" 2>&1 | tail -n 2; eidnara doctor --harness pi --force 2>&1 | tail -n 12`);
    w.sh("A14 update: eidnara setup --harness pi, answered at a terminal", `cd "$HOME/eidnara-install" && timeout 200 /usr/bin/bun /home/tsw/research/outside/rig/auto.ts 120000 -- eidnara setup --harness pi 2>&1 | tail -n 30`, 260_000);
} else {
    w.sh("A14 update: eidnara setup --harness opencode, answered at a terminal", `cd "$HOME/eidnara-install" && timeout 200 /usr/bin/bun /home/tsw/research/outside/rig/auto.ts 120000 -- eidnara setup --harness opencode 2>&1 | tail -n 30`, 260_000);
}
w.sh("A15 behind the update: eidnara doctor", doctor);

// ---- a new session behind the update
await session(`${tag}-after`, shop, undefined, async (s, on) => {
    const label = `${tag}-after`;
    await w.command(s, `${label}: /eidnara-status`, "/eidnara-status");
    await rule(s, label, "zarquon41", "backup copy", on);
    await w.typed(s, label, `${label}: a search (eidnara_search)`, `CALL eidnara_search {"query":"zarquon41 backup copy profile"}`);
    await listed(s, label, "shop, behind the update");
});
await neighbour(`${tag}-depot3`, "behind the update");

w.sh("A16 the end: eidnara daemon status", "eidnara daemon status 2>&1 | head -n 4");
w.sh("A17 the end: eidnara daemon stop", "eidnara daemon stop 2>&1 | tail -n 3; echo \"exit $?\"; eidnara daemon status 2>&1 | head -n 2");
w.sh("A18 the daemon's own log, lines at warn or error (last 12)", `f="$HOME/.local/share/.eidnara-coordination/eidnara.log"; ls -la "$f" 2>&1 | cut -c1-160; grep -a -i -E '"level":"(warn|error)"|WARN|ERROR' "$f" 2>/dev/null | tail -n 12 | cut -c1-500`);
w.out.ended = new Date().toISOString();
w.save();
console.log(`ACTS-DONE ${person} ${tag} ${now()}`);
process.exit(0);
