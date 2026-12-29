// plant: the victim session of the state @1@ with its keepers (argument 2 "light" plants the rule and the plain message alone).
import { plant } from "/data/tsw/tmp/h227.VVhLF8/lab/lib2.ts";

export default async function (ctx: any) {
    return plant(ctx, "@1@", "@2@" !== "light");
}
