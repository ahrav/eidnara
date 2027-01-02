
// ---- the clock cases (build `shim`: the tip's objects linked with clockshim.so ahead of libc) ----
const HOUR = 3_600, DAY = 86_400;

// P0: the same words handed in under two part ids, no fault: is the rule stored once or twice?
cases["p0-same-words-two-part-ids"] = { build: "plain", run: async (at) => {
    const marker = "twicewort";
    const host = await evening(at);
    await host.offer([part(marker, "m-1")]);
    const first = await host.work();
    const taken = first?.outcome === "work" ? await host.result(first.work_id, scripted(first)) : null;
    await host.offer([part(marker, "m-2")]);
    const second = await host.work();
    const again = second?.outcome === "work" ? await host.result(second.work_id, scripted(second)) : null;
    at.queue();
    await host.close();
    const held = await morning(at, marker);
    return `part m-1: work ${word(first)}, result ${word(taken)}; the same words as part m-2: work ${word(second)}, result ${word(again)}; records of the rule: ${held}`;
}};

/** offer, work, a step of the clock between two of the steps, result: `between` is 1 (offer|work) or 2 (work|result). */
function stepped(marker: string, seconds: number, between: 1 | 2): Run {
    return async (at) => {
        const host = await evening(at);
        const offered = await host.offer([part(marker)]);
        if (between === 1) at.setClock(seconds);
        at.queue();
        let next = await until_work(at, host, 200_000, 10_000);
        if (between === 2) at.setClock(seconds);
        const taken = next.work ? await host.result(next.work.work_id, scripted(next.work)) : null;
        at.queue();
        const after = await host.work();
        await host.close();
        const held = await morning(at, marker);
        return `offer: ${word(offered)}; work after ${next.seconds.toFixed(0)} s: ${word(next.work)}; result: ${word(taken)}; work again: ${word(after)}; records of the rule: ${held}`;
    };
}
// C1, C2: the laptop sleeps eight hours (the system clock +8 h, the elapsed clock stands).
cases["c1-sleep-8h-between-work-and-result"] = { build: "shim", run: stepped("sleepwort", 8 * HOUR, 2) };
cases["c2-sleep-8h-between-offer-and-work"] = { build: "shim", run: stepped("dozewort", 8 * HOUR, 1) };
// C3: it sleeps eight days.
cases["c3-sleep-8d-between-offer-and-work"] = { build: "shim", run: stepped("weekwort", 8 * DAY, 1) };
cases["c3b-sleep-31d-between-offer-and-work"] = { build: "shim", run: stepped("monthwort", 31 * DAY, 1) };
// C4, C5: the network sets the clock back an hour.
cases["c4-back-1h-between-offer-and-work"] = { build: "shim", run: stepped("backwort", -HOUR, 1) };
cases["c5-back-1h-between-work-and-result"] = { build: "shim", run: stepped("rearwort", -HOUR, 2) };
cases["c4b-back-8d-between-offer-and-work"] = { build: "shim", run: stepped("agowort", -8 * DAY, 1) };

/** offer, work, then no result: the host is gone. The clock steps by `seconds` right behind the `work`. Answers how long
 *  it takes until a `work` hands the piece out again. */
function lapsed(marker: string, seconds: number): Run {
    return async (at) => {
        let host = await evening(at);
        await host.offer([part(marker)]);
        const first = await host.work();
        const leased = Date.now();
        if (seconds) at.setClock(seconds);
        at.queue("queue behind the lease");
        await host.close();
        at.note("the host that held the lease is gone; a new host of the same session asks for work every 10 s");
        host = await evening(at, "host2");
        const next = await until_work(at, host, 900_000, 10_000);
        host = next.gateway;
        const gap = (Date.now() - leased) / 1000;
        at.queue("queue at the second lease");
        const taken = next.work ? await host.result(next.work.work_id, scripted(next.work)) : null;
        await host.close();
        const held = await morning(at, marker);
        return `first work: ${word(first)} with lease_ms ${first?.lease_ms}; no result; the piece is handed out again ${gap.toFixed(0)} s behind the first lease: ${word(next.work)}; its result: ${word(taken)}; records of the rule: ${held}`;
    };
}
cases["l0-lease-lapses-no-step"] = { build: "shim", run: lapsed("lapsewort", 0) };
cases["l1-lease-lapses-back-1h"] = { build: "shim", run: lapsed("lapseback", -HOUR) };
cases["l2-lease-lapses-back-100s"] = { build: "shim", run: lapsed("lapsehundred", -100) };
cases["l3-lease-lapses-sleep-8h"] = { build: "shim", run: lapsed("lapsesleep", 8 * HOUR) };

/** offer, work, the result is the outcome `outcome`; the clock steps by `seconds`; how long until the piece comes again. */
function handed_back(marker: string, outcome: string, seconds: number): Run {
    return async (at) => {
        let host = await evening(at);
        await host.offer([part(marker)]);
        const first = await host.work();
        const back = await host.outcome(first.work_id, outcome);
        const began = Date.now();
        at.queue(`queue behind ${outcome}`);
        if (seconds) at.setClock(seconds);
        const next = await until_work(at, host, 900_000, 5_000);
        host = next.gateway;
        const gap = (Date.now() - began) / 1000;
        at.queue("queue at the second lease");
        const taken = next.work ? await host.result(next.work.work_id, scripted(next.work)) : null;
        await host.close();
        const held = await morning(at, marker);
        return `result with outcome ${outcome}: ${word(back)}; the piece is handed out again ${gap.toFixed(0)} s later: ${word(next.work)}; its result: ${word(taken)}; records of the rule: ${held}`;
    };
}
cases["f0-cancelled-no-step"] = { build: "shim", run: handed_back("cancelwort", "cancelled", 0) };
cases["f1-cancelled-back-1h"] = { build: "shim", run: handed_back("cancelback", "cancelled", -HOUR) };
cases["f2-failed-no-step"] = { build: "shim", run: handed_back("failwort", "failed", 0) };
cases["f3-failed-back-1h"] = { build: "shim", run: handed_back("failback", "failed", -HOUR) };
cases["f4-failed-back-100s"] = { build: "shim", run: handed_back("failhundred", "failed", -100) };

/** The scripted model with other words: each message of `user` becomes one memory whose content is `reword(text)`. */
function reworded(work: { prompt: string }, reword: (text: string) => string): string {
    const prompt = JSON.parse(work.prompt) as { messages: { id: string; role: string; text: string }[] };
    const decisions = prompt.messages.map((message) => ({
        message_id: message.id,
        memories: message.role === "user" ? [{ category: "CONFIG_VALUES", content: reword(message.text), quote: message.text, speaker: "user" }] : [],
    }));
    return JSON.stringify({ version: 1, decisions });
}
const holds = (work: any, marker: string) => (work?.prompt && JSON.parse(work.prompt).messages.some((m: any) => m.text.includes(marker)) ? "yes" : "no");
function erase(at: Case, key: string) {
    const ran = at.host(["workspace", "erase-record", "--workspace", "ws-h696", "--key", key, "--operator", "h696", "--principal", "ada"]);
    at.note(`operator: workspace erase-record --key ${key}: exit ${ran.status}; stdout: ${ran.out.slice(0, 400)}; stderr: ${ran.err.slice(0, 300)}`);
    return ran;
}

/** A rule is typed and captured while the system clock is `behind` seconds behind; the network sets the clock; the
 *  operator erases the record (where `erase`); an hour passes (`hour`: real, played by the clock, or none) with an
 *  offer ahead of it and one behind it; then the host hands the first part in again, unchanged. */
function forgotten(marker: string, o: { behind: number; hour: "real" | "played" | "none"; erase: boolean; reword: boolean }): Run {
    return async (at) => {
        let host = await evening(at);
        const offered = await host.offer([part(marker, "m-1")]);
        const first = await host.work();
        const taken = first?.outcome === "work" ? await host.result(first.work_id, scripted(first)) : null;
        at.queue("queue behind the first capture");
        const found = await host.find(marker);
        const key = found?.results?.[0]?.key ?? "";
        if (o.behind) at.setClock(0);
        let erased = "";
        if (o.erase && key) {
            const ran = erase(at, key);
            erased = `erase-record: exit ${ran.status}; `;
            await host.find(marker);
        }
        const q1 = await host.offer([{ id: "m-2", by: "user", text: "Use four spaces in this project, first reminder." }]);
        const w1 = await host.work();
        if (w1?.outcome === "work") await host.result(w1.work_id, scripted(w1));
        if (o.hour === "real") {
            at.note("61.5 minutes pass by the worker's clock; nothing is touched meanwhile");
            await host.close();
            await sleep(61.5 * 60_000);
            host = await evening(at, "host-later");
        } else if (o.hour === "played") {
            at.setClock(at.offset + 3_605);
        }
        const q2 = await host.offer([{ id: "m-3", by: "user", text: "Use four spaces in this project, second reminder." }]);
        const w2 = await host.work();
        if (w2?.outcome === "work") await host.result(w2.work_id, scripted(w2));
        at.queue("queue ahead of the first part's second hand-in");
        const again = await host.offer([part(marker, "m-1")]);
        at.queue("queue behind the first part's second hand-in");
        const second = await host.work();
        let back = null;
        if (second?.outcome === "work") {
            const output = o.reword ? reworded(second, (text) => `${text} (The user holds to it.)`) : scripted(second);
            back = await host.result(second.work_id, output);
        }
        await host.close();
        const held = await morning(at, marker);
        return `first offer (clock ${o.behind ? `${o.behind / DAY} days behind` : "right"}): ${word(offered)}, work ${word(first)}, result ${word(taken)}; ${erased}offers ahead of and behind the hour (${o.hour}): ${word(q1)}, ${word(q2)}; the first part handed in again unchanged: ${word(again)}; work: ${word(second)} (holds the first part's words: ${holds(second, marker)}); its result: ${word(back)}; records of the rule in a new session: ${held}`;
    };
}
const behind = (days: number) => (at: Case) => at.setClock(-days * DAY);
// The control: the clock is right at the first offer.
cases["k0-known-part-clock-right-hour-played"] = { build: "shim", run: forgotten("knownwort", { behind: 0, hour: "played", erase: true, reword: false }) };
cases["k1-clock-31d-behind-hour-played-erased"] = { build: "shim", before: behind(31), run: forgotten("forgotwort", { behind: 31 * DAY, hour: "played", erase: true, reword: false }) };
cases["k2-clock-31d-behind-hour-played-erased-reworded"] = { build: "shim", before: behind(31), run: forgotten("forgotword", { behind: 31 * DAY, hour: "played", erase: true, reword: true }) };
cases["k3-clock-31d-behind-hour-played-not-erased-reworded"] = { build: "shim", before: behind(31), run: forgotten("twiceword", { behind: 31 * DAY, hour: "played", erase: false, reword: true }) };
cases["k4-clock-31d-behind-hour-real-erased-reworded"] = { build: "shim", before: behind(31), run: forgotten("realforgot", { behind: 31 * DAY, hour: "real", erase: true, reword: true }) };
cases["k5-clock-right-hour-real-erased-reworded"] = { build: "shim", run: forgotten("realknown", { behind: 0, hour: "real", erase: true, reword: true }) };
cases["k6-clock-29d-behind-hour-played-erased-reworded"] = { build: "shim", before: behind(29), run: forgotten("nearword", { behind: 29 * DAY, hour: "played", erase: true, reword: true }) };
cases["k7-clock-31d-behind-no-hour-erased-reworded"] = { build: "shim", before: behind(31), run: forgotten("soonword", { behind: 31 * DAY, hour: "none", erase: true, reword: true }) };

// W0: what a record is named by: the same words handed in under two part ids, the model's wording differs each time.
cases["w0-two-wordings-of-one-statement"] = { build: "plain", run: async (at) => {
    const marker = "wordingwort";
    const host = await evening(at);
    await host.offer([part(marker, "m-1")]);
    const first = await host.work();
    const taken = await host.result(first.work_id, reworded(first, (text) => `The user wants this: ${text}`));
    await host.offer([part(marker, "m-2")]);
    const second = await host.work();
    const again = second?.outcome === "work" ? await host.result(second.work_id, reworded(second, (text) => `A naming rule of the project: ${text}`)) : null;
    await host.close();
    const held = await morning(at, marker);
    return `first wording: ${word(taken)}; second wording of the same words under another part id: work ${word(second)}, result ${word(again)}; records: ${held}`;
}};
// W1: the same, and the model names another speaker than the user (the text is then no statement of the user's own).
cases["w1-two-wordings-other-speaker"] = { build: "plain", run: async (at) => {
    const marker = "speakerwort";
    const other = (work: any, lead: string) => {
        const prompt = JSON.parse(work.prompt);
        return JSON.stringify({ version: 1, decisions: prompt.messages.map((m: any) => ({ message_id: m.id, memories: [{ category: "CONFIG_VALUES", content: `${lead}: ${m.text}`, quote: m.text, speaker: "other" }] })) });
    };
    const host = await evening(at);
    await host.offer([part(marker, "m-1")]);
    const first = await host.work();
    const taken = await host.result(first.work_id, other(first, "It was said"));
    await host.offer([part(marker, "m-2")]);
    const second = await host.work();
    const again = second?.outcome === "work" ? await host.result(second.work_id, other(second, "Somebody noted")) : null;
    await host.close();
    const held = await morning(at, marker);
    return `first wording: ${word(taken)}; second wording under another part id: work ${word(second)}, result ${word(again)}; records: ${held}`;
}};

/** The scripted model for text that is not the user's own statement: one memory a message, its speaker `other`. */
function relayed(work: { prompt: string }, lead = "It was said"): string {
    const prompt = JSON.parse(work.prompt) as { messages: { id: string; role: string; text: string }[] };
    const decisions = prompt.messages.map((message) => ({
        message_id: message.id,
        memories: [{ category: "CONFIG_VALUES", content: `${lead}: ${message.text}`, quote: message.text, speaker: "other" }],
    }));
    return JSON.stringify({ version: 1, decisions });
}

/** As `forgotten`, for a part that the model does not read as the user's own statement (a part of `assistant`, or a
 *  part of `user` whose words the output gives to another speaker). */
function forgotten_relayed(marker: string, o: { behind: number; hour: "real" | "played" | "none"; erase: boolean; by: "user" | "assistant" }): Run {
    return async (at) => {
        const one = { id: "m-1", by: o.by, text: `The team calls the paper kite a ${marker} in this project.` };
        let host = await evening(at);
        const offered = await host.offer([one]);
        const first = await host.work();
        const taken = first?.outcome === "work" ? await host.result(first.work_id, relayed(first)) : null;
        at.queue("queue behind the first capture");
        const found = await host.find(marker);
        const key = found?.results?.[0]?.key ?? "";
        if (o.behind) at.setClock(0);
        let erased = "";
        if (o.erase && key) {
            const ran = erase(at, key);
            erased = `erase-record: exit ${ran.status} ${ran.out.slice(0, 60)}; Find behind it: ${(await host.find(marker))?.results?.length} result(s); `;
        }
        const q1 = await host.offer([{ id: "m-2", by: "user", text: "Use four spaces in this project, first reminder." }]);
        const w1 = await host.work();
        if (w1?.outcome === "work") await host.result(w1.work_id, scripted(w1));
        if (o.hour === "real") {
            at.note("61.5 minutes pass by the worker's clock; nothing is touched meanwhile");
            await host.close();
            await sleep(61.5 * 60_000);
            host = await evening(at, "host-later");
        } else if (o.hour === "played") {
            at.setClock(at.offset + 3_605);
        }
        const q2 = await host.offer([{ id: "m-3", by: "user", text: "Use four spaces in this project, second reminder." }]);
        const w2 = await host.work();
        if (w2?.outcome === "work") await host.result(w2.work_id, scripted(w2));
        at.queue("queue ahead of the first part's second hand-in");
        const again = await host.offer([one]);
        at.queue("queue behind the first part's second hand-in");
        const second = await host.work();
        const back = second?.outcome === "work" ? await host.result(second.work_id, relayed(second)) : null;
        await host.close();
        const held = await morning(at, marker);
        return `first offer of a part of ${o.by} (clock ${o.behind ? `${o.behind / DAY} days behind` : "right"}): ${word(offered)}, work ${word(first)}, result ${word(taken)}; ${erased}offers ahead of and behind the hour (${o.hour}): ${word(q1)}, ${word(q2)}; the first part handed in again unchanged: ${word(again)}; work: ${word(second)} (holds the first part's words: ${holds(second, marker)}); its result: ${word(back)}; records with the marker in a new session: ${held}`;
    };
}
for (const by of ["user", "assistant"] as const) {
    cases[`n0-${by}-clock-right-hour-played-erased`] = { build: "shim", run: forgotten_relayed(`n0${by}wort`, { behind: 0, hour: "played", erase: true, by }) };
    cases[`n1-${by}-31d-behind-hour-played-erased`] = { build: "shim", before: behind(31), run: forgotten_relayed(`n1${by}wort`, { behind: 31 * DAY, hour: "played", erase: true, by }) };
    cases[`n2-${by}-31d-behind-hour-played-not-erased`] = { build: "shim", before: behind(31), run: forgotten_relayed(`n2${by}wort`, { behind: 31 * DAY, hour: "played", erase: false, by }) };
    cases[`n3-${by}-clock-right-hour-played-not-erased`] = { build: "shim", run: forgotten_relayed(`n3${by}wort`, { behind: 0, hour: "played", erase: false, by }) };
    cases[`n4-${by}-31d-behind-hour-real-erased`] = { build: "shim", before: behind(31), run: forgotten_relayed(`n4${by}wort`, { behind: 31 * DAY, hour: "real", erase: true, by }) };
    cases[`n5-${by}-clock-right-hour-real-erased`] = { build: "shim", run: forgotten_relayed(`n5${by}wort`, { behind: 0, hour: "real", erase: true, by }) };
    cases[`n6-${by}-31d-behind-hour-real-not-erased`] = { build: "shim", before: behind(31), run: forgotten_relayed(`n6${by}wort`, { behind: 31 * DAY, hour: "real", erase: false, by }) };
    cases[`n7-${by}-31d-behind-no-hour-erased`] = { build: "shim", before: behind(31), run: forgotten_relayed(`n7${by}wort`, { behind: 31 * DAY, hour: "none", erase: true, by }) };
}

// ---- the daemon is killed at a step of the turn (SIGKILL to the daemon that this host started), many times ----
function kill_daemon(at: Case) {
    const pids = at.daemonPids();
    for (const pid of pids) process.kill(pid, "SIGKILL");
    at.note(`SIGKILL to the daemon (pid ${pids.join(", ")})`);
}
async function started_again(at: Case, old: Gateway, label: string) {
    await sleep(300);
    try { old.child.kill("SIGKILL"); } catch {}
    at.start();
    return evening(at, label);
}
/** `rounds` rules, one a round; in each the daemon is killed at `where`, started again, and the host goes on as the
 *  contract's table of actions gives. Answers the count of records of each rule in a new session. */
function killed(prefix: string, rounds: number, where: "behind-accepted" | "inside-result" | "behind-taken" | "inside-offer"): Run {
    return async (at) => {
        const counts: number[] = [];
        const told: string[] = [];
        for (let round = 0; round < rounds; round += 1) {
            const marker = `${prefix}${round}wort`;
            let host = await evening(at, `host${round}a`);
            if (where === "inside-offer") {
                host.send({ capture: { request_id: host.id(), handle: host.handle, deadline_ms: 5_000, offer: { parts: [part(marker)] } } });
                await sleep(Math.random() * 6);
                kill_daemon(at);
                const first = await host.answer(7_000);
                host = await started_again(at, host, `host${round}b`);
                const again = await host.offer([part(marker)]);
                told.push(`offer ${word(first)}, again ${word(again)}`);
            } else {
                const offered = await host.offer([part(marker)]);
                if (where === "behind-accepted") {
                    kill_daemon(at);
                    host = await started_again(at, host, `host${round}b`);
                }
                told.push(`offer ${word(offered)}`);
            }
            let next = await until_work(at, host, 60_000, 2_000);
            host = next.gateway;
            if (!next.work) { told.push("no work within 60 s"); counts.push(await morning(at, marker, `morning${round}`)); continue; }
            if (where === "inside-result") {
                const delay = Math.random() * 25;
                host.send({ capture: { request_id: host.id(), handle: host.handle, deadline_ms: 5_000, result: { work_id: next.work.work_id, output: scripted(next.work) } } });
                await sleep(delay);
                kill_daemon(at);
                const first = await host.answer(7_000);
                host = await started_again(at, host, `host${round}c`);
                const old = await host.result(next.work.work_id, scripted(next.work));
                const more = await until_work(at, host, 8_000, 2_000);
                host = more.gateway;
                const second = more.work ? await host.result(more.work.work_id, scripted(more.work)) : null;
                told.push(`kill ${delay.toFixed(1)} ms behind the result's send: ${word(first)}; old result again ${word(old)}; work ${word(more.work)}${second ? `, result ${word(second)}` : ""}`);
            } else {
                const taken = await host.result(next.work.work_id, scripted(next.work));
                told.push(`result ${word(taken)}`);
                if (where === "behind-taken") {
                    kill_daemon(at);
                    host = await started_again(at, host, `host${round}c`);
                    const more = await host.work();
                    told.push(`work behind the new start ${word(more)}`);
                    if (more?.outcome === "work") await host.result(more.work_id, scripted(more));
                }
            }
            await host.close();
            counts.push(await morning(at, marker, `morning${round}`));
            at.note(`ROUND ${round} (${where}): ${told[told.length - 1]}; records of the rule: ${counts[counts.length - 1]}`);
        }
        const tally = [0, 1, 2].map((n) => `${counts.filter((count) => count === n).length} round(s) with ${n}`).join(", ");
        return `${rounds} rounds, the daemon killed ${where}: records of each round's rule: [${counts.join(",")}]: ${tally}`;
    };
}
cases["x1-killed-behind-accepted"] = { build: "plain", run: killed("xa", 10, "behind-accepted") };
cases["x2-killed-inside-result"] = { build: "plain", run: killed("xb", 24, "inside-result") };
cases["x3-killed-behind-taken"] = { build: "plain", run: killed("xc", 10, "behind-taken") };
cases["x4-killed-inside-offer"] = { build: "plain", run: killed("xd", 16, "inside-offer") };

/** A rule is typed and handed in while the clock is `behind` seconds behind, and waits: the host asks for no work yet
 *  (`asks` false), or asks and its model is down, so that it hands each piece back as `failed` (`asks` true). The
 *  network sets the clock; an hour passes with an offer ahead of it and one behind it; then the host asks for work. */
function waited(marker: string, o: { behind: number; hour: "real" | "played"; asks: boolean }): Run {
    return async (at) => {
        let host = await evening(at);
        const offered = await host.offer([part(marker, "m-1")]);
        if (o.behind) at.setClock(0);
        const model_down = async (label: string) => {
            if (!o.asks) return;
            const piece = await host.work();
            if (piece?.outcome === "work") {
                const back = await host.outcome(piece.work_id, "failed");
                at.note(`${label}: the host's model is down: the piece (holds the rule: ${holds(piece, marker)}) goes back as failed: ${word(back)}`);
            } else at.note(`${label}: work answers ${word(piece)}`);
        };
        const q1 = await host.offer([{ id: "m-2", by: "user", text: "Use four spaces in this project, first reminder." }]);
        await model_down("ask 1");
        if (o.hour === "real") {
            for (let minute = 0; minute < 61; minute += 20) {
                await sleep(20 * 60_000 + (minute === 40 ? 90_000 : 0));
                await model_down(`ask at minute ${minute + 20}`);
            }
        } else {
            for (const step of [1_200, 1_200, 1_205]) {
                at.setClock(at.offset + step);
                await model_down("ask behind a played 20 minutes");
            }
        }
        at.queue("queue ahead of the offer behind the hour");
        const q2 = await host.offer([{ id: "m-3", by: "user", text: "Use four spaces in this project, second reminder." }]);
        at.queue("queue behind the offer behind the hour");
        const next = await until_work(at, host, 150_000, 5_000);
        host = next.gateway;
        const in_piece = holds(next.work, marker);
        const taken = next.work ? await host.result(next.work.work_id, scripted(next.work)) : null;
        const again = await host.offer([part(marker, "m-1")]);
        const more = await until_work(at, host, 12_000, 4_000);
        host = more.gateway;
        if (more.work) await host.result(more.work.work_id, scripted(more.work));
        at.queue("queue at the end");
        await host.close();
        const held = await morning(at, marker);
        return `the rule handed in (clock ${o.behind ? `${o.behind / DAY} days behind` : "right"}): ${word(offered)}; offers ahead of and behind the hour (${o.hour}${o.asks ? ", the host asks and its model is down" : ", the host asks for no work"}): ${word(q1)}, ${word(q2)}; the work behind the hour: ${word(next.work)}, holds the rule: ${in_piece}; its result: ${word(taken)}; the rule handed in again unchanged: ${word(again)}, work behind it: ${more.work ? `work, holds the rule: ${holds(more.work, marker)}` : "idle"}; records of the rule in a new session: ${held}`;
    };
}
cases["e0-waits-clock-right-hour-played"] = { build: "shim", run: waited("e0waitwort", { behind: 0, hour: "played", asks: false }) };
cases["e1-waits-31d-behind-hour-played"] = { build: "shim", before: behind(31), run: waited("e1waitwort", { behind: 31 * DAY, hour: "played", asks: false }) };
cases["e2-waits-31d-behind-hour-real"] = { build: "shim", before: behind(31), run: waited("e2waitwort", { behind: 31 * DAY, hour: "real", asks: false }) };
cases["e3-waits-8d-behind-model-down-hour-played"] = { build: "shim", before: behind(8), run: waited("e3waitwort", { behind: 8 * DAY, hour: "played", asks: true }) };
cases["e4-waits-8d-behind-model-down-hour-real"] = { build: "shim", before: behind(8), run: waited("e4waitwort", { behind: 8 * DAY, hour: "real", asks: true }) };
cases["e5-waits-8d-behind-hour-played"] = { build: "shim", before: behind(8), run: waited("e5waitwort", { behind: 8 * DAY, hour: "played", asks: false }) };
cases["e6-waits-clock-right-model-down-hour-played"] = { build: "shim", run: waited("e6waitwort", { behind: 0, hour: "played", asks: true }) };
cases["e7-waits-clock-right-hour-real"] = { build: "shim", run: waited("e7waitwort", { behind: 0, hour: "real", asks: false }) };
cases["e8-waits-clock-right-model-down-hour-real"] = { build: "shim", run: waited("e8waitwort", { behind: 0, hour: "real", asks: true }) };
cases["e9-waits-6d-behind-model-down-hour-played"] = { build: "shim", before: behind(6), run: waited("e9waitwort", { behind: 6 * DAY, hour: "played", asks: true }) };

/** As `killed`, with the daemon's process id read ahead of the send, so that the kill lands `delay` ms behind it. */
function killed_fast(prefix: string, rounds: number, where: "inside-result" | "inside-offer", most_ms: number): Run {
    return async (at) => {
        const counts: number[] = [];
        const seen: Record<string, number> = {};
        for (let round = 0; round < rounds; round += 1) {
            const marker = `${prefix}${round}wort`;
            let host = await evening(at, `host${round}a`);
            let told = "";
            if (where === "inside-offer") {
                const pids = at.daemonPids();
                const delay = (round / rounds) * most_ms;
                host.send({ capture: { request_id: host.id(), handle: host.handle, deadline_ms: 5_000, offer: { parts: [part(marker)] } } });
                if (delay >= 1) await sleep(delay);
                for (const pid of pids) process.kill(pid, "SIGKILL");
                at.note(`SIGKILL to the daemon (pid ${pids.join(", ")}) ${delay.toFixed(1)} ms behind the offer's send`);
                const first = await host.answer(7_000);
                host = await started_again(at, host, `host${round}b`);
                at.queue("queue behind the new start");
                const again = await host.offer([part(marker)]);
                told = `offer ${word(first)}, again ${word(again)}`;
                seen[`offer ${word(first)}`] = (seen[`offer ${word(first)}`] ?? 0) + 1;
                const next = await until_work(at, host, 20_000, 1_000);
                host = next.gateway;
                if (next.work) told += `; result ${word(await host.result(next.work.work_id, scripted(next.work)))}`;
            } else {
                await host.offer([part(marker)]);
                const piece = await host.work();
                const pids = at.daemonPids();
                const delay = (round / rounds) * most_ms;
                host.send({ capture: { request_id: host.id(), handle: host.handle, deadline_ms: 5_000, result: { work_id: piece.work_id, output: scripted(piece) } } });
                if (delay >= 1) await sleep(delay);
                for (const pid of pids) process.kill(pid, "SIGKILL");
                at.note(`SIGKILL to the daemon (pid ${pids.join(", ")}) ${delay.toFixed(1)} ms behind the result's send`);
                const first = await host.answer(7_000);
                host = await started_again(at, host, `host${round}b`);
                at.queue("queue behind the new start");
                const old = await host.result(piece.work_id, scripted(piece));
                const more = await until_work(at, host, 6_000, 1_000);
                host = more.gateway;
                const second = more.work ? await host.result(more.work.work_id, scripted(more.work)) : null;
                told = `result ${word(first)}; old result again ${word(old)}; then ${more.work ? `the piece again, result ${word(second)}` : "idle"}`;
                const kind = `result ${word(first)}, then ${more.work ? "the piece again" : "idle"}`;
                seen[kind] = (seen[kind] ?? 0) + 1;
            }
            await host.close();
            counts.push(await morning(at, marker, `morning${round}`));
            at.note(`ROUND ${round} (${where}): ${told}; records of the rule: ${counts[counts.length - 1]}`);
        }
        const tally = [0, 1, 2].map((n) => `${counts.filter((count) => count === n).length} round(s) with ${n}`).join(", ");
        return `${rounds} rounds, the daemon killed ${where} 0 to ${most_ms} ms behind the send: ${JSON.stringify(seen)}; records of each round's rule: [${counts.join(",")}]: ${tally}`;
    };
}
cases["x5-killed-inside-result-fast"] = { build: "plain", run: killed_fast("xe", 40, "inside-result", 20) };
cases["x6-killed-inside-offer-fast"] = { build: "plain", run: killed_fast("xf", 30, "inside-offer", 6) };

// ---- the date of a part against the user's file (the contract: "leaves it out unless its date is later than ...
// the last change of the user's file"; "A part first left out for its date alone can be queued as new when handed
// in again past those times") ----
function with_user_file(marker: string, seconds_behind: number): Run {
    return async (at) => {
        let host = await evening(at);
        if (seconds_behind) at.setClock(-seconds_behind);
        const first = await host.offer([part(marker)]);
        at.queue("queue behind the offer under the clock that is behind");
        const idle = await host.work();
        if (idle?.outcome === "work") await host.result(idle.work_id, scripted(idle));
        const before = await morning(at, marker, "morning-before");
        if (seconds_behind) at.setClock(5);
        const again = await host.offer([part(marker)]);
        at.queue("queue behind the same offer once the clock has caught up");
        const next = await until_work(at, host, 20_000, 2_000);
        host = next.gateway;
        const taken = next.work ? await host.result(next.work.work_id, scripted(next.work)) : null;
        await host.close();
        const held = await morning(at, marker);
        return `user file present; offer under a clock ${seconds_behind} s behind the file's last change: ${word(first)}; work: ${word(idle)}; records then: ${before}; the same offer once the clock has caught up: ${word(again)}; work: ${word(next.work)}; result: ${word(taken)}; records of the rule: ${held}`;
    };
}
const user_file = (at: Case) => at.userFile('{ "memory": { "auto_capture": true } }\n');
cases["u0-user-file-clock-right"] = { build: "shim", before: user_file, run: with_user_file("u0filewort", 0) };
cases["u1-user-file-clock-back-1h"] = { build: "shim", before: user_file, run: with_user_file("u1filewort", HOUR) };
cases["u2-user-file-clock-back-8d"] = { build: "shim", before: user_file, run: with_user_file("u2filewort", 8 * DAY) };

// A1: the clock runs 31 days ahead at the hand-in and is set right (back) behind it.
cases["a1-waits-31d-ahead-hour-played"] = { build: "shim", before: (at) => at.setClock(31 * DAY), run: waited("a1waitwort", { behind: -31 * DAY, hour: "played", asks: false }) };
cases["a2-waits-1h-ahead-hour-played"] = { build: "shim", before: (at) => at.setClock(HOUR), run: waited("a2waitwort", { behind: -HOUR, hour: "played", asks: false }) };

// L4: the host that holds the lease stays alive and hands nothing back; a second gateway of the same session asks.
cases["l4-lease-lapses-holder-alive"] = { build: "plain", run: async (at) => {
    const marker = "holderwort";
    const holder = await evening(at, "holder");
    await holder.offer([part(marker)]);
    const first = await holder.work();
    const leased = Date.now();
    let second = await evening(at, "second");
    const next = await until_work(at, second, 400_000, 10_000);
    second = next.gateway;
    const gap = (Date.now() - leased) / 1000;
    const taken = next.work ? await second.result(next.work.work_id, scripted(next.work)) : null;
    const late = await holder.result(first.work_id, scripted(first));
    await holder.close();
    await second.close();
    const held = await morning(at, marker);
    return `first work: ${word(first)}, lease_ms ${first?.lease_ms}; the holder hands nothing back; a second gateway of the session is handed the piece ${gap.toFixed(0)} s behind the first lease (idle until then): ${word(next.work)}; its result: ${word(taken)}; the holder's late result: ${word(late)}; records of the rule: ${held}`;
}};
// L5: the same under a stopped holder and a clock set back one hour right behind the lease.
cases["l5-lease-lapses-holder-alive-back-1h"] = { build: "shim", run: async (at) => {
    const marker = "holderback";
    const holder = await evening(at, "holder");
    await holder.offer([part(marker)]);
    const first = await holder.work();
    const leased = Date.now();
    at.setClock(-HOUR);
    let second = await evening(at, "second");
    const next = await until_work(at, second, 400_000, 10_000);
    second = next.gateway;
    const gap = (Date.now() - leased) / 1000;
    const taken = next.work ? await second.result(next.work.work_id, scripted(next.work)) : null;
    const late = await holder.result(first.work_id, scripted(first));
    await holder.close();
    await second.close();
    const held = await morning(at, marker);
    return `first work: ${word(first)}; clock set back 1 h behind the lease; the holder hands nothing back; a second gateway is handed the piece ${gap.toFixed(0)} s behind the first lease: ${word(next.work)}; its result: ${word(taken)}; the holder's late result: ${word(late)}; records of the rule: ${held}`;
}};
cases["l6-lease-lapses-holder-alive-sleep-8h"] = { build: "shim", run: async (at) => {
    const marker = "holdersleep";
    const holder = await evening(at, "holder");
    await holder.offer([part(marker)]);
    const first = await holder.work();
    const leased = Date.now();
    at.setClock(8 * HOUR);
    let second = await evening(at, "second");
    const next = await until_work(at, second, 400_000, 10_000);
    second = next.gateway;
    const gap = (Date.now() - leased) / 1000;
    const taken = next.work ? await second.result(next.work.work_id, scripted(next.work)) : null;
    const late = await holder.result(first.work_id, scripted(first));
    await holder.close();
    await second.close();
    const held = await morning(at, marker);
    return `first work: ${word(first)}; system clock +8 h behind the lease (the elapsed clock stands); a second gateway is handed the piece ${gap.toFixed(0)} s behind the first lease: ${word(next.work)}; its result: ${word(taken)}; the holder's late result: ${word(late)}; records of the rule: ${held}`;
}};

// R3: the daemon is stopped (SIGSTOP) and the person runs the host command's status, stop, start on it.
cases["r3-host-commands-on-a-stopped-daemon"] = { build: "plain", run: async (at) => {
    const marker = "frozenwort";
    let host = await evening(at);
    await host.offer([part(marker)]);
    const work = await host.work();
    at.signalDaemon("SIGSTOP");
    const frozen = at.daemonPids();
    const timed = (command: string, args: string[]) => {
        const began = Date.now();
        const ran = at.host(args, 180_000);
        at.state(`${command} (took ${((Date.now() - began) / 1000).toFixed(1)} s)`, ran);
        let state = "?";
        try { const answer = JSON.parse(ran.out); state = `${answer.state}/${answer.reason}${answer.remediation ? `/${answer.remediation}` : ""}`; } catch {}
        return `${state} in ${((Date.now() - began) / 1000).toFixed(0)} s`;
    };
    const status = timed("status", ["status"]);
    const probe = new Gateway(at, "bind-under-stop");
    const bound = await probe.bind("session-probe");
    await probe.close();
    const stop = timed("stop", ["stop"]);
    const alive = () => frozen.filter((pid) => { try { process.kill(pid, 0); return fs.existsSync(`/proc/${pid}/exe`); } catch { return false; } });
    at.note(`behind stop: the stopped daemon's process still exists: ${alive().length > 0}; daemons under the data root: ${at.daemonPids().join(", ") || "none"}`);
    const start = timed("start", ["start"]);
    at.note(`behind start: the stopped daemon's process still exists: ${alive().length > 0}; daemons under the data root: ${at.daemonPids().join(", ") || "none"}`);
    for (const pid of alive()) { process.kill(pid, "SIGCONT"); at.note(`SIGCONT to the first daemon (pid ${pid})`); }
    await sleep(3_000);
    const both = at.daemonPids();
    at.note(`3 s behind SIGCONT: daemons under the data root: ${both.join(", ") || "none"}`);
    const status2 = timed("status", ["status"]);
    try { host.child.kill("SIGKILL"); } catch {}
    host = await evening(at, "host2");
    const old = await host.result(work.work_id, scripted(work));
    const next = await until_work(at, host, 30_000, 2_000);
    host = next.gateway;
    const taken = next.work ? await host.result(next.work.work_id, scripted(next.work)) : null;
    await host.close();
    const held = await morning(at, marker);
    return `daemon stopped by SIGSTOP behind a lease: status: ${status}; a Bind: ${bound?.refusal ?? (bound?.handle ? "bound" : "no answer")}; stop: ${stop}; start: ${start}; daemons behind SIGCONT: ${both.length}; status: ${status2}; the old lease's result: ${word(old)}; the piece again: ${word(next.work)}; its result: ${word(taken)}; records of the rule: ${held}`;
}};
import * as fs from "node:fs";

// S7: the gateway is stopped while the host writes the result; the host's wait (deadline and 250 ms) ends; the gateway goes on.
cases["s7-gateway-stopped-at-result-line"] = { build: "plain", run: async (at) => {
    const marker = "vorpalline";
    let host = await evening(at);
    await host.offer([part(marker)]);
    const work = await host.work();
    host.signal("SIGSTOP");
    host.send({ capture: { request_id: host.id(), handle: host.handle, deadline_ms: 5_000, result: { work_id: work.work_id, output: scripted(work) } } });
    at.note("the host's wait for the answer (5,000 ms and 250 ms of grace) ends with none; the gateway stays stopped 8 s in all");
    await sleep(8_000);
    host.signal("SIGCONT");
    const late = await host.answer(9_000);
    const again = await host.result(work.work_id, scripted(work));
    const after = await host.work();
    await host.close();
    const held = await morning(at, marker);
    return `the result's line written to a stopped gateway; the answer that came 8 s later, behind the host's wait: ${word(late)}; the same result again: ${word(again)}; work: ${word(after)}; records of the rule: ${held}`;
}};

// ---- the slow disk (build `slow`: the tip's objects linked with slowshim.so, whose fsync and fdatasync wait first) ----
/** One whole turn under a disk whose every sync waits `seconds`: the host follows the contract's table of actions
 *  (an `unavailable` is sent again) until the rule is stored or `most` ms have passed. */
function slow_disk(marker: string, seconds: number, most: number, only?: "work" | "result"): Run {
    return async (at) => {
        const said: string[] = [];
        const began = Date.now();
        let host = await evening(at);
        if (!only) at.setDisk(seconds);
        let offered = await host.offer([part(marker)]);
        said.push(`offer ${word(offered)}`);
        for (let tries = 0; offered?.outcome !== "accepted" && tries < 5; tries += 1) {
            host = await alive(at, host, `host-o${tries}`);
            offered = await host.offer([part(marker)]);
            said.push(`offer again ${word(offered)}`);
        }
        at.queue("queue behind the offers");
        let stored = false;
        let pieces = 0;
        while (!stored && Date.now() - began < most) {
            host = await alive(at, host, `host-w${pieces}`);
            if (only === "work") at.setDisk(seconds);
            const work = await host.work();
            if (only === "work") at.setDisk(0);
            said.push(`work ${word(work)}`);
            if (work?.outcome !== "work") { await sleep(10_000); continue; }
            pieces += 1;
            if (only === "result") at.setDisk(seconds);
            let back = await host.result(work.work_id, scripted(work));
            said.push(`result ${word(back)}`);
            for (let tries = 0; back?.outcome === "unavailable" && tries < 3; tries += 1) {
                await sleep(2_000);
                host = await alive(at, host, `host-r${pieces}-${tries}`);
                back = await host.result(work.work_id, scripted(work));
                said.push(`result again ${word(back)}`);
            }
            if (only === "result") at.setDisk(0);
            if (back?.outcome === "taken") stored = true;
            if (back?.outcome === "expired") {
                const found = await host.find(marker);
                said.push(`find ${found?.results?.length ?? word(found)} result(s)`);
                if (found?.results?.length) stored = true;
            }
        }
        const seconds_taken = (Date.now() - began) / 1000;
        at.setDisk(0);
        at.queue("queue at the end");
        await host.close();
        const held = await morning(at, marker);
        const tally: Record<string, number> = {};
        for (const line of said) tally[line] = (tally[line] ?? 0) + 1;
        return `each sync of the daemon waits ${seconds} s${only ? ` at the ${only} alone` : ""}: what the host was answered, in order: ${said.join(", ")}; counts: ${JSON.stringify(tally)}; pieces handed out: ${pieces}; ${seconds_taken.toFixed(0)} s from the first offer to the end; records of the rule: ${held}`;
    };
}
cases["d0-disk-sync-0s"] = { build: "slow", run: slow_disk("d0diskwort", 0, 60_000) };
cases["d1-disk-sync-1s"] = { build: "slow", run: slow_disk("d1diskwort", 1, 300_000) };
cases["d2-disk-sync-3s"] = { build: "slow", run: slow_disk("d2diskwort", 3, 600_000) };
cases["d3-disk-sync-6s"] = { build: "slow", run: slow_disk("d3diskwort", 6, 900_000) };
cases["d4-disk-sync-6s-at-work"] = { build: "slow", run: slow_disk("d4diskwort", 6, 900_000, "work") };
cases["d5-disk-sync-6s-at-result"] = { build: "slow", run: slow_disk("d5diskwort", 6, 900_000, "result") };

cases["e10-waits-29d-behind-hour-played"] = { build: "shim", before: behind(29), run: waited("e10waitwort", { behind: 29 * DAY, hour: "played", asks: false }) };
// E11: as e1, with the daemon restarted behind the clock's correction (a reboot behind the time service's step).
cases["e11-waits-31d-behind-restart-hour-played"] = { build: "shim", before: behind(31), run: async (at) => {
    const marker = "e11waitwort";
    let host = await evening(at);
    const offered = await host.offer([part(marker, "m-1")]);
    at.setClock(0);
    await host.close();
    at.restart();
    host = await evening(at, "host2");
    const q1 = await host.offer([{ id: "m-2", by: "user", text: "Use four spaces in this project, first reminder." }]);
    for (const step of [1_200, 1_200, 1_205]) at.setClock(at.offset + step);
    at.queue("queue ahead of the offer behind the hour");
    const q2 = await host.offer([{ id: "m-3", by: "user", text: "Use four spaces in this project, second reminder." }]);
    at.queue("queue behind the offer behind the hour");
    const next = await until_work(at, host, 60_000, 5_000);
    host = next.gateway;
    const in_piece = holds(next.work, marker);
    const taken = next.work ? await host.result(next.work.work_id, scripted(next.work)) : null;
    await host.close();
    const held = await morning(at, marker);
    return `the rule handed in (clock 31 days behind): ${word(offered)}; the clock set right and the daemon restarted; offers ahead of and behind the hour (played): ${word(q1)}, ${word(q2)}; the work behind the hour: ${word(next.work)}, holds the rule: ${in_piece}; its result: ${word(taken)}; records of the rule in a new session: ${held}`;
}};

// D6: each sync waits 6 s for the first minute of the turn; then the disk is fast again.
cases["d6-disk-sync-6s-for-a-minute"] = { build: "slow", run: async (at) => {
    const marker = "d6diskwort";
    const said: string[] = [];
    let host = await evening(at);
    at.setDisk(6);
    const began = Date.now();
    let offered = await host.offer([part(marker)]);
    said.push(`offer ${word(offered)}`);
    while (offered?.outcome !== "accepted") { offered = await host.offer([part(marker)]); said.push(`offer again ${word(offered)}`); }
    let work = null;
    while (!work) {
        if (Date.now() - began > 60_000 && at.lines.every((line) => !line.includes("now waits 0 s"))) at.setDisk(0);
        const answer = await host.work();
        said.push(`work ${word(answer)}`);
        if (answer?.outcome === "work") work = answer; else await sleep(5_000);
    }
    const taken = await host.result(work.work_id, scripted(work));
    said.push(`result ${word(taken)}`);
    at.queue();
    await host.close();
    const held = await morning(at, marker);
    return `each sync waits 6 s for the first 60 s, then 0 s: ${said.join(", ")}; ${((Date.now() - began) / 1000).toFixed(0)} s in all; records of the rule: ${held}`;
}};

// ---- the rest of up to six hours behind three readings that failed, and a clock that is set back inside it ----
function rest(marker: string, o: { into_rest_s: number; back_s: number }): Run {
    return async (at) => {
        let host = await evening(at);
        await host.offer([part(marker)]);
        const said: string[] = [];
        // three readings whose output the build cannot use
        for (let n = 0; n < 3; n += 1) {
            const next = await until_work(at, host, 300_000, 2_000);
            host = next.gateway;
            if (!next.work) { said.push("no piece"); break; }
            const back = await host.result(next.work.work_id, "this is no JSON document");
            said.push(`unusable output ${n + 1}: ${word(back)} (the piece came ${next.seconds.toFixed(0)} s behind the ask)`);
            at.queue(`queue behind unusable output ${n + 1}`);
        }
        const rests_from = at.offset;
        const probe = async (label: string) => {
            const answer = await host.work();
            at.queue(`queue at ${label}`);
            if (answer?.outcome === "work") await host.result(answer.work_id, scripted(answer));
            return `${label}: ${word(answer)}`;
        };
        said.push(await probe("the ask right behind the third"));
        // the clock is played forward into the rest, then set back
        at.setClock(at.offset + o.into_rest_s);
        said.push(await probe(`${o.into_rest_s} s into the rest`));
        if (o.back_s) {
            at.setClock(at.offset - o.back_s);
            said.push(await probe(`right behind the clock's set-back of ${o.back_s} s`));
        }
        // how long from here until the piece comes again, by played minutes
        let waited = 0;
        let came = false;
        for (; waited <= 8 * 3_600 && !came; waited += 600) {
            const answer = await host.work();
            if (answer?.outcome === "work") { await host.result(answer.work_id, scripted(answer)); came = true; break; }
            at.setClock(at.offset + 600);
        }
        at.queue("queue at the end");
        await host.close();
        const held = await morning(at, marker);
        const total = at.offset - rests_from + o.back_s;
        return `${said.join("; ")}; behind that the piece came again after ${waited} more played seconds (steps of 600 s): the rest lasted about ${(total / 3600).toFixed(1)} h of the person's time in all; records of the rule: ${held}`;
    };
}
cases["g0-rest-no-step"] = { build: "shim", run: rest("g0restwort", { into_rest_s: 5 * 3_600, back_s: 0 }) };
cases["g1-rest-back-1d-after-5h"] = { build: "shim", run: rest("g1restwort", { into_rest_s: 5 * 3_600, back_s: 86_400 }) };
cases["g2-rest-back-1h-after-5h"] = { build: "shim", run: rest("g2restwort", { into_rest_s: 5 * 3_600, back_s: 3_600 }) };

// ---- a source deletion between two steps, and a mismatched version (the other two events of the statement) ----
function delete_memory(at: Case) {
    const ran = at.host(["workspace", "delete-memory", "--workspace", "ws-h696", "--operator", "h696"]);
    at.note(`operator: workspace delete-memory: exit ${ran.status}; stdout: ${ran.out.slice(0, 300)}; stderr: ${ran.err.slice(0, 200)}`);
    return `exit ${ran.status} ${ran.out.slice(0, 80)}`;
}
cases["v1-delete-memory-between-work-and-result"] = { build: "plain", run: async (at) => {
    const marker = "deletedwort";
    const host = await evening(at);
    await host.offer([part(marker)]);
    const work = await host.work();
    const deleted = delete_memory(at);
    at.queue("queue behind the delete");
    const late = await host.result(work.work_id, scripted(work));
    const then = await morning(at, marker, "morning-behind-the-late-result");
    const again = await host.offer([part(marker)]);
    at.queue("queue behind the same offer again");
    const more = await until_work(at, host, 12_000, 3_000);
    const taken = more.work ? await more.gateway.result(more.work.work_id, scripted(more.work)) : null;
    await more.gateway.close();
    const held = await morning(at, marker);
    return `delete-memory between work and result: ${deleted}; the result behind it: ${word(late)}; records then: ${then}; the same part handed in again: ${word(again)}; work: ${more.work ? `work (holds the words: ${holds(more.work, marker)}), result ${word(taken)}` : "idle"}; records: ${held}`;
}};
cases["v2-delete-memory-while-the-part-waits"] = { build: "plain", run: async (at) => {
    const marker = "deletedwait";
    const host = await evening(at);
    await host.offer([part(marker)]);
    const deleted = delete_memory(at);
    at.queue("queue behind the delete");
    const work = await host.work();
    const again = await host.offer([part(marker)]);
    const more = await until_work(at, host, 12_000, 3_000);
    const taken = more.work ? await more.gateway.result(more.work.work_id, scripted(more.work)) : null;
    await more.gateway.close();
    const held = await morning(at, marker);
    return `delete-memory while the part waits: ${deleted}; work behind it: ${word(work)}; the same part handed in again: ${word(again)}; work: ${more.work ? `work (holds the words: ${holds(more.work, marker)}), result ${word(taken)}` : "idle"}; records: ${held}`;
}};
cases["v3-mismatched-version"] = { build: "plain", run: async (at) => {
    const marker = "versionwort";
    const nine = new Gateway(at, "version-9");
    const refused = await nine.ask({ bind: { request_id: nine.id(), versions: [9], workspace: "ws-h696", principal: "ada", host_session: SESSION, sources: ["memory"], operations: ["find", "read", "capture", "infer"] } });
    const second = await nine.ask({ bind: { request_id: nine.id(), versions: [9, 2], workspace: "ws-h696", principal: "ada", host_session: SESSION, sources: ["memory"], operations: ["find", "read", "capture", "infer"] } });
    await nine.close();
    const one = new Gateway(at, "version-1");
    const bound = await one.ask({ bind: { request_id: one.id(), versions: [1], workspace: "ws-h696", principal: "ada", host_session: SESSION, sources: ["memory"], operations: ["find", "read", "capture", "infer"] } });
    one.handle = bound?.handle ?? "";
    const offered = await one.offer([part(marker)]);
    const asked = await one.work();
    await one.close();
    const held = await morning(at, marker);
    return `Bind that lists version 9 alone: ${refused?.refusal ?? JSON.stringify(refused).slice(0, 120)}; a second Bind on that gateway with 9 and 2: ${second?.refusal ?? `bound under version ${second?.version}`}; Bind with version 1: bound under version ${bound?.version}; an offer on it: ${offered?.refusal ?? word(offered)}; a work on it: ${asked?.refusal ?? word(asked)}; records: ${held}`;
}};

// ---- another reader of one stamp: Find's expiry rule for a rejected approach (`Expires at`) ----
const DAY_MS = 86_400_000;
function approach(marker: string, expires_at_ms: number) {
    return { category: "REJECTED_APPROACH", summary: `Trigger: flying the ${marker}\nRejected strategy: a steel frame\nRejection reason: it is too heavy\nExpires at: ${expires_at_ms}`, rationale: "" };
}
async function put(host: Gateway, content: object, write_id: string) {
    return host.ask({ write: { request_id: host.id(), handle: host.handle, source: "memory", write_id, deadline_ms: 5_000, put: { content } } });
}
/** The expiry that the product's own memory tool gives a rejected approach that states none
 *  (`packages/opencode-plugin/src/tools/eidnara-memory/execute.ts`: `Math.ceil((Date.now() + 90 days) / day) * day`),
 *  by the clock of a writer that reads `offset_s` seconds off the worker's. */
const tool_expiry = (offset_s: number) => Math.ceil((Date.now() + offset_s * 1_000 + 90 * DAY_MS) / DAY_MS) * DAY_MS;
function expiry_case(marker: string, days_behind: number): Run {
    return async (at) => {
        const host = await evening(at);
        const stamp = tool_expiry(-days_behind * DAY);
        const written = await put(host, approach(marker, stamp), `w-${marker}`);
        const under_the_writers_clock = await host.find(marker);
        if (days_behind) at.setClock(0);
        const found = await host.find(marker);
        const key = under_the_writers_clock?.results?.[0]?.key ?? found?.results?.[0]?.key;
        const read = key ? await host.read(key, 1) : null;
        await host.close();
        const in_days = ((stamp - Date.now()) / DAY_MS).toFixed(1);
        return `a rejected approach written with the tool's own expiry (the writer's clock + 90 days, up to a day's end) while the clock is ${days_behind} days behind: ${word(written)}; Find under that clock: ${under_the_writers_clock?.results?.length} result(s); the stamp stands ${in_days} days from the right time; Find once the clock is right: ${found?.results?.length} result(s); Read of its key: ${word(read)}`;
    };
}
cases["y0-expiry-clock-right"] = { build: "shim", run: expiry_case("y0kite", 0) };
cases["y1-expiry-written-91d-behind"] = { build: "shim", before: behind(91), run: expiry_case("y1kite", 91) };
cases["y2-expiry-written-31d-behind"] = { build: "shim", before: behind(31), run: expiry_case("y2kite", 31) };
// Y3: an approach whose time ran out ten days ago, found again while the clock runs 31 days behind.
cases["y3-expired-approach-under-a-clock-behind"] = { build: "shim", run: async (at) => {
    const marker = "y3kite";
    const host = await evening(at);
    const written = await put(host, approach(marker, Date.now() - 10 * DAY_MS), `w-${marker}`);
    const right = await host.find(marker);
    at.setClock(-31 * DAY);
    const behind_clock = await host.find(marker);
    at.setClock(0);
    const again = await host.find(marker);
    await host.close();
    return `an approach whose expiry lies 10 days back: ${word(written)}; Find with the clock right: ${right?.results?.length} result(s); Find while the clock reads 31 days behind: ${behind_clock?.results?.length} result(s); Find once it is right again: ${again?.results?.length} result(s)`;
}};

// ---- the date rule's stored stamp: a restore from an archive made while the clock ran ahead ----
function operator(at: Case, act: string) {
    const ran = at.host(["workspace", act, "--workspace", "ws-h696", "--operator", "h696"]);
    at.note(`operator: workspace ${act}: exit ${ran.status}; stdout: ${ran.out.slice(0, 200)}; stderr: ${ran.err.slice(0, 200)}`);
    return `exit ${ran.status}`;
}
function restored(marker: string, ahead_s: number): Run {
    return async (at) => {
        let host = await evening(at);
        for (let tries = 0; tries < 30; tries += 1) {
            const ready = await host.offer([{ id: "m-0", by: "user", text: "Use four spaces in this project, first reminder." }]);
            if (ready?.outcome === "accepted") break;
            await sleep(1_000);
        }
        const w0 = await host.work();
        if (w0?.outcome === "work") await host.result(w0.work_id, scripted(w0));
        if (ahead_s) at.setClock(ahead_s);
        const archived = operator(at, "archive");
        const restore = operator(at, "restore");
        if (ahead_s) at.setClock(0);
        await host.close();
        host = await evening(at, "host2");
        const first = await host.offer([part(marker)]);
        at.queue("queue behind the offer that follows the restore");
        const idle = await host.work();
        if (idle?.outcome === "work") await host.result(idle.work_id, scripted(idle));
        const before = await morning(at, marker, "morning-before");
        await host.close();
        at.restart();
        host = await evening(at, "host3");
        const again = await host.offer([part(marker)]);
        const still = await host.work();
        if (still?.outcome === "work") await host.result(still.work_id, scripted(still));
        const after_restart = await morning(at, marker, "morning-behind-the-restart");
        if (ahead_s) at.setClock(ahead_s + 10);
        const caught = await host.offer([part(marker)]);
        const next = await until_work(at, host, 12_000, 3_000);
        if (next.work) await next.gateway.result(next.work.work_id, scripted(next.work));
        await next.gateway.close();
        const held = await morning(at, marker);
        return `archive ${archived}, restore ${restore}, made while the clock ran ${ahead_s} s ahead; the clock set right; a rule handed in then: ${word(first)}, work ${word(idle)}, records ${before}; behind a restart of the daemon the same part again: ${word(again)}, work ${word(still)}, records ${after_restart}; once the clock has passed the restore's stamp the same part again: ${word(caught)}, work ${word(next.work)}, records ${held}`;
    };
}
cases["z0-restore-clock-right"] = { build: "shim", run: restored("z0restorewort", 0) };
cases["z1-restore-made-1d-ahead"] = { build: "shim", run: restored("z1restorewort", DAY) };
cases["z2-restore-made-31d-ahead"] = { build: "shim", run: restored("z2restorewort", 31 * DAY) };
cases["z3-restore-made-8d-ahead"] = { build: "shim", run: restored("z3restorewort", 8 * DAY) };

// Z4: the operator's cure for z2: a second archive and restore under the right clock.
cases["z4-restore-made-31d-ahead-then-again"] = { build: "shim", run: async (at) => {
    const marker = "z4restorewort";
    let host = await evening(at);
    for (let tries = 0; tries < 30; tries += 1) {
        const ready = await host.offer([{ id: "m-0", by: "user", text: "Use four spaces in this project, first reminder." }]);
        if (ready?.outcome === "accepted") break;
        await sleep(1_000);
    }
    const w0 = await host.work();
    if (w0?.outcome === "work") await host.result(w0.work_id, scripted(w0));
    at.setClock(31 * DAY);
    operator(at, "archive");
    operator(at, "restore");
    at.setClock(0);
    await host.close();
    host = await evening(at, "host2");
    const first = await host.offer([part(marker)]);
    const idle = await host.work();
    const archived = operator(at, "archive");
    const restore = operator(at, "restore");
    await host.close();
    await sleep(1_500);
    host = await evening(at, "host3");
    const again = await host.offer([part(marker)]);
    const next = await until_work(at, host, 12_000, 3_000);
    if (next.work) await next.gateway.result(next.work.work_id, scripted(next.work));
    await next.gateway.close();
    const held = await morning(at, marker);
    return `restore made while the clock ran 31 days ahead; clock set right; a rule handed in: ${word(first)}, work ${word(idle)}; then archive ${archived} and restore ${restore} once more under the right clock; the same part again: ${word(again)}, work ${word(next.work)}; records: ${held}`;
}};
// Z5: capture turned off and on again in the user's file while the clock runs ahead; then the clock is set right.
function switched(marker: string, ahead_s: number): Run {
    return async (at) => {
        const off = '{ "memory": { "auto_capture": false } }\n';
        const on = '{ "memory": { "auto_capture": true } }\n';
        let host = await evening(at);
        if (ahead_s) at.setClock(ahead_s);
        at.userFile(off);
        await sleep(1_200);
        await host.close();
        host = await evening(at, "host-off");
        const denied = await host.offer([{ id: "m-0", by: "user", text: "Said while capture is off." }]);
        at.userFile(on);
        await sleep(1_200);
        await host.close();
        host = await evening(at, "host-on");
        const back_on = await host.offer([{ id: "m-9", by: "user", text: "Use four spaces in this project, said once capture is on again." }]);
        const w9 = await host.work();
        if (w9?.outcome === "work") await host.result(w9.work_id, scripted(w9));
        if (ahead_s) at.setClock(0);
        await host.close();
        host = await evening(at, "host2");
        const first = await host.offer([part(marker)]);
        at.queue("queue behind the offer that follows the clock's correction");
        const idle = await host.work();
        if (idle?.outcome === "work") await host.result(idle.work_id, scripted(idle));
        const before = await morning(at, marker, "morning-before");
        await host.close();
        at.restart();
        host = await evening(at, "host3");
        const again = await host.offer([part(marker)]);
        const still = await host.work();
        if (still?.outcome === "work") await host.result(still.work_id, scripted(still));
        const after_restart = await morning(at, marker, "morning-behind-the-restart");
        if (ahead_s) at.setClock(ahead_s + 30);
        const caught = await host.offer([part(marker)]);
        const next = await until_work(at, host, 12_000, 3_000);
        if (next.work) await next.gateway.result(next.work.work_id, scripted(next.work));
        await next.gateway.close();
        const held = await morning(at, marker);
        return `capture turned off in the user's file (an offer then: ${word(denied)}) and on again (an offer then: ${word(back_on)}) while the clock ran ${ahead_s} s ahead; the clock set right; a rule handed in then: ${word(first)}, work ${word(idle)}, records ${before}; behind a restart of the daemon the same part again: ${word(again)}, work ${word(still)}, records ${after_restart}; once the clock has passed that time the same part again: ${word(caught)}, work ${word(next.work)}, records ${held}`;
    };
}
cases["z5-capture-on-again-clock-right"] = { build: "shim", run: switched("z5switchwort", 0) };
cases["z6-capture-on-again-1d-ahead"] = { build: "shim", run: switched("z6switchwort", DAY) };
cases["z7-capture-on-again-31d-ahead"] = { build: "shim", run: switched("z7switchwort", 31 * DAY) };

// ---- the next morning: the daemon starts under a clock that is wrong (an empty battery clock, a long sleep) ----
function morning_start(marker: string, offset_s: number): Run {
    return async (at) => {
        let host = await evening(at);
        for (let tries = 0; tries < 30; tries += 1) {
            const ready = await host.offer([part(marker, "m-1")]);
            if (ready?.outcome === "accepted") break;
            await sleep(1_000);
        }
        const w0 = await host.work();
        const evening_result = w0?.outcome === "work" ? await host.result(w0.work_id, scripted(w0)) : null;
        await host.close();
        at.stop();
        at.setClock(offset_s);
        at.start();
        const yesterday = await morning(at, marker, "morning-yesterdays-rule");
        host = await evening(at, "host-morning");
        const second = `${marker}two`;
        let offered = null;
        for (let tries = 0; tries < 30; tries += 1) {
            offered = await host.offer([part(second, "m-2")]);
            if (offered?.outcome === "accepted") break;
            await sleep(1_000);
        }
        at.queue("queue behind the morning's offer");
        const next = await until_work(at, host, 20_000, 2_000);
        const taken = next.work ? await next.gateway.result(next.work.work_id, scripted(next.work)) : null;
        await next.gateway.close();
        const today = await morning(at, second, "morning-todays-rule");
        at.setClock(0);
        const after_yesterday = await morning(at, marker, "corrected-yesterdays-rule");
        const after_today = await morning(at, second, "corrected-todays-rule");
        return `evening: the rule stored (${word(evening_result)}); the daemon stopped; started under a clock ${offset_s} s off; the morning's Find of yesterday's rule: ${yesterday} record(s); a new rule: offer ${word(offered)}, work ${word(next.work)}, result ${word(taken)}, records ${today}; once the clock is right: yesterday's rule ${after_yesterday}, the morning's rule ${after_today}`;
    };
}
cases["m0-morning-clock-right"] = { build: "shim", run: morning_start("m0dawn", 0) };
cases["m1-morning-31d-behind"] = { build: "shim", run: morning_start("m1dawn", -31 * DAY) };
cases["m2-morning-400d-behind"] = { build: "shim", run: morning_start("m2dawn", -400 * DAY) };
cases["m3-morning-400d-ahead"] = { build: "shim", run: morning_start("m3dawn", 400 * DAY) };
cases["m4-morning-8h-ahead"] = { build: "shim", run: morning_start("m4dawn", 8 * HOUR) };
cases["m5-morning-20y-behind"] = { build: "shim", run: morning_start("m5dawn", -20 * 365 * DAY) };

// ---- a waiting part that the operator's delete cleared, handed in again behind the hour ----
/** A rule is handed in and waits; the operator deletes the workspace's memory, which clears the waiting text; the
 *  clock (where it ran behind) is set right; an hour with an offer on each side; then the host hands the part in again. */
function deleted_then_again(marker: string, o: { behind: number; hour: "real" | "played" | "none" }): Run {
    return async (at) => {
        let host = await evening(at);
        let offered = null;
        for (let tries = 0; tries < 30; tries += 1) {
            offered = await host.offer([part(marker, "m-1")]);
            if (offered?.outcome === "accepted") break;
            await sleep(1_000);
        }
        const deleted = delete_memory(at);
        at.queue("queue behind the delete");
        if (o.behind) at.setClock(0);
        const q1 = await host.offer([{ id: "m-2", by: "user", text: "Use four spaces in this project, first reminder." }]);
        const w1 = await host.work();
        if (w1?.outcome === "work") await host.result(w1.work_id, scripted(w1));
        if (o.hour === "real") {
            at.note("61.5 minutes pass by the worker's clock; nothing is touched meanwhile");
            await host.close();
            await sleep(61.5 * 60_000);
            host = await evening(at, "host-later");
        } else if (o.hour === "played") {
            for (const step of [1_200, 1_200, 1_205]) at.setClock(at.offset + step);
        }
        const q2 = await host.offer([{ id: "m-3", by: "user", text: "Use four spaces in this project, second reminder." }]);
        const w2 = await host.work();
        if (w2?.outcome === "work") await host.result(w2.work_id, scripted(w2));
        at.queue("queue ahead of the deleted part's second hand-in");
        const again = await host.offer([part(marker, "m-1")]);
        at.queue("queue behind the deleted part's second hand-in");
        const next = await until_work(at, host, 12_000, 3_000);
        host = next.gateway;
        const in_piece = holds(next.work, marker);
        const taken = next.work ? await host.result(next.work.work_id, scripted(next.work)) : null;
        await host.close();
        const held = await morning(at, marker);
        return `a rule handed in (clock ${o.behind ? `${o.behind / DAY} days behind` : "right"}): ${word(offered)}; workspace delete-memory while it waits: ${deleted}; offers ahead of and behind the hour (${o.hour}): ${word(q1)}, ${word(q2)}; the deleted part handed in again unchanged: ${word(again)}; work behind it: ${next.work ? `work, holds the deleted words: ${in_piece}` : "idle"}; its result: ${word(taken)}; records of the deleted rule in a new session: ${held}`;
    };
}
cases["vd0-deleted-waiting-part-clock-right-hour-played"] = { build: "shim", run: deleted_then_again("vd0gonewort", { behind: 0, hour: "played" }) };
cases["vd1-deleted-waiting-part-31d-behind-hour-played"] = { build: "shim", before: behind(31), run: deleted_then_again("vd1gonewort", { behind: 31 * DAY, hour: "played" }) };
cases["vd2-deleted-waiting-part-31d-behind-no-hour"] = { build: "shim", before: behind(31), run: deleted_then_again("vd2gonewort", { behind: 31 * DAY, hour: "none" }) };
cases["vd3-deleted-waiting-part-29d-behind-hour-played"] = { build: "shim", before: behind(29), run: deleted_then_again("vd3gonewort", { behind: 29 * DAY, hour: "played" }) };
cases["vd4-deleted-waiting-part-31d-behind-hour-real"] = { build: "shim", before: behind(31), run: deleted_then_again("vd4gonewort", { behind: 31 * DAY, hour: "real" }) };
cases["vd5-deleted-waiting-part-clock-right-hour-real"] = { build: "shim", run: deleted_then_again("vd5gonewort", { behind: 0, hour: "real" }) };

// VD6: as vd1, the part is one of `assistant`. VD7: as vd1, the delete falls between `work` and `result`.
cases["vd6-deleted-assistant-part-31d-behind-hour-played"] = { build: "shim", before: behind(31), run: async (at) => {
    const marker = "vd6gonewort";
    const one = { id: "m-1", by: "assistant", text: `The team calls the paper kite a ${marker} in this project.` };
    const host = await evening(at);
    let offered = null;
    for (let tries = 0; tries < 30; tries += 1) { offered = await host.offer([one]); if (offered?.outcome === "accepted") break; await sleep(1_000); }
    const deleted = delete_memory(at);
    at.setClock(0);
    await host.offer([{ id: "m-2", by: "user", text: "Use four spaces in this project, first reminder." }]);
    const w1 = await host.work();
    if (w1?.outcome === "work") await host.result(w1.work_id, scripted(w1));
    for (const step of [1_200, 1_200, 1_205]) at.setClock(at.offset + step);
    await host.offer([{ id: "m-3", by: "user", text: "Use four spaces in this project, second reminder." }]);
    const w2 = await host.work();
    if (w2?.outcome === "work") await host.result(w2.work_id, scripted(w2));
    const again = await host.offer([one]);
    const next = await until_work(at, host, 12_000, 3_000);
    const taken = next.work ? await next.gateway.result(next.work.work_id, relayed(next.work)) : null;
    await next.gateway.close();
    const held = await morning(at, marker);
    return `a part of assistant handed in (clock 31 days behind): ${word(offered)}; delete-memory while it waits: ${deleted}; clock right; an hour played; the same part again: ${word(again)}; work: ${next.work ? `work, holds the deleted words: ${holds(next.work, marker)}` : "idle"}; result: ${word(taken)}; records: ${held}`;
}};
cases["vd7-deleted-at-result-31d-behind"] = { build: "shim", before: behind(31), run: async (at) => {
    const marker = "vd7gonewort";
    const host = await evening(at);
    let offered = null;
    for (let tries = 0; tries < 30; tries += 1) { offered = await host.offer([part(marker)]); if (offered?.outcome === "accepted") break; await sleep(1_000); }
    const lease = await host.work();
    const deleted = delete_memory(at);
    const late = lease?.outcome === "work" ? await host.result(lease.work_id, scripted(lease)) : null;
    const then = await morning(at, marker, "morning-behind-the-late-result");
    at.setClock(0);
    await host.offer([{ id: "m-2", by: "user", text: "Use four spaces in this project, first reminder." }]);
    const w1 = await host.work();
    if (w1?.outcome === "work") await host.result(w1.work_id, scripted(w1));
    for (const step of [1_200, 1_200, 1_205]) at.setClock(at.offset + step);
    await host.offer([{ id: "m-3", by: "user", text: "Use four spaces in this project, second reminder." }]);
    const w2 = await host.work();
    if (w2?.outcome === "work") await host.result(w2.work_id, scripted(w2));
    const again = await host.offer([part(marker)]);
    const next = await until_work(at, host, 12_000, 3_000);
    const taken = next.work ? await next.gateway.result(next.work.work_id, scripted(next.work)) : null;
    await next.gateway.close();
    const held = await morning(at, marker);
    return `a rule handed in and leased (clock 31 days behind): ${word(offered)}, ${word(lease)}; delete-memory: ${deleted}; the late result: ${word(late)}; records then: ${then}; clock right; an hour played; the same part again: ${word(again)}; work: ${next.work ? `work, holds the deleted words: ${holds(next.work, marker)}` : "idle"}; result: ${word(taken)}; records: ${held}`;
}};

// ---- the failing disk (build `fault`): a write that fails with ENOSPC or EIO, a sync that fails with EIO ----
const FAULT_WORD = ["none", "writes fail with ENOSPC", "writes fail with EIO", "syncs fail with EIO"] as const;
async function ready(host: Gateway, one: { id: string; by: string; text: string }) {
    let offered = null;
    for (let tries = 0; tries < 30; tries += 1) {
        offered = await host.offer([one]);
        if (offered?.outcome === "accepted") break;
        await sleep(1_000);
    }
    return offered;
}
function status_of(at: Case) {
    const ran = at.host(["status"], 30_000);
    let told = ran.out.slice(0, 120);
    try {
        const answer = JSON.parse(ran.out);
        const warned = (answer.checks ?? []).filter((check: any) => check.status !== "pass").map((check: any) => `${check.id}:${check.reason}`);
        told = `${answer.state}/${answer.reason}${warned.length ? ` [${warned.join(", ")}]` : ""}`;
    } catch {}
    at.note(`host status: exit ${ran.status}; ${told}${ran.err ? `; stderr: ${ran.err.slice(0, 200)}` : ""}`);
    return told;
}
/** One turn with the disk failing at one step; then the disk heals and the host goes on by the contract's table. */
function failing_disk(marker: string, mode: 1 | 2 | 3, step: "offer" | "work" | "result"): Run {
    return async (at) => {
        const said: string[] = [];
        let host = await evening(at);
        await ready(host, { id: "m-0", by: "user", text: "Use four spaces in this project, first reminder." });
        const w0 = await host.work();
        if (w0?.outcome === "work") await host.result(w0.work_id, scripted(w0));
        if (step === "offer") at.setFault(mode);
        let offered = await host.offer([part(marker)]);
        said.push(`offer ${word(offered)}`);
        if (step === "offer") {
            said.push(`status ${status_of(at)}`);
            at.setFault(0);
            host = await alive(at, host, "host2");
            at.queue("queue once the disk has healed");
            offered = await host.offer([part(marker)]);
            said.push(`healed; offer again ${word(offered)}`);
        }
        if (step === "work") at.setFault(mode);
        let work = await host.work();
        said.push(`work ${word(work)}`);
        if (step === "work") {
            if (work?.outcome === "work") {
                const under = await host.result(work.work_id, scripted(work));
                said.push(`result under the fault ${word(under)}`);
            }
            said.push(`status ${status_of(at)}`);
            at.setFault(0);
            host = await alive(at, host, "host2");
            at.queue("queue once the disk has healed");
            const next = await until_work(at, host, 200_000, 5_000);
            host = next.gateway;
            work = next.work;
            said.push(`healed; work ${word(work)} after ${next.seconds.toFixed(0)} s`);
        }
        if (step === "result") at.setFault(mode);
        let back = work?.outcome === "work" ? await host.result(work.work_id, scripted(work)) : null;
        said.push(`result ${word(back)}`);
        if (step === "result") {
            const under = await morning(at, marker, "morning-under-the-fault");
            said.push(`Find under the fault: ${under} record(s)`);
            said.push(`status ${status_of(at)}`);
            at.setFault(0);
            host = await alive(at, host, "host2");
            at.queue("queue once the disk has healed");
            if (back?.outcome !== "taken" && work) {
                back = await host.result(work.work_id, scripted(work));
                said.push(`healed; the same result again ${word(back)}`);
            }
            const next = await until_work(at, host, 200_000, 5_000);
            host = next.gateway;
            if (next.work) said.push(`the piece again after ${next.seconds.toFixed(0)} s; its result ${word(await host.result(next.work.work_id, scripted(next.work)))}`);
            else said.push("work idle");
        }
        at.queue("queue at the end");
        await host.close();
        const held = await morning(at, marker);
        for (const pid of at.daemonPids()) process.kill(pid, "SIGKILL");
        at.note("SIGKILL to the daemon, and a new start");
        await sleep(500);
        at.start();
        const after = await morning(at, marker, "morning-behind-a-kill");
        return `${FAULT_WORD[mode]} at the ${step}: ${said.join("; ")}; records of the rule: ${held}; behind a kill of the daemon and a new start: ${after}`;
    };
}
for (const [mode, name] of [[1, "enospc"], [2, "eio"], [3, "sync-eio"]] as const) {
    for (const step of ["offer", "work", "result"] as const) {
        cases[`q${mode}-${name}-at-${step}`] = { build: "fault", run: failing_disk(`q${mode}${step}wort`, mode, step) };
    }
}
cases["q0-no-fault"] = { build: "fault", run: async (at) => {
    const host = await evening(at);
    await ready(host, part("q0wort"));
    const work = await host.work();
    const taken = work?.outcome === "work" ? await host.result(work.work_id, scripted(work)) : null;
    await host.close();
    return `no fault on the build with the fault library: work ${word(work)}, result ${word(taken)}; records: ${await morning(at, "q0wort")}`;
}};

/** A stored rule and a waiting one; the disk fails; the operator deletes the workspace's memory (`act` delete) or erases
 *  the stored record (`act` erase); the disk heals; what stands, and the operator's command once more. */
function failing_delete(marker: string, mode: 1 | 2 | 3, act: "delete" | "erase"): Run {
    return async (at) => {
        const said: string[] = [];
        const waiting = `${marker}wait`;
        let host = await evening(at);
        await ready(host, part(marker, "m-1"));
        const work = await host.work();
        if (work?.outcome === "work") await host.result(work.work_id, scripted(work));
        const found = await host.find(marker);
        const key = found?.results?.[0]?.key ?? "";
        await host.offer([{ id: "m-2", by: "user", text: `Keep the ${waiting} in the shed.` }]);
        const run = (label: string) => {
            const args = act === "delete"
                ? ["workspace", "delete-memory", "--workspace", "ws-h696", "--operator", "h696"]
                : ["workspace", "erase-record", "--workspace", "ws-h696", "--key", key, "--operator", "h696", "--principal", "ada"];
            const ran = at.host(args, 60_000);
            at.note(`operator (${label}): workspace ${args[1]}: exit ${ran.status}; stdout: ${ran.out.slice(0, 300)}; stderr: ${ran.err.slice(0, 400)}`);
            return `exit ${ran.status}${ran.out ? ` ${ran.out.slice(0, 90)}` : ""}${ran.out ? "" : ` (stderr: ${ran.err.slice(0, 160)})`}`;
        };
        at.setFault(mode);
        said.push(`under the fault: ${run("under the fault")}`);
        const under = await host.find(marker);
        said.push(`Find of the stored rule under the fault: ${under?.results?.length ?? word(under)} result(s)`);
        said.push(`status ${status_of(at)}`);
        at.setFault(0);
        host = await alive(at, host, "host2");
        const healed = await host.find(marker);
        said.push(`healed; Find: ${healed?.results?.length ?? word(healed)} result(s)`);
        at.queue("queue once the disk has healed");
        said.push(`the same command again: ${run("healed")}`);
        const after = await host.find(marker);
        said.push(`Find: ${after?.results?.length ?? word(after)} result(s)`);
        const next = await until_work(at, host, 10_000, 3_000);
        said.push(`work: ${next.work ? `work (holds the waiting rule: ${holds(next.work, waiting)})` : "idle"}`);
        if (next.work) await next.gateway.result(next.work.work_id, scripted(next.work));
        at.queue("queue at the end");
        await next.gateway.close();
        const held = await morning(at, marker);
        const held_waiting = await morning(at, waiting, "morning-waiting");
        for (const pid of at.daemonPids()) process.kill(pid, "SIGKILL");
        await sleep(500);
        at.start();
        const killed = await morning(at, marker, "morning-behind-a-kill");
        return `${FAULT_WORD[mode]} while the operator runs ${act === "delete" ? "delete-memory" : "erase-record"}: ${said.join("; ")}; records of the stored rule: ${held}; of the rule that waited: ${held_waiting}; behind a kill and a new start, of the stored rule: ${killed}`;
    };
}
for (const [mode, name] of [[1, "enospc"], [2, "eio"], [3, "sync-eio"]] as const) {
    cases[`qd${mode}-${name}-at-delete`] = { build: "fault", run: failing_delete(`qd${mode}wort`, mode, "delete") };
    cases[`qe${mode}-${name}-at-erase`] = { build: "fault", run: failing_delete(`qe${mode}wort`, mode, "erase") };
}

// QR: the store cannot be read (each read of a regular file fails with EIO) while a bound gateway asks.
cases["qr-reads-fail-at-find-and-turn"] = { build: "fault", run: async (at) => {
    const marker = "qrwort";
    const said: string[] = [];
    let host = await evening(at);
    await ready(host, part(marker, "m-1"));
    const w0 = await host.work();
    if (w0?.outcome === "work") await host.result(w0.work_id, scripted(w0));
    const before = await host.find(marker);
    const key = before?.results?.[0]?.key ?? "";
    said.push(`Find ahead of the fault: ${before?.results?.length} result(s)`);
    at.setFault(4);
    const under = await host.find(marker);
    said.push(`Find under the fault: ${under?.results ? `${under.results.length} result(s), source report ${JSON.stringify(under.sources)}` : word(under)}`);
    const other = await host.find("shed");
    said.push(`Find of another word under the fault: ${other?.results ? `${other.results.length} result(s), ${JSON.stringify(other.sources)}` : word(other)}`);
    const read = key ? await host.read(key, 1) : null;
    said.push(`Read under the fault: ${word(read)}`);
    const offered = await host.offer([{ id: "m-2", by: "user", text: "Keep the qrsecond in the shed." }]);
    said.push(`offer under the fault: ${word(offered)}`);
    const work = await host.work();
    said.push(`work under the fault: ${word(work)}`);
    if (work?.outcome === "work") said.push(`result under the fault: ${word(await host.result(work.work_id, scripted(work)))}`);
    const fresh = new Gateway(at, "bind-under-the-fault");
    const bound = await fresh.bind("session-fresh");
    said.push(`a new gateway's Bind under the fault: ${bound?.refusal ?? (bound?.handle ? "bound" : "no answer")}`);
    await fresh.close();
    said.push(`status ${status_of(at)}`);
    at.setFault(0);
    host = await alive(at, host, "host2");
    const healed = await host.find(marker);
    said.push(`healed; Find: ${healed?.results?.length ?? word(healed)} result(s)`);
    const again = await host.offer([{ id: "m-2", by: "user", text: "Keep the qrsecond in the shed." }]);
    const next = await until_work(at, host, 30_000, 3_000);
    if (next.work) await next.gateway.result(next.work.work_id, scripted(next.work));
    await next.gateway.close();
    said.push(`the second rule again: ${word(again)}, work ${word(next.work)}`);
    return `each read of a regular file fails with EIO: ${said.join("; ")}; records of the first rule: ${await morning(at, marker)}; of the second: ${await morning(at, "qrsecond", "morning-second")}`;
}};
// QS: the daemon is started while the disk fails.
function start_under(mode: 1 | 2 | 3 | 4): Run {
    return async (at) => {
        const marker = `qs${mode}wort`;
        const host = await evening(at);
        await ready(host, part(marker));
        const w0 = await host.work();
        if (w0?.outcome === "work") await host.result(w0.work_id, scripted(w0));
        await host.close();
        at.stop();
        at.setFault(mode);
        const began = Date.now();
        const ran = at.host(["start"], 180_000);
        at.state(`start under the fault (took ${((Date.now() - began) / 1000).toFixed(1)} s)`, ran);
        let told = "?";
        try { const answer = JSON.parse(ran.out); told = `${answer.state}/${answer.reason}${answer.remediation ? `/${answer.remediation}` : ""}`; } catch { told = ran.out.slice(0, 100); }
        const status = status_of(at);
        const under = await morning(at, marker, "morning-under-the-fault");
        at.setFault(0);
        const status2 = status_of(at);
        const healed = await morning(at, marker, "morning-healed");
        at.state("start once more", at.host(["start"], 180_000));
        const held = await morning(at, marker);
        return `the daemon started while the ${["", "writes fail with ENOSPC", "writes fail with EIO", "syncs fail with EIO", "reads fail with EIO"][mode]}: start: exit ${ran.status} ${told} in ${((Date.now() - began) / 1000).toFixed(0)} s${ran.err ? ` (stderr: ${ran.err.slice(0, 200)})` : ""}; status: ${status}; the morning's Find under the fault: ${under} record(s); healed: status ${status2}, Find ${healed}; behind one more start: ${held}`;
    };
}
for (const mode of [1, 2, 3, 4] as const) cases[`qs${mode}-start-under-fault`] = { build: "fault", run: start_under(mode) };

// ---- the gateway (the host's own side) is killed inside a step, many times; the daemon runs on ----
function gateway_killed(prefix: string, rounds: number, where: "offer" | "result", most_ms: number): Run {
    return async (at) => {
        const counts: number[] = [];
        const seen: Record<string, number> = {};
        const bump = (kind: string) => { seen[kind] = (seen[kind] ?? 0) + 1; };
        for (let round = 0; round < rounds; round += 1) {
            const marker = `${prefix}${round}wort`;
            let host = await evening(at, `host${round}a`);
            const delay = (round / rounds) * most_ms;
            if (where === "offer") {
                host.send({ capture: { request_id: host.id(), handle: host.handle, deadline_ms: 5_000, offer: { parts: [part(marker)] } } });
                if (delay >= 1) await sleep(delay);
                host.child.kill("SIGKILL");
                const first = await host.answer(500);
                host = await evening(at, `host${round}b`);
                const again = await host.offer([part(marker)]);
                bump(`offer ${first ? word(first) : "no answer"}, again ${word(again)}`);
                const next = await until_work(at, host, 10_000, 500);
                host = next.gateway;
                if (next.work) await host.result(next.work.work_id, scripted(next.work));
            } else {
                await host.offer([part(marker)]);
                const piece = await host.work();
                host.send({ capture: { request_id: host.id(), handle: host.handle, deadline_ms: 5_000, result: { work_id: piece.work_id, output: scripted(piece) } } });
                if (delay >= 1) await sleep(delay);
                host.child.kill("SIGKILL");
                const first = await host.answer(500);
                host = await evening(at, `host${round}b`);
                const old = await host.result(piece.work_id, scripted(piece));
                const more = await until_work(at, host, 4_000, 500);
                host = more.gateway;
                const second = more.work ? await host.result(more.work.work_id, scripted(more.work)) : null;
                bump(`result ${first ? word(first) : "no answer"}; old result again ${word(old)}; then ${more.work ? `the piece again, ${word(second)}` : "idle"}`);
            }
            await host.close();
            counts.push(await morning(at, marker, `morning${round}`));
        }
        at.lines = at.lines.filter((line) => line.includes("ROUND") || line.includes("case ") || line.includes("host start") || line.includes("SIGKILL")).slice(0, 50);
        const tally = [0, 1, 2].map((n) => `${counts.filter((count) => count === n).length} with ${n}`).join(", ");
        return `${rounds} rounds, the gateway killed 0 to ${most_ms} ms behind the ${where}'s send: ${JSON.stringify(seen)}; records of each round's rule: ${tally}`;
    };
}
cases["xg1-gateway-killed-inside-result"] = { build: "plain", run: gateway_killed("xg", 100, "result", 20) };
cases["xg2-gateway-killed-inside-offer"] = { build: "plain", run: gateway_killed("xh", 100, "offer", 6) };

// ---- the daemon runs out of file descriptors (its own soft limit lowered to what it holds), then gets them back ----
import { spawnSync as run_sync } from "node:child_process";
cases["qf-daemon-out-of-descriptors"] = { build: "plain", run: async (at) => {
    const marker = "qfwort";
    const said: string[] = [];
    let host = await evening(at);
    await ready(host, part(marker, "m-1"));
    const w0 = await host.work();
    if (w0?.outcome === "work") await host.result(w0.work_id, scripted(w0));
    const pid = at.daemonPids()[0];
    const held = fs.readdirSync(`/proc/${pid}/fd`).length;
    const before = run_sync("prlimit", ["--pid", String(pid), "--nofile", "--noheadings", "--output", "SOFT,HARD"], { encoding: "utf8" }).stdout.trim().split(/\s+/);
    const lower = run_sync("prlimit", ["--pid", String(pid), `--nofile=${held}:${before[1]}`], { encoding: "utf8" });
    at.note(`the daemon (pid ${pid}) holds ${held} descriptors; its limit was ${before.join(" soft, ")} hard; the soft limit is now ${held} (prlimit exit ${lower.status} ${lower.stderr.trim()})`);
    const found = await host.find(marker);
    said.push(`Find on the bound gateway: ${found?.results ? `${found.results.length} result(s), ${found.sources?.[0]?.outcome}` : word(found)}`);
    const offered = await host.offer([{ id: "m-2", by: "user", text: "Keep the qfsecond in the shed." }]);
    said.push(`offer: ${word(offered)}`);
    const work = await host.work();
    said.push(`work: ${word(work)}`);
    if (work?.outcome === "work") said.push(`result: ${word(await host.result(work.work_id, scripted(work)))}`);
    const fresh = new Gateway(at, "bind-without-descriptors");
    const bound = await fresh.bind("session-fresh");
    said.push(`a new gateway's Bind: ${bound?.refusal ?? (bound?.handle ? "bound" : "no answer")}`);
    if (bound?.handle) { const f = await fresh.find(marker); said.push(`its Find: ${f?.results ? `${f.results.length} result(s), ${f.sources?.[0]?.outcome}` : word(f)}`); }
    await fresh.close();
    said.push(`status ${status_of(at)}`);
    const raise = run_sync("prlimit", ["--pid", String(pid), `--nofile=${before[0]}:${before[1]}`], { encoding: "utf8" });
    at.note(`the soft limit is ${before[0]} again (prlimit exit ${raise.status})`);
    host = await alive(at, host, "host2");
    const again = await host.offer([{ id: "m-2", by: "user", text: "Keep the qfsecond in the shed." }]);
    const next = await until_work(at, host, 30_000, 3_000);
    if (next.work) await next.gateway.result(next.work.work_id, scripted(next.work));
    await next.gateway.close();
    said.push(`limit restored; the second rule again: ${word(again)}, work ${word(next.work)}`);
    return `the daemon's soft limit on open files lowered to the ${held} it holds: ${said.join("; ")}; records of the first rule: ${await morning(at, marker)}; of the second: ${await morning(at, "qfsecond", "morning-second")}`;
}};

// V4: the daemon is stopped (SIGSTOP) while the operator deletes the workspace's memory; it goes on behind the command's end.
cases["v4-daemon-stopped-at-delete"] = { build: "plain", run: async (at) => {
    const marker = "v4wort";
    const host = await evening(at);
    await ready(host, part(marker, "m-1"));
    const w0 = await host.work();
    if (w0?.outcome === "work") await host.result(w0.work_id, scripted(w0));
    at.signalDaemon("SIGSTOP");
    const began = Date.now();
    const ran = at.host(["workspace", "delete-memory", "--workspace", "ws-h696", "--operator", "h696"], 120_000);
    const took = ((Date.now() - began) / 1000).toFixed(0);
    at.note(`operator: workspace delete-memory under the stopped daemon (${took} s): exit ${ran.status}; stdout: ${ran.out.slice(0, 200)}; stderr: ${ran.err.slice(0, 400)}`);
    at.signalDaemon("SIGCONT");
    await sleep(2_000);
    const late = await host.find(marker);
    const again = at.host(["workspace", "delete-memory", "--workspace", "ws-h696", "--operator", "h696"], 120_000);
    at.note(`operator: the same command again: exit ${again.status}; stdout: ${again.out.slice(0, 200)}`);
    const after = await host.find(marker);
    await host.close();
    return `delete-memory under a stopped daemon: exit ${ran.status} in ${took} s${ran.out ? ` ${ran.out.slice(0, 80)}` : ` (stderr: ${ran.err.slice(0, 200)})`}; 2 s behind SIGCONT a Find holds ${late?.results?.length ?? word(late)} result(s); the same command again: exit ${again.status} ${again.out.slice(0, 60)}; Find: ${after?.results?.length ?? word(after)} result(s); records: ${await morning(at, marker)}`;
}};

// ---- the daemon is killed while the operator's delete runs, many times: a `done` has to outlast the kill ----
import { spawn as spawn_async } from "node:child_process";
function operator_async(at: Case, args: string[]): Promise<{ status: number | null; out: string; err: string }> {
    return new Promise((done) => {
        const child = spawn_async(at.bin, args, { env: at.env, stdio: ["ignore", "pipe", "pipe"] });
        let out = "", err = "";
        child.stdout!.on("data", (chunk: Buffer) => { out += chunk.toString("utf8"); });
        child.stderr!.on("data", (chunk: Buffer) => { err += chunk.toString("utf8"); });
        child.on("exit", (status) => done({ status, out: out.trim(), err: err.trim() }));
    });
}
cases["xk-daemon-killed-inside-delete"] = { build: "plain", run: async (at) => {
    const rounds = 30;
    const seen: Record<string, number> = {};
    let broken = 0;
    for (let round = 0; round < rounds; round += 1) {
        const marker = `xk${round}wort`;
        let host = await evening(at, `host${round}a`);
        await ready(host, part(marker, `m-${round}`));
        const work = await host.work();
        if (work?.outcome === "work") await host.result(work.work_id, scripted(work));
        await host.offer([{ id: `w-${round}`, by: "user", text: `Keep the ${marker}wait in the shed.` }]);
        const before = (await host.find(marker))?.results?.length ?? -1;
        const pids = at.daemonPids();
        const delay = (round / rounds) * 60;
        const running = operator_async(at, ["workspace", "delete-memory", "--workspace", "ws-h696", "--operator", "h696"]);
        await sleep(delay);
        for (const pid of pids) process.kill(pid, "SIGKILL");
        const ran = await running;
        let state = "no line";
        try { state = JSON.parse(ran.out).state; } catch {}
        const told = state === "no line" ? (ran.err.match(/delete [a-z ]+(unknown|refused)[^;]*/)?.[0] ?? ran.err.slice(0, 60)) : `state ${state}`;
        try { host.child.kill("SIGKILL"); } catch {}
        await sleep(300);
        at.start();
        host = await evening(at, `host${round}b`);
        let after = -1;
        for (let tries = 0; tries < 20 && after < 0; tries += 1) {
            const found = await host.find(marker);
            if (found?.results) after = found.results.length; else await sleep(500);
        }
        const waits = await host.work();
        const waiting_back = waits?.outcome === "work" && holds(waits, `${marker}wait`) === "yes";
        if (waits?.outcome === "work") await host.outcome(waits.work_id, "cancelled");
        const kind = `${told}; behind the new start Find holds ${after} (ahead of the delete ${before}); the waiting rule is ${waiting_back ? "handed out" : "not handed out"}`;
        seen[kind] = (seen[kind] ?? 0) + 1;
        if (state === "done" && (after !== 0 || waiting_back)) broken += 1;
        at.note(`ROUND ${round}: kill ${delay.toFixed(0)} ms into the delete: exit ${ran.status}; ${kind}`);
        const again = at.host(["workspace", "delete-memory", "--workspace", "ws-h696", "--operator", "h696"], 60_000);
        let again_state = "no line";
        try { again_state = JSON.parse(again.out).state; } catch {}
        const final = (await host.find(marker))?.results?.length ?? -1;
        if (again_state !== "done" || final !== 0) { seen[`the same command again: ${again_state}, Find ${final}`] = (seen[`the same command again: ${again_state}, Find ${final}`] ?? 0) + 1; }
        await host.close();
    }
    return `${rounds} rounds, the daemon killed 0 to 60 ms into the operator's delete-memory: ${JSON.stringify(seen)}; rounds in which the command said done and the deleted rule or the waiting one was there behind the new start: ${broken}`;
}};

// EN1: the host ends its binding while it holds a lease (the integration turned off), and comes back on a new gateway.
cases["en1-binding-ended-under-a-lease"] = { build: "plain", run: async (at) => {
    const marker = "en1wort";
    let host = await evening(at);
    await ready(host, part(marker));
    const work = await host.work();
    const ended = await host.ask({ end: { request_id: host.id(), handle: host.handle } });
    const late = await host.result(work.work_id, scripted(work));
    const more = await host.work();
    await host.close();
    host = await evening(at, "host2");
    const old = await host.result(work.work_id, scripted(work));
    const next = await until_work(at, host, 200_000, 5_000);
    const taken = next.work ? await next.gateway.result(next.work.work_id, scripted(next.work)) : null;
    await next.gateway.close();
    return `end of the binding under a lease: ${word(ended)}; the result on the ended binding: ${word(late)}; a work on it: ${word(more)}; a new gateway of the session: the old lease's result ${word(old)}; then ${next.work ? `the piece again after ${next.seconds.toFixed(0)} s, result ${word(taken)}` : "idle"}; records: ${await morning(at, marker)}`;
}};
// EN2: capture turned off in the user's file while a lease is out (the integration turned off), then on again.
cases["en2-capture-off-under-a-lease"] = { build: "plain", run: async (at) => {
    const marker = "en2wort";
    const said: string[] = [];
    let host = await evening(at);
    await ready(host, part(marker));
    const work = await host.work();
    at.userFile('{ "memory": { "auto_capture": false } }\n');
    await sleep(1_500);
    const off_result = await host.result(work.work_id, scripted(work));
    said.push(`the result while capture is off: ${word(off_result)}`);
    const off_work = await host.work();
    said.push(`work: ${word(off_work)}`);
    const off_find = await morning(at, marker, "morning-while-off");
    said.push(`records while off: ${off_find}`);
    at.userFile('{ "memory": { "auto_capture": true } }\n');
    await sleep(1_500);
    await host.close();
    host = await evening(at, "host2");
    const old = await host.result(work.work_id, scripted(work));
    said.push(`on again; the old lease's result: ${word(old)}`);
    const next = await until_work(at, host, 30_000, 3_000);
    if (next.work) said.push(`work holds the rule: ${holds(next.work, marker)}; result ${word(await next.gateway.result(next.work.work_id, scripted(next.work)))}`);
    else said.push("work idle");
    const again = await next.gateway.offer([part(marker)]);
    const more = await until_work(at, next.gateway, 10_000, 3_000);
    said.push(`the same part handed in again: ${word(again)}, work ${more.work ? `work (holds the rule: ${holds(more.work, marker)})` : "idle"}`);
    if (more.work) await more.gateway.result(more.work.work_id, scripted(more.work));
    await more.gateway.close();
    return `capture turned off in the user's file under a lease, then on again: ${said.join("; ")}; records: ${await morning(at, marker)}`;
}};
