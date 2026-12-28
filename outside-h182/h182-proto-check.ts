// Seat h182: reads the lists of a run at the final state and says, for each listed row, what the list says of
// whose it is against who stated it (a token zqaNN or zqbNN or zqshared: the person's; zqn01 or zqa12: the project's).
import { readFileSync } from "node:fs";
import { join } from "node:path";

for (const dir of process.argv.slice(2)) {
    const records = readFileSync(join(dir, "records.jsonl"), "utf8").split("\n").filter(Boolean).map((line) => JSON.parse(line) as Record<string, unknown>);
    for (const person of ["A", "B", "N"]) {
        let inside = false;
        const rows = new Map<string, { state: string; text: string }>();
        let bytes = 0;
        let header = "";
        for (const r of records) {
            if (r.person !== person) continue;
            if (r.kind === "block") inside = r.label === "final";
            if (!inside || r.kind !== "command" || r.name !== "eidnara-memory-mark" || !/^list( 2| 3| 4)?$/.test(String(r.args))) continue;
            const shown = String(r.shown);
            const at = shown.indexOf("Eidnara Memory");
            const answer = shown.slice(at, shown.indexOf("\n---\n", at) < 0 ? undefined : shown.indexOf("\n---\n", at));
            bytes += Buffer.byteLength(answer);
            header = /This session reads as[^\n]*/.exec(answer)?.[0] ?? header;
            for (const match of answer.matchAll(/^- (\S+)\n {2}([^:]*): (.*)$/gm)) rows.set(match[1] as string, { state: match[2] as string, text: match[3] as string });
        }
        let named = 0;
        let right = 0;
        for (const { state, text } of rows.values()) {
            const says = state.includes("yours") ? "yours" : state.includes("the project's") ? "project" : "nothing";
            const is = /zqn01|zqa12/.test(text) ? "project" : "yours";
            if (says !== "nothing") named += 1;
            if (says === is) right += 1;
        }
        console.log(`${dir.split("/").at(-1)} ${person}: ${rows.size} rows read off pages 1 and 2, the list names whose ${named} are, ${right} as stated; ${bytes} bytes; ${header || "no line on the name"}`);
    }
}
