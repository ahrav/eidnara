#!/bin/bash
# The made-up project of seat h460: a small Node package in a Git checkout. bash make-project.sh <dir>
set -e
P=$1
mkdir -p "$P" && cd "$P"
git init -q -b main .
git config user.name "Person H460" && git config user.email "person@h460.invalid"
mkdir -p src test scripts docs
cat > README.md <<'X'
# tidepool

A small library that tells teh state of the tide.

## Use

    const { high, low } = require("./src/tide");
X
cat > package.json <<'X'
{
  "name": "tidepool",
  "version": "1.3.0",
  "private": true,
  "main": "src/tide.js",
  "scripts": {
    "test": "node test/run.js --from-npm"
  }
}
X
cat > src/tide.js <<'X'
"use strict";

function high() {
    return "high";
}

function low() {
    return "low";
}

module.exports = { high, low };
X
cat > test/run.js <<'X'
"use strict";
const assert = require("node:assert");
const fs = require("node:fs");
const tide = require("../src/tide");
fs.writeFileSync(process.argv.includes("--from-npm") ? ".ran-npm-test" : ".ran-check", new Date().toISOString() + "\n", { flag: "a" });
assert.strictEqual(tide.high(), "high");
assert.strictEqual(tide.low(), "low");
console.log("2 tests passed");
X
cat > scripts/check.sh <<'X'
#!/bin/sh
cd "$(dirname "$0")/.." && node test/run.js && echo "check ok"
X
chmod +x scripts/check.sh
printf '# Notes\n\nNothing yet.\n' > docs/notes.md
printf '.ran-npm-test\n.ran-check\n' > .gitignore
git add -A && git commit -q -m "First import of the tide library"
printf '\nSee docs/notes.md.\n' >> README.md
git commit -q -am "Point the readme at the notes"
git tag base
git log --oneline
