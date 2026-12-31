// who.ts <root> <workspace> <query> <principal>...: what a version 2 binding of each principal finds for one query.
import { Gateway } from "./lib.ts";
const [root, workspace, query, ...principals] = process.argv.slice(2);
for (const principal of principals) {
  const gateway = await Gateway.open(root, workspace, [2], principal);
  const texts = (await gateway.served(query)).map((result) => result.summary);
  console.log(`${principal} (version ${gateway.bound.version}): ${JSON.stringify(texts)}`);
  await gateway.close();
}
