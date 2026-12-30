// One-time edit of the seat's table, part 2: the wrong one taken and given again by the tool mode, as run.
import { readFileSync, writeFileSync } from "node:fs";
const f = "/home/tsw/requests/OUTSIDE-use-table-2-the-membership.md";
let s = readFileSync(f, "utf8");
const a = "| **Host, idle** (05:23:05.013) |";
if (!s.includes(a)) throw new Error("nf");
s = s.replace(a, "| **Tool mode, the wrong one**: ivy's registration removed by mistake (06:24:15) and put back (06:24:16), on the tip's build | Typed: `pi mcp remove tidetool`, the edit of `opencode.jsonc`, then both files as they stood. Told: `Removed global MCP server \"tidetool\" …`; then `pi mcp list` lists `tidetool: connected, 2 tools (direct, global)` again. | | Her calls answer through all of it from the one server that never ended (`call-1` before, `call-2` between, `call-3` behind), in Pi and in OpenCode. Told: nothing. Nothing was taken, so nothing had to be given again. | D |\n" + a);
writeFileSync(f, s);
