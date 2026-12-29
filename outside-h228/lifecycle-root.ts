// h228: the data root that the plugins' lifecycle resolves for an environment, and where its refusal ended
import { resolveLifecycleDataRoot, rootFaultOf } from "/data/tsw/checkout/packages/opencode-plugin/src/shared/host-lifecycle/paths";
import { getDataDir } from "/data/tsw/checkout/packages/opencode-plugin/src/shared/data-path";
for (const value of JSON.parse(process.argv[2]) as (string | null)[]) {
    const env: Record<string, string | undefined> = { HOME: process.argv[3], ...(value === null ? {} : { XDG_DATA_HOME: value }) };
    const resolution = resolveLifecycleDataRoot(env);
    console.log(`XDG_DATA_HOME=${JSON.stringify(value)}\tlifecycle: ${JSON.stringify(resolution)}\tfault: ${JSON.stringify(rootFaultOf(resolution))}`);
}
