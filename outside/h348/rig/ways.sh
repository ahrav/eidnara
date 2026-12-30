#!/bin/bash
# h348 rig: the ways in which a person's own file, or its list of transient tools, is not read.
# usage: ways.sh break p|o WAY     leaves the user's configuration directory in that way
#        ways.sh repair p|o [LIST] puts a whole good file back, with the list ["bash"] unless LIST is given
#        ways.sh good p|o [LIST]   prints a whole good file with that list (no list where LIST is empty)
S=/data/tsw/tmp/h348.aQ8yDF
ACT=$1; U=$2; W=$3
D=$S/$U/c/eidnara
F=$D/eidnara.jsonc

good() { # $1 = the retention member with its trailing comma, or nothing
  if [ "$U" = p ]; then
    printf '{\n  "$schema": "https://raw.githubusercontent.com/ahrav/eidnara/main/assets/eidnara.schema.json",\n  %s\n  "history_summarizer": { "model": "amazon-bedrock/us.anthropic.claude-haiku-4-5-20251001-v1:0" }\n}\n' "$1"
  else
    printf '{\n  "$schema": "https://raw.githubusercontent.com/ahrav/eidnara/main/assets/eidnara.schema.json",\n  "context_researcher": { "disable": true },\n  %s\n  "history_summarizer": { "model": "amazon-bedrock/us.anthropic.claude-haiku-4-5-20251001-v1:0" },\n  "memory": { "pasted_text": { "enabled": false } }\n}\n' "$1"
  fi
}
clean() { # takes away whatever an earlier way left
  chmod -f u+rwx $F 2>/dev/null
  [ -d "$F" ] && rmdir "$F"
  rm -f "$F" "$D/eidnara.json" "$D/gone.jsonc"
  mkdir -p "$D"
}
LISTED='"retention": { "transient_tools": ["bash"] },'

case "$ACT" in
good) if [ -n "$W" ]; then good "\"retention\": { \"transient_tools\": $W },"; else good ""; fi ;;
repair) clean; if [ -n "$W" ]; then good "\"retention\": { \"transient_tools\": $W }," > $F; else good "$LISTED" > $F; fi ;;
break)
  clean
  case "$W" in
  w01) good '"retention": { "transient_tools": ["bash"] }' > $F ;;                      # a comma missing behind the block
  w02) good "$LISTED" | sed '1a\  // caf\xe9: the list of what must not be kept' > $F ;; # one byte of Latin-1 in a comment
  w03) { good "$LISTED" | head -2; printf '  // '; head -c 1100000 /dev/zero | tr '\0' 'x'; printf '\n'; good "$LISTED" | tail -n +3; } > $F ;; # over 1 MiB
  w04) good "$LISTED" > $F; chmod 000 $F ;;                                             # no permission
  w05) mkdir $F ;;                                                                      # a directory in the file's place
  w06) ln -s $D/gone.jsonc $F ;;                                                        # a link without a target
  w07) good '"retention": { "transient_tools": ["bash"] }' > $F; good "$LISTED" > $D/eidnara.json ;; # .jsonc does not parse, .json beside it is good
  w08a) good '"retention": { "transient_tools": ["bash"] }, "retention": {},' > $F ;;    # the key twice, the list first
  w08b) good '"retention": {}, "retention": { "transient_tools": ["bash"] },' > $F ;;    # the key twice, the list last
  w08c) good '"retention": { "transient_tools": ["bash"], "transient_tools": [] },' > $F ;; # the list twice
  w11) good '"retention": { "transient_tools": "bash" },' > $F ;;                       # one name where a list belongs
  w12) good '"retention": { "transient_tools": ["bash", "ba*sh"] },' > $F ;;            # an entry that is no name
  w13) L=$(seq -f '"tool_%g"' -s ', ' 1 64); good "\"retention\": { \"transient_tools\": [\"bash\", $L] }," > $F ;; # 65 entries
  w14) good '"retention": { "transient_tools": ["bash", "read", "bash"] },' > $F ;;     # an entry twice
  w16) good '"retention": { "transient_tools": null },' > $F ;;                         # null where the list belongs
  w16b) good '"retention": null,' > $F ;;                                               # null where the block belongs
  w20) { printf '\xef\xbb\xbf'; good "$LISTED"; } > $F ;;                               # a byte-order mark in front
  w21) : > $F ;;                                                                        # an empty file
  w22) printf '["bash"]\n' > $F ;;                                                      # the list alone in the file
  w26) good '"retention": { "transient_tools": ["*"] },' > $F ;;                        # the star alone
  w27) good '"retention": { "transient_tools": ["{env:PRIVATE_TOOL}"] },' > $F ;;       # a reference in the place of a name
  w28) good "$LISTED" | iconv -f UTF-8 -t UTF-16 > $F ;;                                # saved as UTF-16
  w29) good '"retention": { "transient_tools": ["bash"], "note": "customer data" },' > $F ;; # a second key in the block
  w30) good "$LISTED" | sed 's/"transient_tools"/"Transient_Tools"/' > $F ;;            # the key in other letters
  # the same list, written in ways that one reader of the file may take and the other not
  e01) good '"retention": { "transient_tools": ["bash",] },' > $F ;;                      # a comma behind the last entry
  e02) good "$LISTED" | sed 's/^\(  "history_summarizer".*\)$/\1,/' > $F; [ "$U" = o ] && { good "$LISTED" | sed 's/^\(  "memory".*\)$/\1,/' > $F; } ;; # a comma behind the last member
  e03) good "$LISTED" | sed '1a\  /* the tools whose results\n     must not be kept */' > $F ;;  # a block comment
  e04) good "'retention': { 'transient_tools': ['bash'] }," > $F ;;                       # single quotes
  e05) good 'retention: { transient_tools: ["bash"] },' > $F ;;                           # keys without quotes
  e06) good "$LISTED" | sed '1a\  # the tools whose results must not be kept' > $F ;;     # a comment with a hash
  e07) good "$LISTED" | sed 's/$/\r/' > $F ;;                                             # lines that end in CR LF
  e08) good '"retention": { "transient_tools": ["b\u0061sh"] },' > $F ;;                  # a letter written as an escape
  e12) good '"retention": { "transient_tools": [["bash"]] },' > $F ;;                     # a list inside the list
  e18) { good ""; printf '{ "retention": { "transient_tools": ["bash"] } }\n'; } > $F ;;  # a second object behind the first
  e19) good "$LISTED" | head -n -1 > $F ;;                                                # the last brace missing
  e20) good '"retention": { "transient_tools": ["bash"] },,' > $F ;;                      # two commas
  e21) printf '// "retention": { "transient_tools": ["bash"] }\n' > $F ;;                 # a comment alone
  e23) good '"retention": { "transient_tools": [true] },' > $F ;;                         # a yes where a name belongs
  e27) good '"transient_tools": ["bash"],' > $F ;;                                        # the list at the top of the file
  e28) good '"retention": { "transient_tools": ["bash", "\ud83d"] },' > $F ;;             # half of an emoji, as an escape
  e29) good '"retention": { "transient_tools": ["mcp\_\_github\_\_*", "bash"] },' > $F ;; # underscores escaped as Markdown shows them
  e30) good '"retention": { "transient_tools": ["bash"]; },' > $F ;;                      # a semicolon
  e31) good '"retention": { "transient_tools": ["bash"] }' | sed 's/^  "history_summarizer"/  ,"history_summarizer"/' > $F ;; # the comma at the start of the next line
  e32) good '"retention": { "transient_tools": ["bash" "read"] },' > $F ;;                # a comma missing inside the list
  w08d) good '"retention": { "transient_tools": ["bash"] }, "retention": { "transient_tools": ["read"] },' > $F ;; # two blocks, a list in each
  *) echo "unknown way $W"; exit 2 ;;
  esac ;;
esac
