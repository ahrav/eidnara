// rebind.ts: a host's first retry. One gateway under a data root with no daemon: Bind (refused), then the command
// given after "--" is run (the daemon's start), then Bind again on the same gateway, then a Find.
// usage: XDG_DATA_HOME=<root> bun run rebind.ts <gateway command...> -- <command to run between the Binds...>
import { Gateway } from "./client";
const args = process.argv.slice(2);
const cut = args.indexOf("--");
const [cmd, between] = [args.slice(0, cut), args.slice(cut + 1)];
const env: Record<string, string> = {};
for (const [name, v] of Object.entries(process.env)) if (v !== undefined) env[name] = v;
const gateway = new Gateway(cmd, env, (l) => console.log(`  gateway log: ${l}`));
const bind = () => gateway.bind({ versions: [1], workspace: "w", principal: "p", host_session: "s", sources: ["memory"], operations: ["find", "read"] });
const show = (a: object) => JSON.stringify(a).replace(/"handle":"[0-9a-f]{64}"/, '"handle":"…"');
console.log("first Bind:", show(await bind()));
const ran = Bun.spawnSync(between, { env, stdin: "ignore" });
console.log(`between: ${between[0]?.split("/").pop()} ${between[1]} -> status ${ran.exitCode}: ${ran.stdout.toString().slice(0, 110)}`);
const second = await bind();
console.log("second Bind, same gateway:", show(second));
if (second.kind === "bound") {
  let found = await gateway.find({ handle: second.handle, query: "harbor", sources: ["memory"], limit: 3, deadline_ms: 2000 });
  console.log("Find:", show(found));
  for (let i = 0; i < 20 && found.kind === "found" && found.sources[0]?.outcome === "unavailable"; i++) {
    await Bun.sleep(500);
    found = await gateway.find({ handle: second.handle, query: "harbor", sources: ["memory"], limit: 3, deadline_ms: 2000 });
    console.log("Find again:", show(found));
  }
}
console.log("gateway exit status:", await gateway.close());
