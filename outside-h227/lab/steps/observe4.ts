// observe4: ends the daemon by SIGTERM, copies the stopped data root with its search directories to
// <S>/obs/<root>-@1@/d, starts the daemon again.
import { observe4 } from "/data/tsw/tmp/h227.VVhLF8/lab/lib4.ts";

export default async function (ctx: any) {
    return observe4(ctx, "@1@");
}
