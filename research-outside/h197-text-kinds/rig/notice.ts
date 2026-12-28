import { readFileSync } from "node:fs";
import { missingTurnsNotice } from "/data/tsw/tmp/h197.rGOd/src/packages/pi-plugin/src/transform/pi-transform.ts";
const kinds = JSON.parse(readFileSync("/data/tsw/tmp/h197.rGOd/kinds/kinds.json", "utf8")) as { id: string; text: string }[];
for (const k of kinds) {
    const notice = missingTurnsNotice({ prompt: k.text } as never);
    const shown = /your prompt “(.*)”\. An earlier/s.exec(notice)?.[1] ?? notice.slice(0, 120);
    console.log(`${k.id}\t${shown.length} units\t${shown}`);
}
