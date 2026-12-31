// Seat h425: the official client of the protocol (@modelcontextprotocol/sdk, the release of the directory it runs
// in) as a harness that embeds it would use it: connect to the README's launch, list the tools, call Find.
// usage (in a directory with that release installed): node sdk-client.mjs <eidnara-host> '<bind>'
import { Client } from "@modelcontextprotocol/sdk/client/index.js";
import { StdioClientTransport } from "@modelcontextprotocol/sdk/client/stdio.js";
import { readFileSync } from "node:fs";
const [host, bind] = process.argv.slice(2);
const version = JSON.parse(readFileSync("./node_modules/@modelcontextprotocol/sdk/package.json", "utf8")).version;
const transport = new StdioClientTransport({ command: host, args: ["gateway", "--tools", bind], env: { XDG_DATA_HOME: process.env.XDG_DATA_HOME, HOME: process.env.HOME }, stderr: "pipe" });
let err = "";
transport.stderr?.on("data", (d) => (err += d));
const client = new Client({ name: "h425-sdk-client", version: "0" }, { capabilities: {} });
try {
  await client.connect(transport);
  const tools = await client.listTools();
  const found = await client.callTool({ name: "memory_find", arguments: { query: "zorvex", sources: ["memory"], limit: 5 } });
  console.log(`sdk ${version}: connected; tools ${tools.tools.map((t) => t.name).join(",")}; Find gave ${found.content.length} blocks, ${JSON.parse(found.content[0].text).results.length} results`);
} catch (e) {
  console.log(`sdk ${version}: ${e.constructor.name}: ${e.message}`);
}
await client.close().catch(() => {});
await new Promise((r) => setTimeout(r, 300));
console.log("  the launch's line: " + (err.split("\n").find((l) => l.includes('"initialize"')) ?? "(none)"));
