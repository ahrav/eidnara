// Seat h373: Pi's own command line with further words behind it, as `pi <the rig's words> <these words>`.
// H373_PI_CLI names Pi's `dist/cli.js`; H373_PI_ARGS is a JSON array of the words to add.
process.argv.push(...JSON.parse(process.env.H373_PI_ARGS ?? "[]"));
await import(process.env.H373_PI_CLI);
