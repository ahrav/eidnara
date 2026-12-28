// e02a-ids: names the OpenCode sessions of the fill that e02 deletes (the fold session, the typed-rules session, the waiting session).
export default async function (ctx: any) {
    ctx.deleteIds = ["ses_d43f68e7bffeTHd0xtFa4GHWs7", "ses_d43f6f566ffetHxOw2mRxxOQ70", "ses_d43f64273ffe7GnbKrpWaQTkzS"];
    return ctx.deleteIds;
}
