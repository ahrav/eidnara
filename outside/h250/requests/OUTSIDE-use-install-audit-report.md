OUTSIDE use: the Install's `npm install` ends with "18 vulnerabilities (1 low, 3 moderate, 9 high, 5 critical)", two of Eidnara's own packages among them, and the README has no word for it

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h250 (use, ergonomics), the control walk of the work laptop and every condition's walk (13 of 13 installs printed the same count). Build: `origin/main` at `532923fca776c43ba5387160766a2edce79a460a`, npm 11.21.3, Node.js 24.24.0, host x86_64, 29 December 2026, the public registry's advisories of that day.

**What I saw.** The last lines that the README's install step prints, in the install directory with the README's `package.json`:

```
$ npm install
...
18 vulnerabilities (1 low, 3 moderate, 9 high, 5 critical)

Some issues need review, and may require choosing
a different dependency.

Run `npm audit` for details.
npm warn install-scripts 1 package has install scripts not yet covered by allowScripts:
npm warn install-scripts   msgpackr-extract@3.0.7 (install: node-gyp-build-optional-packages)
```

`npm audit --json` in that directory (kept as `evidence/c0/npm-audit.json`): 18 packages, `{"low":1,"moderate":3,"high":9,"critical":5}`, `fixAvailable: false` for all 18. By package:

| severity | package | how it comes in | advisory titles npm prints (cut) |
|---|---|---|---|
| critical | `@eidnara/opencode` (direct) | by what it depends on | |
| critical | `cross-spawn` 7.0.0 - 7.1.0 | `@opencode-ai/sdk`, `@opencode-ai/plugin` | command and argument injection on Windows |
| critical | `seroval` <=1.6.9 | `solid-js` 1.9.12, `@opentui/solid` | memory exhaustion, script injection in serialized output |
| critical | `@opencode-ai/plugin`, `@opencode-ai/sdk` | `@eidnara/opencode` `^1.19.6` | by `cross-spawn`, `effect`, `zod` |
| high | `@eidnara/pi` (direct) | by `zod` | |
| high | `zod` <4.6.6 | pinned `4.4.3` in `packages/pi-plugin/package.json` and `packages/opencode-plugin/package.json` | memory exhaustion on oversized constrained collections |
| high | `effect`, `toml`, `parse5`, `solid-js`, `@opentui/solid`, `babel-preset-solid`, `babel-plugin-jsx-dom-expressions` | `@eidnara/opencode` | cookie attribute injection; quadratic parsing; denial of service |
| moderate, low | `glob`, `minimatch`, `babel-plugin-module-resolver`, `@babel/core` | `@opentui/solid` | |

The README's Install says nothing of an audit report, of which of these reach code that runs, or of the `install-scripts` warning. `rg -n 'vulnerab|npm audit' README.md packages/cli/README.md` at the tip finds 0 lines.

**Why it counts for the person at a company.** They were told to try a tool that reads what they type and stores it; the install's last screen says five critical vulnerabilities and names two of the tool's own packages as vulnerable with no fix available. A person cannot tell from the README whether that is expected. One advisory is against a version that the product itself pins (`zod` 4.4.3, fixed in 4.6.6 by npm's range); the others come through OpenCode's SDK and the terminal library. What a company's registry gate does with these packages was not run.

**The commands.**

```
cd <install directory>; npm install            # the README's step; the lines above
npm audit --json > npm-audit.json; jq '.metadata.vulnerabilities' npm-audit.json
jq -r '.vulnerabilities | to_entries[] | [.value.severity, .key, .value.range, (.value.isDirect|tostring), (.value.fixAvailable|tostring)] | @tsv' npm-audit.json
```

Limits: the registry's advisory data of one day, one npm version; whether any advisory is reachable in Eidnara's use of the package was not examined (the `cross-spawn` ones name Windows, which the product does not target).

**What I would change.** (1) Raise the pinned `zod` past the advised range in both plugin packages, and see what of the rest goes with a newer `@opentui/solid` and `solid-js`. (2) Say in the Install, behind the `npm install` block, what the person will see and what it means: the count of the release's day, which advisories do not apply to a Linux install and why, and that the `install-scripts` warning is expected and needs no approval. (3) Keep the audit's count in the release's check list, so that a release whose install prints "critical" is a decision and not a surprise.
