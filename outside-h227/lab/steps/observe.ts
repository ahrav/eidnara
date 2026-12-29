// observe: ends the daemon by SIGTERM, copies the stopped data root to <S>/obs/@1@/d, starts the daemon again.
import { observe } from "/data/tsw/tmp/h227.VVhLF8/lab/lib.ts";

export default async function (ctx: any) {
    return observe(ctx, "@1@");
}
