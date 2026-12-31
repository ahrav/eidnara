// Outside seat h394: the cases of the fixture `injected-blocks.json` whose `kept` the plugin of the default branch's
// tip (`system-directive.tip.ts`) does not give: `bun outside-h394/fixture-at-tip.ts`.
import fixture from "../../opencode-plugin/src/shared/__fixtures__/injected-blocks.json";
import { removeInjectedBlocks } from "./system-directive.tip";

for (const { name, text, kept } of fixture.cases) {
    const tip = removeInjectedBlocks(text);
    if (tip !== kept) console.log(JSON.stringify({ name, kept, tip }));
}
console.log(JSON.stringify({ cases: fixture.cases.length }));
