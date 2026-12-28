// t02-later-hour: the same person an hour and some minutes later, in the same daemon's life: two more typed messages
// of a new Pi session of the same project, and /eidnara-status. (The capture queue's prune runs inside an enqueue.)
import { laterPi } from "@LAB@/steps/t01-later.ts";

export default async function (ctx: any) {
    return laterPi(
        ctx,
        ["h187laterpi001 another note: the wexley client is fine again.", "h187laterpi002 and one more: the harlow gateway was restarted."],
        ["/eidnara-status", "/eidnara-memory-mark list"],
    );
}
