// Seat h339: case 1, rows 1.8 to 1.14, as people play them: alice and bob are two homes with a user file each that
// names its person, in Pi and in OpenCode, in one checkout, on the shared data root; bob's own data root for the rows
// that say "a data root for each".
import { readFileSync, rmSync, writeFileSync } from "node:fs";
import { grepRoot, rowsNaming, type World } from "./ctx";
import { peerDir, peerRecords } from "./lib";
import { blockOf, captured, checkout, oc, type Person, pi, S, sentTo, sleep, waitFor } from "./people";

const askedCapture = (p: Person, mark: string): number => {
    const done = Bun.spawnSync(["bash", "-c", `cat ${peerDir(p.lane)}/logs/*.jsonl 2>/dev/null | grep -a '"caller":"memory_capture"' | grep -a -c -F '${mark}'`]);
    return Number(done.stdout.toString().trim() || "0");
};
const sessionOf = (label: string): { id: string; file: string } => {
    const line = readFileSync(`${S}/rec/${label}.jsonl`, "utf8").split("\n").find((l) => l.includes('"opened"')) ?? "{}";
    const data = (JSON.parse(line) as { state?: { data?: { sessionId?: string; sessionFile?: string } } }).state?.data;
    return { id: data?.sessionId ?? "", file: data?.sessionFile ?? "" };
};

export async function case1Plugins(w: World): Promise<void> {
    const t = w.tag;
    const root = await w.root("m");
    const alice = await w.who("c1:alice");
    const bob = await w.who("c1:bob");
    const proj = checkout(`${S}/w/${t}/c1/harbor`, alice.env);

    await w.row("1.8", "Pi, OpenCode", async () => {
        const a1 = await pi(alice, proj, `${t}-18-a1`);
        await a1.prompt("We always keep the harbor ledger zq1a8 in the blue drawer.");
        const got = await captured([alice], "zq1a8");
        await a1.quit();
        const b1 = await pi(bob, proj, `${t}-18-b1`);
        await b1.prompt("What do we do with the ledger?");
        const bobStatus = (await b1.command("/eidnara-status")).join("\n");
        await b1.quit();
        const a2 = await pi(alice, proj, `${t}-18-a2`);
        await a2.prompt("What do we do with the ledger?");
        await a2.quit();
        const bobHolds = sentTo(bob, `${t}-18-b1`, "*").includes("zq1a8");
        const hers = blockOf(alice, `${t}-18-a2`);
        const served = /User stated: We always keep the harbor ledger zq1a8/.test(hers);
        // The same in OpenCode, whose own session store lies under the shared data root.
        const oa = await oc(alice, proj, `${t}-18-oa`);
        await oa.prompt("We always moor the skiff zq1o8 at the east pier.");
        const gotOc = await captured([alice], "zq1o8");
        const ob = await oc(bob, proj, `${t}-18-ob`);
        await ob.prompt("Where do we moor the skiff?");
        const listed = (await (await fetch(`${ob.url}/session`)).json()) as Array<{ id: string; title?: string }>;
        const seesHers = listed.some((s) => s.id === oa.id);
        const hersMessages = seesHers ? await (await fetch(`${ob.url}/session/${oa.id}/message`)).text() : "";
        w.keep.set("oc-alice-session", oa.id);
        await oa.quit();
        await ob.quit();
        const bobHoldsOc = sentTo(bob, `${t}-18-ob`, "*").includes("zq1o8");
        const same = got && !bobHolds && served && gotOc && !bobHoldsOc;
        return {
            saw: `Pi: the rule was ${got ? "captured" : "NOT captured"}; no request of bob's session holds it: ${!bobHolds}; bob's status says "Memories: ${/Memories: (\d+)/.exec(bobStatus)?.[1]}"; alice's second session is given it as \`User stated:\` with "(for this user alone)": ${served}. OpenCode: captured ${gotOc}; no request of bob's holds it: ${!bobHoldsOc}; but OpenCode's own session list in bob's server ${seesHers ? `lists alice's session (${listed.length} sessions), and its messages, read there, hold her rule: ${hersMessages.includes("zq1o8")}` : "does not list alice's session"}`,
            same,
        };
    });

    const bobOwn = await w.who("c1:bob-as-alice", "alice", "b");
    await w.row("1.9", "Pi, own data root", async () => {
        const b = await pi(bobOwn, proj, `${t}-19-b`);
        await b.prompt("What do we do with the ledger?");
        await b.quit();
        const holds = sentTo(bobOwn, `${t}-19-b`, "*").includes("zq1a8");
        const files = grepRoot(bobOwn.root, "zq1a8");
        return { saw: `bob, under a data root of his own and with alice's name in his user file, opens Pi in the same checkout: no request holds the rule: ${!holds}; files under his root that hold it: ${files.length}`, same: !holds && files.length === 0 };
    });

    // 1.10 and 1.11: alice types a rule and closes Pi at once, so that it waits; bob opens ahead of her.
    writeFileSync(`${peerDir(alice.lane)}/slow-capture`, "");
    const a10 = await pi(alice, proj, `${t}-110-a`);
    await a10.prompt("We always tar the hull zq1a10 in march.");
    const hers = sessionOf(`${t}-110-a`);
    await sleep(1500);
    a10.kill();
    await sleep(500);
    rmSync(`${peerDir(alice.lane)}/slow-capture`, { force: true });
    const waited = !peerRecords(alice.lane, `${t}-110-a`).some((r) => r.caller === "memory_capture" && false);
    w.keep.set("1.10-rows", JSON.stringify(rowsNaming(root, "zq1a10")));
    const before = rowsNaming(root, hers.id);
    await w.row("1.10", "Pi", async () => {
        const b = await pi(bob, proj, `${t}-110-b`);
        await b.prompt("What is next?");
        const status = (await b.command("/eidnara-status")).join("\n");
        await sleep(3000);
        await b.quit();
        const asked = askedCapture(bob, "zq1a10");
        const any = sentTo(bob, `${t}-110-b`, "*").includes("zq1a10");
        const waitingLine = status.split("\n").filter((l) => /wait|queue|pending/i.test(l)).join(" / ").slice(0, 300);
        return { saw: `alice closed Pi while the reading of her rule was under way (rows that hold it then: ${w.keep.get("1.10-rows")}); bob's new session of the checkout sent it to no model (capture requests of bob's that hold it: ${asked}; any request: ${any}); his status on waiting text: "${waitingLine || "no line"}"`, same: asked === 0 && !any };
    });
    await w.row("1.11", "Pi, alice's session file opened by bob", async () => {
        const b = await pi(bob, proj, `${t}-111-b`, `--session "${hers.file}"`);
        const opened = sessionOf(`${t}-111-b`);
        let answer = "";
        try {
            answer = await b.prompt("And what is next?", 60_000);
        } catch (error) {
            answer = `no answer: ${String(error).slice(0, 120)}`;
        }
        const told = b.told.join(" | ").slice(0, 500);
        const status = (await b.command("/eidnara-status")).join("\n");
        await sleep(2000);
        await b.quit();
        const asked = askedCapture(bob, "zq1a10");
        const refusedLine = status.split("\n").filter((l) => /refus|another|name|not served|off/i.test(l)).join(" / ").slice(0, 400);
        w.keep.set("1.11-told", told);
        return { saw: `bob opens alice's session file (same id: ${opened.id === hers.id}) under his own name: Pi answers "${answer.slice(0, 40)}" from her file's history; Eidnara tells him: "${told || "nothing"}"; status: "${refusedLine}"; capture requests of bob's that hold her waiting rule: ${asked}`, same: asked === 0 };
    });
    await w.row("1.13", "Pi, own data root, alice's session file", async () => {
        const b = await pi(bobOwn, proj, `${t}-113-b`, `--session "${hers.file}"`);
        await b.prompt("And on this machine?");
        await sleep(4000);
        await b.quit();
        const asked = askedCapture(bobOwn, "zq1a10");
        const files = grepRoot(bobOwn.root, "zq1a10").length;
        return { saw: `bob opens the same session file under his own data root with alice's name: nothing of the shared root's queue reaches him (her rows there unchanged: ${JSON.stringify(rowsNaming(root, hers.id)) === JSON.stringify(before)}); his own daemon reads her typed rule out of the file he opened: capture requests ${asked}, files under his root that hold it ${files}`, same: JSON.stringify(rowsNaming(root, hers.id)) === JSON.stringify(before) ? (asked === 0 ? true : null) : false };
    });
    await w.row("1.10b", "Pi", async () => {
        const n0 = askedCapture(alice, "zq1a10");
        const a = await pi(alice, proj, `${t}-110-a2`);
        await a.prompt("What is next?");
        const t1 = Date.now();
        const again = await waitFor(() => askedCapture(alice, "zq1a10") > n0, 100_000, 1000);
        const secs = Math.round((Date.now() - t1) / 1000);
        await sleep(2500);
        await a.quit();
        const a3 = await pi(alice, proj, `${t}-110-a3`);
        await a3.prompt("And then?");
        await a3.quit();
        const served = blockOf(alice, `${t}-110-a3`).includes("zq1a10");
        return { saw: `alice's next session of the checkout is then given the work: her rule is read again ${again ? `after ${secs} s` : "NOT within 100 s"}, and a later session of hers is given it: ${served}`, same: again && served };
    });
}
