// Outside seat h499: for the source's statement O4.3, as a history check of a Read against a correction on two
// gateways of one daemon. A writer corrects one record again and again. One reader asks for the old pair while the
// correction is under way; a second reader asks for the old pair the moment the writer's `written` answer is read,
// and then for the pair that the answer names.
//
// The statement fails where a Read that was sent behind the `written` answer of a correction answers `content` at the
// revision that the correction replaced, or anything but `changed` with the new pair; and where the Read of the new
// pair answers anything but `content` with the corrected text.
//
// bun stale-read.ts <out.json> [races=1500] [seed=499]
import { writeFileSync } from "node:fs";
import { bound, endDaemon, quantile, seeded, spin, startedDaemon, HOST } from "./rig";

const [out, racesArg, seedArg] = process.argv.slice(2);
const races = Number(racesArg ?? 1500);
const random = seeded(Number(seedArg ?? 499));
/** Corrections of one record before the next record is taken, so no chain grows long. */
const PER_RECORD = 20;

const root = await startedDaemon(`sr-${process.pid}`);
const tally = {
    races: 0,
    behind: { changed_to_new_pair: 0, content_at_old_revision: 0, other: 0 },
    under_way: { sent_behind_the_ack: 0, content_at_old_revision: 0, changed_to_new_pair: 0, other: 0 },
    new_pair: { content_with_corrected_text: 0, other: 0 },
    monotone_breaks: 0,
};
const failures: unknown[] = [];
const writeMs: number[] = [];
const readMs: number[] = [];
try {
    const writer = await bound(root, "ws-sr", "p-1");
    const early = await bound(root, "ws-sr", "p-1");
    const late = await bound(root, "ws-sr", "p-1");
    let key = "";
    let revision = 0;
    for (let race = 0; race < races; race++) {
        if (race % PER_RECORD === 0) {
            const put = await writer.put(`record ${race / PER_RECORD} at its first text`);
            if (put.answer.outcome !== "written") throw new Error(`put: ${put.line}`);
            ({ key, revision } = put.answer);
        }
        const text = `record ${Math.floor(race / PER_RECORD)} corrected in race ${race}`;
        const old = { key, revision };
        // The early reader's Read leaves 0 to 8 ms behind the correction's line.
        const delay = random() * 8;
        const correcting = writer.correct(key, revision, text);
        const underWay = spin(delay).then(() => early.read(old.key, old.revision));
        const corrected = await correcting;
        const behind = late.read(old.key, old.revision);
        if (corrected.answer.outcome !== "written" || corrected.answer.key !== key) {
            throw new Error(`correct: ${corrected.line}`);
        }
        const next = corrected.answer.revision as number;
        const [first, second] = await Promise.all([underWay, behind]);
        const fresh = await late.read(key, next);
        tally.races++;
        writeMs.push(corrected.ms);
        readMs.push(second.ms);
        const isNew = (answer: any) => answer.outcome === "changed" && answer.key === key && answer.revision === next;
        const isOld = (answer: any) => answer.outcome === "content" && answer.revision === old.revision;
        // The Read sent behind the ack.
        if (isNew(second.answer)) tally.behind.changed_to_new_pair++;
        else {
            if (isOld(second.answer)) tally.behind.content_at_old_revision++;
            else tally.behind.other++;
            failures.push({ race, what: "behind the ack", corrected: corrected.line, read: second.line });
        }
        // The Read sent while the correction was under way: either answer is of one state.
        const sentBehind = first.sentAt > corrected.answeredAt;
        if (sentBehind) tally.under_way.sent_behind_the_ack++;
        if (isOld(first.answer)) {
            tally.under_way.content_at_old_revision++;
            if (sentBehind) failures.push({ race, what: "early reader behind the ack", read: first.line });
            // A Read that began behind the answer of one that saw the new pair may not see the old one.
            if (first.sentAt > second.answeredAt && isNew(second.answer)) {
                tally.monotone_breaks++;
                failures.push({ race, what: "old pair behind a Read that saw the new one", read: first.line });
            }
        } else if (isNew(first.answer)) tally.under_way.changed_to_new_pair++;
        else {
            tally.under_way.other++;
            failures.push({ race, what: "under way", read: first.line });
        }
        if (fresh.answer.outcome === "content" && fresh.answer.content.summary === text) {
            tally.new_pair.content_with_corrected_text++;
        } else {
            tally.new_pair.other++;
            failures.push({ race, what: "new pair", read: fresh.line });
        }
        revision = next;
    }
    await Promise.all([writer.close(), early.close(), late.close()]);
} finally {
    endDaemon(root);
}
const result = {
    host: HOST,
    ...tally,
    correct_ms: { p50: quantile(writeMs, 0.5), p95: quantile(writeMs, 0.95), max: Math.max(...writeMs) },
    read_behind_ms: { p50: quantile(readMs, 0.5), p95: quantile(readMs, 0.95), max: Math.max(...readMs) },
    // The median of the correction's milliseconds over each 250 races, in the run's order.
    correct_p50_by_250_races: Array.from({ length: Math.ceil(writeMs.length / 250) }, (_, at) =>
        quantile(writeMs.slice(at * 250, at * 250 + 250), 0.5),
    ),
    failures: failures.slice(0, 50),
};
writeFileSync(out, JSON.stringify(result, null, 1) + "\n");
console.log(JSON.stringify({ ...result, failures: failures.length }));
