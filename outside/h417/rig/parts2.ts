// Seat h339: the parts of cases 2 to 6, by name, for run.ts.
import { case2, case2Full, case3 } from "./case23";
import { case4a } from "./case4a";
import { case4b } from "./case4b";
import { case5 } from "./case5";
import { case6a } from "./case6a";
import { case6b } from "./case6b";
import type { World } from "./ctx";
import { Tools } from "./gw";
export const PARTS2: Record<string, (w: World) => Promise<void>> = {
    c2: case2,
    full: async (w) => {
        const probe = (id: string, workspace: string) => async (): Promise<string> => {
            const p = await w.who(id, id.startsWith("c6:") ? null : undefined);
            const opened = await Tools.open(p.env, Tools.bindOf(workspace, p.principal ?? "admin"));
            if (!opened.tools) return `${id.split(":")[1]}'s launch of \`${workspace}\` ends with \`${opened.refused}\` (exit ${opened.status})`;
            await opened.tools.close();
            return `${id.split(":")[1]}'s launch of \`${workspace}\` is bound`;
        };
        await case2Full(w, [probe("c1:alice", "acme"), probe("c3:gil", "globex"), probe("c5:alice", "team-x"), probe("c6:ada", "main")]);
    },
    c3: case3,
    c4: async (w) => {
        await case4a(w);
        await case4b(w);
    },
    c5: case5,
    c6: async (w) => {
        await case6a(w);
        await case6b(w);
    },
};
