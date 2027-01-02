import { afterEach, beforeEach, describe, expect, it } from "bun:test";
import { symlinkSync } from "node:fs";
import { join } from "node:path";
import { checkoutTree, folderCounts } from "../testing/checkout-tree";
import { folderMemoryNotice } from "./folder-memory";

describe("what a session is told of the memories kept for its folder alone", () => {
    let tree: ReturnType<typeof checkoutTree>;
    beforeEach(() => {
        tree = checkoutTree();
    });
    afterEach(() => tree.remove());

    /** What is told in `directory` where the daemon counts `memories` there, and what it was asked. */
    async function told(directory: string, memories: number, named?: string[]) {
        const asked: string[] = [];
        const client = {
            call: async ({ method, projectRoot }: { method: string; projectRoot: string }) => {
                asked.push(`${method} ${projectRoot}`);
                return folderCounts(method, { memories });
            },
            forgetRoute: async (_session: string, root: string) => void asked.push(`close ${root}`),
        };
        const place = { directory, projectRoot: tree.first };
        return { text: await folderMemoryNotice(client as never, place, named), asked };
    }

    // It rejects a notice that reads the folder's memories, one that leaves its route open, and one that names no way back.
    it("names both ways to have them, from their number alone", async () => {
        const { text, asked } = await told(tree.below, 2);
        expect(text).toStartWith(
            "Eidnara also keeps memories from before for this folder alone, and this session is not given them. To have them back, put an empty .git in this folder, or add the folder to memory.beside_checkout in ",
        );
        expect(text).toEndWith("eidnara.jsonc.");
        expect(asked).toEqual([`kernel.project.show ${tree.below}`, `close ${tree.below}`]);
    });

    it("says that they are given where the user names the folder, by any absolute path to it", async () => {
        const link = join(tree.plain, "link");
        symlinkSync(tree.below, link);
        for (const path of [tree.below, link, `${tree.below}/`])
            expect((await told(tree.below, 2, ["elsewhere", path])).text).toBe(
                "What Eidnara keeps for this folder alone is given beside the checkout's memory.",
            );
        expect((await told(tree.below, 2, ["services/api", tree.first])).text).toContain(".git");
    });

    it("says nothing where there are none, and asks nothing at the root", async () => {
        expect((await told(tree.below, 0)).text).toBeUndefined();
        expect(await told(tree.first, 2)).toEqual({ text: undefined, asked: [] });
    });
});
