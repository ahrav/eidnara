OUTSIDE use: prototype: a name that was written and is not in force is said at the session's start, and a token in another form is refused

## What I need

Nothing. This is an outside seat's finding for the lead, with a prototype. It opens no pull request.

## What I have

Seat h467 (use, ergonomics; statement O2.5), host x86_64. Branch `eid-outside/eid-1/outside-h467-ergonomics`, cut from the default branch's tip `77cc66a206`. The prototype answers the findings `OUTSIDE-use-name-written-where-it-is-not-read` and `OUTSIDE-use-token-in-a-shells-form-is-the-name` with the smallest change that I could measure against the tip in the same walk. Three commits, 143 production lines in five files, three test files (229 lines), 11 lines of the README:

1. `4183a34833` "refuse a name written as a token that nothing replaces". `packages/opencode-plugin/src/config/schema/eidnara.ts`: `PrincipalSchema` gets a second refinement, `UNREPLACED_TOKEN = /^\$|^%[^%]+%$|^<[^<>]*>$|\{\s*(?:env|file)\b/i`, and `UnusablePrincipalError` a cause of its own. What a person reads at the start of Pi: `Eidnara is off: The "principal" in <file> is written as a token that Eidnara does not replace, such as $NAME, ${NAME}, %NAME% or {ENV:NAME}, and would be one name for everyone who writes it. The forms that are replaced are {env:NAME} and {file:path}. Without the name, your statements would be stored as the project's. Correct the file, or take the name out. Restart Pi after fixing the file to retry loading it.` Both plugins take the schema, so OpenCode refuses the same (doctor: `FAIL Could not load Eidnara config: The "principal" in <file> is written as a token ...`).
2. `73faddf296` "a load warns of a name in a file that is not read". New `packages/opencode-plugin/src/config/unread-name.ts` (`unreadNameWarnings`), called by both loaders where no name is in force (`packages/opencode-plugin/src/config/index.ts`, `packages/pi-plugin/src/config/index.ts`). It looks at the `eidnara.json` beside the `eidnara.jsonc` that is read, and at `$HOME/.config/eidnara/eidnara.jsonc` and `.json` where `XDG_CONFIG_HOME` names another home, and asks the loaders' own `writesPrincipal` of each text. The warning: `[user config] <the unread file> writes a "principal", and that file is not read: Eidnara goes by <the file that is read>. No name is in force, so what you state is stored as the project's. Write the key into the file that is read.` It reaches the plugin's log and `eidnara doctor` (`WARN`) for both harnesses, and OpenCode's list of a configuration's warnings.
3. `9770a343a0` "Pi says at a session's start that a written name is not in force". `packages/pi-plugin/src/index.ts`: where no name is in force, each warning of the load that is about the name (the one above, and `Ignoring principal from project config ...`) is shown once in a runtime, in the first session with an interface, as `Eidnara config warning: ...` with the sentence `No name is in force, so what you state is stored as the project's.` The README's paragraph on the name says both changes.

**Tip against prototype, in one walk** (the rows stand in `OUTSIDE-use-result-table-2`, part B; records `outside-h467/runs/prototype-pi/`, `runs/prototype-opencode/`):

- The 7 forms of a token in another form, Pi: sentences stored under the literal text 7 to 0; lines `(for this user alone)` in the second person's block 7 to 0; refused at the start 0 to 7. OpenCode (`{ENV:H467_NAME}`, `${H467_NAME}`): lines in the second person's block 2 to 0.
- The 3 documented places that are not read, Pi: notices at the start that name the file 0 to 3. The sentence is still stored for the project and given to the second person (3 and 3 at both): the prototype says it and does not refuse. OpenCode (`json-beside-jsonc`, `home-config`): `WARN` lines in doctor 0 to 2, lines in the plugin's log 0 to 2.
- The 2 guesses (`EIDNARA_PRINCIPAL` in the shell; the key in Pi's `settings.json`): 0 notices at both. The prototype does not look there.
- 10 further forms (controls, names taken as meant, a name of white space, the old refusal): 0 of 10 rows of the table changed.

**The checks, on the tree of the head `9770a343a0`.** `scripts/forbid-comment-markers.sh`, `bun run typecheck` and `bun run lint`: exit 0. `bun run test` (every package, and `bun test ./scripts`): exit 0; `packages/opencode-plugin` 7,833 passed and 2 skipped of 7,835; `packages/pi-plugin` 1,838 passed of 1,838, the three new tests among them (the package's suite was run a second time behind the new test file); `packages/cli` 1,082 passed and 3 skipped; `packages/e2e-tests` 1,290 passed and 18 skipped; `./scripts` 307 passed. `bun run build`: exit 0, and `git diff --exit-code -- packages/opencode-plugin/src/tui-compiled` clean. No Rust file changed, so I ran no cargo lane. GitHub's checks: read once behind the push, in the result note.

**What the tests hold.** `packages/opencode-plugin/src/config/index.test.ts`: eight texts in a token's form are refused with the new sentence, and five names that hold one of the characters and are no token are kept (`a$b`, `50%`, `<3 alice`, `{mirel}`, `alice {environment}`), which rejects a refusal of every name with such a character. `packages/opencode-plugin/src/config/unread-name.test.ts`: a file that writes the key is named; one that writes it in a comment or not at all is not; the file that is read is never named. `packages/pi-plugin/src/index-name-notice.test.ts`: the notice is shown once, not without an interface, and not where the user's own file names the person.

**Decisions of mine that the lead may rule otherwise.**

- The unread places get a notice and no refusal. The product refuses a name that it cannot read ("Without the name, your statements would be stored as the project's"), and the same reasoning would turn Eidnara off here until the file is right. I kept to a notice: a refusal for the project's file would let a repository switch Eidnara off for everyone who clones it, and a refusal for the other two is a new off state that a ticket should weigh.
- A person whose name really is `$USER`, `%x%` or `<x>` is refused. I hold that for no case to keep; the pattern is one line.
- The notice in OpenCode's terminal is left to the terminal's existing list of a configuration's warnings (`packages/opencode-plugin/src/tui/index.tsx`), which the new warning enters. I did not run a terminal.

**Limits, and what a landing change needs beyond this.**

- The loaders now read `$HOME/.config/eidnara/eidnara.jsonc` where `XDG_CONFIG_HOME` names another home. The OpenCode package's test preload isolates `XDG_CONFIG_HOME` and not `HOME`, so on a developer's machine whose own file there writes a `principal`, each test that loads a configuration with no name would carry one more warning. On this host the suites pass (no such file). A landing change sets `HOME` in the preloads or hands the environment in.
- The daemon's own reading of the user's file (`crates/daemon/src/config.rs`) is untouched: the name reaches the daemon by the route, and no route is opened where a plugin refuses.
- Not covered: the two guesses; a name written in a third place; the words of the 17 older refusals (`OUTSIDE-use-one-sentence-for-seventeen-slips`); a line in doctor that says the name in force.
- One run a form on one host, debug builds, a scripted model, Pi over RPC and OpenCode as a server.
