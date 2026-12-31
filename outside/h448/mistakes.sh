#!/usr/bin/env bash
# The outside seat h448, part 2: one ordinary mistake of a case's author a directory, loaded and run by the suite on its
# scripted provider. usage: mistakes.sh <author-run> <base case file> <work directory> <records directory>
# The base file holds one step a line: line 2 the name, 3 the capability, 5 to 18 the steps 0 to 13.
set -u
A=$1; BASE=$2; WORK=$3; REC=$4
NAME=shared-case-2-corrected-twice.json
rm -rf "$WORK"; mkdir -p "$WORK" "$REC"
printf 'id\tmistake\tverdict\tnames the file\tline and column\tstep\tnames the wrong word\tnames the right word\tbytes\twords\n' > "$REC/table.tsv"

# mk <id>: a directory of the mistake with the base file in it; prints the file's path
mk() { mkdir -p "$WORK/$1"; cp "$BASE" "$WORK/$1/$NAME"; printf '%s' "$WORK/$1/$NAME"; }

# one <id> <the mistake> <the wrong word> <the right word> [<the entry's name>]
one() {
  local id=$1 what=$2 wrong=$3 right=$4 entry=${5:-$NAME} dir="$WORK/$1" out code verdict words
  out=$("$A" "$dir" release 2>&1); code=$?
  { printf '%s\n' "$out"; echo "exit=$code"; } | sed "s|$WORK/||g" > "$REC/$id.txt"
  case $code in
    3) verdict=refused; words=$(printf '%s\n' "$out" | sed -n 's/^REFUSED\t//p');;
    0) verdict='taken, passes'; words=$(printf '%s\n' "$out" | grep '^CASE' | cut -f3 | tr '\n' ' ');;
    1) verdict='taken, fails'; words=$(printf '%s\n' "$out" | grep '^CASE' | cut -f3 | tr '\n' ' ');;
    *) verdict="exit $code"; words=$out;;
  esac
  words=$(printf '%s' "$words" | sed "s|$WORK/||g" | tr '\n\t' '  ')
  local f=n l=n s=n w=- r=-
  case $words in *"$entry"*) f=y;; esac
  printf '%s' "$words" | grep -qE 'line [0-9]+ column [0-9]+' && l=y
  printf '%s' "$words" | grep -qE "[Ss]teps? [0-9]+" && s=y
  if [ -n "$wrong" ]; then w=n; case $words in *"$wrong"*) w=y;; esac; fi
  if [ -n "$right" ]; then r=n; case $words in *"$right"*) r=y;; esac; fi
  printf '%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\n' "$id" "$what" "$verdict" "$f" "$l" "$s" "$w" "$r" "${#words}" "$words" >> "$REC/table.tsv"
}

f=$(mk 00-as-written); one 00-as-written 'the base file, as written' '' ''

f=$(mk 01-trailing-comma); sed -i '18s/$/,/' "$f"; one 01-trailing-comma 'a comma behind the last step' '' ''
f=$(mk 02-byte-order-mark); { printf '\xef\xbb\xbf'; cat "$BASE"; } > "$f"; one 02-byte-order-mark 'a byte-order mark at the head of the file' '' ''
f=$(mk 03-comment); sed -i '9a\    // the second harness corrects it twice' "$f"; one 03-comment 'a comment line between two steps' '//' ''
f=$(mk 04-number-as-string); sed -i '8s/"limit": 5/"limit": "5"/' "$f"; one 04-number-as-string 'the limit written as a string' '"5"' 'limit'
f=$(mk 05-misspelled-case-member); sed -i '3s/"capability"/"capabilty"/' "$f"; one 05-misspelled-case-member 'the case member capability misspelled' 'capabilty' 'capability'
f=$(mk 06-misspelled-call-member); sed -i '8s/"deadline_ms"/"deadline"/' "$f"; one 06-misspelled-call-member 'the member deadline_ms of a Find written deadline' 'deadline' 'deadline_ms'
f=$(mk 07-misspelled-statement); sed -i '8s/{"find":/{"finds":/' "$f"; one 07-misspelled-statement 'the statement find written finds' 'finds' 'find'
f=$(mk 08-misspelled-expect-member); sed -i '8s/"includes"/"include"/' "$f"; one 08-misspelled-expect-member 'the expectation includes written include' 'include' 'includes'
f=$(mk 09-wrong-outcome-word); sed -i '9s/"outcome": "content"/"outcome": "contents"/' "$f"; one 09-wrong-outcome-word 'the outcome content written contents' 'contents' 'content'
f=$(mk 10-wrong-freshness-word); sed -i '8s/"current"/"fresh"/' "$f"; one 10-wrong-freshness-word 'the freshness current written fresh' 'fresh' 'current'
f=$(mk 11-category-in-lower-case); sed -i '6s/"DECISION"/"decision"/' "$f"; one 11-category-in-lower-case 'the category DECISION in lower case' 'decision' 'DECISION'
f=$(mk 12-statement-capitalized); sed -i '8s/{"find":/{"Find":/' "$f"; one 12-statement-capitalized 'the statement find written Find' 'Find' 'find'
f=$(mk 13-member-twice); sed -i '8s/"limit": 5,/"limit": 5, "limit": 3,/' "$f"; one 13-member-twice 'the member limit twice in one Find' 'limit' ''
f=$(mk 14-explicit-null); sed -i '3s/.*/  "capability": null,/' "$f"; one 14-explicit-null 'the capability written as null' 'null' ''
f=$(mk 15-no-name); sed -i '2d' "$f"; one 15-no-name 'no name' '' 'name'
f=$(mk 16-empty-name); sed -i '2s/.*/  "name": "",/' "$f"; one 16-empty-name 'an empty name' '' 'name'
f=$(mk 17-no-step); sed -i '5,18d' "$f"; one 17-no-step 'an empty list of steps' '' 'steps'
f=$(mk 18-no-call); sed -i '7,18d; 6s/,$//' "$f"; one 18-no-call 'a workspace and a put, and no call' '' ''
f=$(mk 19-empty-expectation); sed -i '8s/"expect": {.*/"expect": {}}},/' "$f"; one 19-empty-expectation 'a Find that expects nothing' '' 'expect'
f=$(mk 20-no-expectation); sed -i '8s/, "expect": {.*/}},/' "$f"; one 20-no-expectation 'a Find with no expect member' '' 'expect'
f=$(mk 21-misspelled-memory); sed -i '9s/{"first": "valve"}/{"first": "vlave"}/' "$f"; one 21-misspelled-memory 'a Read of a memory that no step states (vlave)' 'vlave' 'valve'
f=$(mk 22-misspelled-gateway); sed -i '8s/"gateway": "first"/"gateway": "frist"/' "$f"; one 22-misspelled-gateway 'a Find on a gateway that no Bind names (frist)' 'frist' 'first'
f=$(mk 23-misspelled-workspace); sed -i '6s/"workspace": "shared"/"workspace": "shard"/' "$f"; one 23-misspelled-workspace 'a put into a workspace that no step states (shard)' 'shard' 'shared'
f=$(mk 24-bind-with-no-close); sed -i '14,18s/"gateway": "second"/"gateway": "first"/; 12d' "$f"; one 24-bind-with-no-close 'a second Bind of a gateway that no close ended' 'first' 'close'
f=$(mk 25-call-behind-a-close); sed -i -e '12d' -e '8a\    {"close": {"gateway": "first"}},' "$f"; one 25-call-behind-a-close 'a Read on a gateway behind its close' 'first' ''
f=$(mk 26-count-no-answer-meets); sed -i '8s/"count": 1/"count": 2/' "$f"; one 26-count-no-answer-meets 'a count of 2 where one memory stands' '2' '1'
f=$(mk 27-outcome-of-the-old-pair); sed -i '15s/"outcome": "changed"/"outcome": "content"/' "$f"; one 27-outcome-of-the-old-pair 'content expected of a pair behind a correction' 'content' 'changed'
f=$(mk 28-limit-zero); sed -i '8s/"limit": 5/"limit": 0/' "$f"; one 28-limit-zero 'a limit of 0 with a result expected' '0' 'limit'
f=$(mk 29-deadline-zero); sed -i '8s/"deadline_ms": 1000/"deadline_ms": 0/' "$f"; one 29-deadline-zero 'a deadline of 0 ms with a result expected' '0' 'deadline_ms'
f=$(mk 30-version-3); sed -i '7s/"versions": \[1\]/"versions": [3]/' "$f"; one 30-version-3 'a Bind that offers version 3 and expects bound' '3' 'versions'
f=$(mk 31-version-2-in-the-release-set); sed -i 's/"versions": \[1\]/"versions": [2]/' "$f"; one 31-version-2-in-the-release-set 'both Binds offer version 2, run as the release set is' '2' 'versions'
f=$(mk 32-extension-jsn); mv "$f" "${f%.json}.jsn"; one 32-extension-jsn 'the file named .jsn' '.jsn' '.json' shared-case-2-corrected-twice.jsn
f=$(mk 33-extension-upper-case); mv "$f" "${f%.json}.JSON"; one 33-extension-upper-case 'the file named .JSON' '.JSON' '.json' shared-case-2-corrected-twice.JSON
f=$(mk 34-subdirectory); mkdir "$WORK/34-subdirectory/shared"; mv "$f" "$WORK/34-subdirectory/shared/"; one 34-subdirectory 'the file in a subdirectory of the case directory' 'shared' '' shared
f=$(mk 35-one-name-in-two-files); cp "$f" "$WORK/35-one-name-in-two-files/shared-case-2-corrected-again.json"; one 35-one-name-in-two-files 'a copy of the file under a second name, the case name unchanged' 'shared-case-2-corrected-again.json' 'shared-case-2-corrected-twice.json' shared-case-2-corrected-twice.json
f=$(mk 36-editor-backup); cp "$f" "$f~"; one 36-editor-backup 'an editor backup beside the file (name ends in ~)' '~' '' 'shared-case-2-corrected-twice.json~'
f=$(mk 37-editor-swap-file); printf 'b0VIM 9.1' > "$WORK/37-editor-swap-file/.$NAME.swp"; one 37-editor-swap-file 'an editor swap file beside the file' '.swp' '' ".$NAME.swp"
f=$(mk 38-readme-beside); printf '# The cases of this directory\n' > "$WORK/38-readme-beside/README.md"; one 38-readme-beside 'a README.md beside the file' 'README.md' '' README.md
f=$(mk 39-symbolic-link); mkdir "$WORK/39-kept-elsewhere"; mv "$f" "$WORK/39-kept-elsewhere/$NAME"; ln -s "../39-kept-elsewhere/$NAME" "$f"; one 39-symbolic-link 'the file is a symbolic link to a file kept elsewhere' 'link' ''
f=$(mk 40-key-as-a-string); sed -i '9s/"key": {"first": "valve"}/"key": "valve"/' "$f"; one 40-key-as-a-string 'the key of a Read written as the memory name alone' 'valve' 'first'
f=$(mk 41-two-cases-in-one-file); { echo '['; cat "$BASE"; echo ','; sed '2s/corrected twice/corrected thrice/' "$BASE"; echo ']'; } > "$f"; one 41-two-cases-in-one-file 'two cases in one file, as a list' '' ''
f=$(mk 42-empty-file); : > "$f"; one 42-empty-file 'an empty file' '' ''
f=$(mk 43-crlf); sed -i 's/$/\r/' "$f"; one 43-crlf 'lines that end in CR LF' '' ''
f=$(mk 44-unreadable); chmod 000 "$f"; one 44-unreadable 'a file that its owner cannot read (mode 000)' '' ''; chmod 644 "$f"
f=$(mk 45-wrong-store-word); sed -i '13s/"restarted"/"restart"/' "$f"; one 45-wrong-store-word 'the store state restarted written restart' 'restart' 'restarted'
f=$(mk 46-two-statements-in-one-step); sed -i '12s/.*/    {"close": {"gateway": "first"}, "store": "restarted"},/; 13d' "$f"; one 46-two-statements-in-one-step 'a close and a store state in one step' '' ''
f=$(mk 47-limit-as-a-fraction); sed -i '8s/"limit": 5/"limit": 5.0/' "$f"; one 47-limit-as-a-fraction 'the limit written 5.0' '5.0' 'limit'
f=$(mk 48-includes-an-unstated-memory); sed -i '8s/"includes": \["valve"\]/"includes": ["vlave"]/' "$f"; one 48-includes-an-unstated-memory 'a Find that includes a memory no step states (vlave)' 'vlave' 'valve'
f=$(mk 49-text-behind-the-end); echo '}' >> "$f"; one 49-text-behind-the-end 'a second closing brace behind the case' '' ''
f=$(mk 50-steps-as-an-object); sed -i '4s/\[/{/; 19s/\]/}/' "$f"; one 50-steps-as-an-object 'the steps in braces, not brackets' '' 'steps'
f=$(mk 51-principal-misspelled-once); sed -i '14s/"principal": "alice"/"principal": "alcie"/' "$f"; one 51-principal-misspelled-once 'the second Bind names the principal alcie' 'alcie' 'alice'
f=$(mk 52-read-weakened); sed -i '15s/"expect": {.*/"expect": {"outcome": "changed"}}},/; 16s/"expect": {.*/"expect": {"outcome": "content"}}},/' "$f"; one 52-read-weakened 'both Reads behind the restart name no memory' '' 'memory'
f=$(mk 53-capability-of-another-source); sed -i '3s/"source": "memory"/"source": "memroy"/' "$f"; one 53-capability-of-another-source 'the capability names the source memroy' 'memroy' 'memory'
f=$(mk 54-query-without-its-word); sed -i '17s/"query": "eight"/"query": "eihgt"/' "$f"; one 54-query-without-its-word 'a query misspelled (eihgt) with one result expected' 'eihgt' 'eight'
f=$(mk 55-capability-of-the-template); sed -i '3s/.*/  "capability": {"source": "derived", "operation": "find"},/' "$f"; one 55-capability-of-the-template 'the capability line of the file it was copied from (derived, find), which no step asks' 'derived' ''
f=$(mk 56-capability-of-write); sed -i '3s/"operation": "read"/"operation": "write"/' "$f"; one 56-capability-of-write 'the capability names write, which no step sends' 'write' 'read'
f=$(mk 57-explicit-empty-list); sed -i '8s/"includes": \["valve"\]/"includes": ["valve"], "excludes": []/' "$f"; one 57-explicit-empty-list 'an empty excludes list in a Find' 'excludes' ''
f=$(mk 58-capability-by-position); sed -i '3s/.*/  "capability": ["memory", "read"],/' "$f"; one 58-capability-by-position 'the capability written as a list of two words' 'capability' ''
f=$(mk 59-editor-lock-link); ln -s 'tsw@host.4242:1767193200' "$WORK/59-editor-lock-link/.#$NAME"; one 59-editor-lock-link 'an Emacs lock beside the file (a link that names no file)' '.#' '' ".#$NAME"
f=$(mk 60-finder-file); printf 'Bud1' > "$WORK/60-finder-file/.DS_Store"; one 60-finder-file 'a .DS_Store beside the file' '.DS_Store' '' .DS_Store
f=$(mk 61-word-as-an-object); sed -i '13s/.*/    {"store": {"restarted": {}}},/' "$f"; one 61-word-as-an-object 'the store state restarted written as an object' 'restarted' ''
f=$(mk 62-no-source-in-a-bind); sed -i '7s/"sources": \["memory"\]/"sources": []/' "$f"; one 62-no-source-in-a-bind 'the first Bind asks no source and expects bound' 'sources' ''
f=$(mk 63-misspelled-operation); sed -i '7s/"operations": \["find", "read"\]/"operations": ["find", "reed"]/' "$f"; one 63-misspelled-operation 'the first Bind asks the operation reed' 'reed' 'read'
f=$(mk 64-bound-as-true); sed -i '7s/"expect": {"bound": {}}/"expect": {"bound": true}/' "$f"; one 64-bound-as-true 'the first Bind expects bound: true' 'true' 'bound'
f=$(mk 65-missing-of-a-stated-memory); sed -i '9s/"expect": {.*/"expect": {"outcome": "missing"}}},/' "$f"; one 65-missing-of-a-stated-memory 'a Read of a stated memory expects missing' 'missing' 'content'
f=$(mk 66-a-step-pasted-twice); sed -i '6p' "$f"; one 66-a-step-pasted-twice 'the put pasted twice' 'valve' ''
f=$(mk 67-correct-ahead-of-its-put); sed -i '10{h;d}' "$f"; sed -i '5a\    {"correct": {"memory": "valve", "summary": "The cellar valve opens at seven", "rationale": "the tank fills more slowly in winter"}},' "$f"; one 67-correct-ahead-of-its-put 'a correct one step ahead of the put of its memory' 'valve' ''
f=$(mk 68-one-more-operation-word); sed -i '7s/"operations": \["find", "read"\]/"operations": ["find", "read", "reed"]/' "$f"; one 68-one-more-operation-word 'the first Bind asks find, read and reed' 'reed' 'read'
f=$(mk 69-one-more-source-word); sed -i '7s/"sources": \["memory"\]/"sources": ["memory", "memroy"]/' "$f"; one 69-one-more-source-word 'the first Bind asks the sources memory and memroy' 'memroy' 'memory'
f=$(mk 70-writer-misspelled); sed -i '6s/"writer": "user"/"writer": "usr"/' "$f"; one 70-writer-misspelled 'the put names the writer usr' 'usr' 'user'
echo "$(($(wc -l < "$REC/table.tsv") - 1)) rows"
