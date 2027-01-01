// seat h515, after cli.ts of the seat h454: the product's own command line (packages/cli/src/dispatch.ts) run from the checkout's source by bun
import { dispatchCli } from "/data/tsw/checkout/packages/cli/src/dispatch.ts";
process.exitCode = await dispatchCli();
