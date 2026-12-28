// t01w-wait: lets the daemon that 01-start started stand H184_WAIT_MS before the first session asks.
export default async function () {
    const ms = Number(process.env.H184_WAIT_MS ?? 20_000);
    await Bun.sleep(ms);
    return { waitedMs: ms };
}
