// x02-capture-off-hour: an hour and some minutes later in the same daemon's life, capture still off: two more typed
// messages of a new Pi session of the same project, then /eidnara-status.
import { captureOffPi } from "@LAB@/steps/x01-capture-off.ts";

export default async function (ctx: any) {
    return captureOffPi(ctx, ["h187capoffpi001 another note with capture off.", "h187capoffpi002 and one more with capture off."], ["/eidnara-status"]);
}
