// Seat h696: the cases of the bet. Usage: bun cases.ts <case name>
import { Case, Gateway, morning, scripted, sleep } from "./host.ts";

const rule = (marker: string) => `Always call the paper kite a ${marker} in this project.`;
const part = (marker: string, id = "m-1") => ({ id, by: "user", text: rule(marker) });
const word = (answer: any) => (answer === null ? "(no answer)" : (answer.outcome ?? answer.refusal ?? JSON.stringify(answer).slice(0, 80)));
const SESSION = "session-evening";

/** A gateway of the evening's host session, bound. */
async function evening(at: Case, label = "host") {
    const gateway = new Gateway(at, label);
    await gateway.bind(SESSION);
    return gateway;
}
/** The gateway to go on with: `gateway` where it still runs, else a new one of the same host session. */
async function alive(at: Case, gateway: Gateway, label: string) {
    await sleep(300);
    if (gateway.exit === null && !gateway.ended) return gateway;
    at.note(`the gateway ${gateway.label} has ended (status ${gateway.exit}); the host starts ${label} and binds the same host session`);
    return evening(at, label);
}
/** Asks for work every `every` ms until a piece comes or `most` ms have passed; answers the piece and the seconds. */
async function until_work(at: Case, gateway: Gateway, most: number, every = 10_000) {
    const began = Date.now();
    for (;;) {
        const answer = await gateway.work();
        if (answer?.outcome === "work") return { work: answer, seconds: (Date.now() - began) / 1000, gateway };
        if (Date.now() - began >= most) return { work: null, seconds: (Date.now() - began) / 1000, gateway };
        gateway = await alive(at, gateway, `${gateway.label}+`);
        await sleep(every);
    }
}
type Run = (at: Case) => Promise<string>;
const cases: Record<string, { build: "plain" | "shim" | "slow" | "fault"; run: Run; before?: (at: Case) => void }> = {};

// S1: the daemon is stopped while the host hands the rule in.
cases["s1-daemon-stopped-at-offer"] = { build: "plain", run: async (at) => {
    const marker = "vorpalkite";
    let host = await evening(at);
    at.signalDaemon("SIGSTOP");
    const first = await host.offer([part(marker)]);
    at.signalDaemon("SIGCONT");
    await sleep(1_000);
    at.queue("queue behind SIGCONT");
    host = await alive(at, host, "host2");
    const again = await host.offer([part(marker)]);
    at.queue("queue behind the same offer again");
    const work = await host.work();
    const taken = work?.outcome === "work" ? await host.result(work.work_id, scripted(work)) : null;
    const after = await host.work();
    await host.close();
    const held = await morning(at, marker);
    return `offer under the stopped daemon: ${word(first)}; the same offer again: ${word(again)}; work: ${word(work)}; result: ${word(taken)}; work again: ${word(after)}; records of the rule: ${held}`;
}};

// S2: the daemon is stopped while the host asks for work, and goes on after the host's wait has ended.
cases["s2-daemon-stopped-at-work"] = { build: "plain", run: async (at) => {
    const marker = "vorpalwork";
    let host = await evening(at);
    const offered = await host.offer([part(marker)]);
    at.signalDaemon("SIGSTOP");
    const first = await host.work();
    at.signalDaemon("SIGCONT");
    const went_on = Date.now();
    host = await alive(at, host, "host2");
    const next = await until_work(at, host, 400_000, 10_000);
    host = next.gateway;
    const gap = (Date.now() - went_on) / 1000;
    const taken = next.work ? await host.result(next.work.work_id, scripted(next.work)) : null;
    at.queue();
    await host.close();
    const held = await morning(at, marker);
    return `offer: ${word(offered)}; work under the stopped daemon: ${word(first)}; from SIGCONT to the first work that hands the piece out: ${gap.toFixed(0)} s (answers meanwhile: idle); result: ${word(taken)}; records of the rule: ${held}`;
}};

// S3: the daemon is stopped while the host hands the result back, and goes on after the host's wait has ended.
cases["s3-daemon-stopped-at-result"] = { build: "plain", run: async (at) => {
    const marker = "vorpalresult";
    let host = await evening(at);
    await host.offer([part(marker)]);
    const work = await host.work();
    at.signalDaemon("SIGSTOP");
    const first = await host.result(work.work_id, scripted(work));
    at.signalDaemon("SIGCONT");
    await sleep(1_000);
    at.queue("queue behind SIGCONT");
    host = await alive(at, host, "host2");
    const again = await host.result(work.work_id, scripted(work));
    const after = await host.work();
    let second = null;
    if (after?.outcome === "work") second = await host.result(after.work_id, scripted(after));
    at.queue();
    await host.close();
    const held = await morning(at, marker);
    return `result under the stopped daemon: ${word(first)}; the same result again: ${word(again)}; work after it: ${word(after)}${second ? `, its result: ${word(second)}` : ""}; records of the rule: ${held}`;
}};

// S4: the gateway (the host's side) is stopped past the lease between `work` and `result`.
cases["s4-gateway-stopped-past-the-lease"] = { build: "plain", run: async (at) => {
    const marker = "vorpalpause";
    let host = await evening(at);
    await host.offer([part(marker)]);
    const work = await host.work();
    host.signal("SIGSTOP");
    at.note("the gateway stays stopped for 185 s, past the 180 s of the lease");
    await sleep(185_000);
    host.signal("SIGCONT");
    const late = await host.result(work.work_id, scripted(work));
    const next = await until_work(at, host, 300_000, 5_000);
    host = next.gateway;
    const taken = next.work ? await host.result(next.work.work_id, scripted(next.work)) : null;
    const old = await host.result(work.work_id, scripted(work));
    at.queue();
    await host.close();
    const held = await morning(at, marker);
    return `result 185 s behind its work: ${word(late)}; the piece again after ${next.seconds.toFixed(0)} s: ${word(next.work)}; its result: ${word(taken)}; the first lease's result once more: ${word(old)}; records of the rule: ${held}`;
}};

// S5: the daemon is stopped past the lease between `work` and `result`; the result is sent once it goes on.
cases["s5-daemon-stopped-past-the-lease"] = { build: "plain", run: async (at) => {
    const marker = "vorpalfreeze";
    let host = await evening(at);
    await host.offer([part(marker)]);
    const work = await host.work();
    at.signalDaemon("SIGSTOP");
    at.note("the daemon stays stopped for 185 s, past the 180 s of the lease");
    await sleep(185_000);
    at.signalDaemon("SIGCONT");
    const late = await host.result(work.work_id, scripted(work));
    host = await alive(at, host, "host2");
    const next = await until_work(at, host, 300_000, 5_000);
    host = next.gateway;
    const taken = next.work ? await host.result(next.work.work_id, scripted(next.work)) : null;
    at.queue();
    await host.close();
    const held = await morning(at, marker);
    return `result behind a daemon stopped 185 s: ${word(late)}; the piece again after ${next.seconds.toFixed(0)} s: ${word(next.work)}; its result: ${word(taken)}; records of the rule: ${held}`;
}};

// S6: daemon and gateway stopped together past the lease (a paused virtual machine whose clocks ran on).
cases["s6-all-stopped-past-the-lease"] = { build: "plain", run: async (at) => {
    const marker = "vorpalvm";
    let host = await evening(at);
    await host.offer([part(marker)]);
    const work = await host.work();
    at.signalDaemon("SIGSTOP");
    host.signal("SIGSTOP");
    at.note("daemon and gateway stay stopped for 185 s");
    await sleep(185_000);
    host.signal("SIGCONT");
    at.signalDaemon("SIGCONT");
    const late = await host.result(work.work_id, scripted(work));
    host = await alive(at, host, "host2");
    const next = await until_work(at, host, 300_000, 5_000);
    host = next.gateway;
    const taken = next.work ? await host.result(next.work.work_id, scripted(next.work)) : null;
    await host.close();
    const held = await morning(at, marker);
    return `result behind 185 s of everything stopped: ${word(late)}; the piece again after ${next.seconds.toFixed(0)} s: ${word(next.work)}; its result: ${word(taken)}; records of the rule: ${held}`;
}};

// R1: the daemon is restarted between `work` and `result`.
cases["r1-daemon-restarted-between-work-and-result"] = { build: "plain", run: async (at) => {
    const marker = "vorpalrestart";
    let host = await evening(at);
    await host.offer([part(marker)]);
    const work = await host.work();
    at.restart();
    const first = await host.result(work.work_id, scripted(work));
    host = await alive(at, host, "host2");
    const old = await host.result(work.work_id, scripted(work));
    const next = await until_work(at, host, 300_000, 5_000);
    host = next.gateway;
    const taken = next.work ? await host.result(next.work.work_id, scripted(next.work)) : null;
    at.queue();
    await host.close();
    const held = await morning(at, marker);
    return `result on the old gateway behind the restart: ${word(first)}; the old lease's result on a new gateway: ${word(old)}; the piece again after ${next.seconds.toFixed(0)} s: ${word(next.work)}; its result: ${word(taken)}; records of the rule: ${held}`;
}};

// R2: the daemon is stopped at the result and killed before it reads it; a new daemon starts.
cases["r2-daemon-killed-with-the-result-unread"] = { build: "plain", run: async (at) => {
    const marker = "vorpalkill";
    let host = await evening(at);
    await host.offer([part(marker)]);
    const work = await host.work();
    at.signalDaemon("SIGSTOP");
    const first = await host.result(work.work_id, scripted(work));
    for (const pid of at.daemonPids()) process.kill(pid, "SIGKILL");
    at.note("SIGKILL to the stopped daemon");
    await sleep(1_000);
    at.start();
    host = await alive(at, host, "host2");
    const old = await host.result(work.work_id, scripted(work));
    const next = await until_work(at, host, 300_000, 5_000);
    host = next.gateway;
    const taken = next.work ? await host.result(next.work.work_id, scripted(next.work)) : null;
    at.queue();
    await host.close();
    const held = await morning(at, marker);
    return `result under the stopped daemon: ${word(first)}; the old lease's result behind the new start: ${word(old)}; the piece again after ${next.seconds.toFixed(0)} s: ${word(next.work)}; its result: ${word(taken)}; records of the rule: ${held}`;
}};
