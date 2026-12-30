OUTSIDE use: a rule cannot be looked up by its number: "list 8443" is read as a page and answers with the last page

## What I need

Nothing. This is an outside seat's finding for the lead.

## What I have

Seat h337 (use, ergonomics), bet "the correction that missed". Build: `origin/main` at d16cd9156, installed by the README's Install block on an x86_64 host, Pi 1.10.0; records on the branch `eid-outside/eid-1/outside-h337-ergonomics` under `outside/h337/`.

**What I saw.** The project holds forty memories, among them `The payments service listens on port 8443.` and `The search indexer listens on port 9300.` A person who wants to correct a port rule looks for it by the one word that tells the two services' rules apart, the number. Telling c, a Pi session (`out/c/after-C03.txt`), word for word:

```
$ /eidnara-memory-mark list 8443
## Eidnara Memory

40 memories of /data/tsw/tmp/h337.07iL/w/c/shop, page 14 of 14.

- mem_00e9d89e0c4a0452ef811064e4a089b3
  not in block (written with the memory tool; a search finds it): The cache layer uses Redis 7 with a 15 minute default TTL.

$ /eidnara-memory-mark list 9300
## Eidnara Memory

40 memories of /data/tsw/tmp/h337.07iL/w/c/shop, page 14 of 14.

- mem_00e9d89e0c4a0452ef811064e4a089b3
  not in block (written with the memory tool; a search finds it): The cache layer uses Redis 7 with a 15 minute default TTL.

$ /eidnara-memory-mark list port 8443
## Eidnara Memory

1 of 40 memories of /data/tsw/tmp/h337.07iL/w/c/shop with "port 8443".

- mem_64e9a4e5ee8183f74d683a45218d9261
  block: User stated: The payments service listens on port 8443.
```

A lone number is a page. Page 8443 does not exist, so the answer is the last page, with one row that has nothing to do with a port, and no line says that 8443 was taken as a page, that there is no such page, or how to look for the word. The same number beside another word is searched for and found. The usage under each list says `Find one by words of its text or by its id: /eidnara-memory-mark list WORDS`; that a word of digits alone is no word is said in the README alone ("A page number or words to look for may follow `list`").

Rules that hold a number are the ones a person corrects most by the number: of the thirty corrections of this walk, fourteen changed a value written in digits (ports, timeouts, a size, a TTL, versions, a time of day, a percentage).

**Where it stands.** `packages/opencode-plugin/src/shared/memory-list.ts:93-95`:

```
const [page = ""] = rest;
if (rest.length === 1 && /^\d+$/.test(page)) return { page: Number(page), words: [] };
return { page: 1, words: [...new Set(rest)] };
```

and `:83` ("A page past the last one shows the last"), `:561` (`Math.min(Math.max(1, request.page), pages)`).

**What I would change.** The smallest thing: where the number is past the last page, search for it as a word (a list of 14 pages has no page 8443, so the person meant the word), or at least say so in one line: `There is no page 8443 (the list has 14). To look for the word: /eidnara-memory-mark list port 8443`. A number that is a page of the list stays a page.

**Limits.** Shown in Pi, in one project of forty memories; OpenCode shares the parser. The README bounds one read of the list at 8,192 rows, which is 2,731 pages of three, so a number above that is never a page.
