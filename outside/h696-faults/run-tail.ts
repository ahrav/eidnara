
const name = process.argv[2] ?? "";
const chosen = cases[name];
if (!chosen) {
    console.log(Object.keys(cases).join("\n"));
    process.exit(2);
}
const at = new Case(name, chosen.build);
try {
    chosen.before?.(at);
    at.start();
    const told = await chosen.run(at);
    at.note(`RESULT ${name}: ${told}`);
} catch (error) {
    at.note(`RESULT ${name}: the case broke off: ${error instanceof Error ? error.stack : error}`);
} finally {
    at.end();
}
process.exit(0);
