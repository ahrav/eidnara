#!/usr/bin/env bash
# Three planted defects in the prototype, each run against the prototype's daemon tests. Outside seat h545.
cd /data/tsw/checkout || exit 1
f=crates/daemon/src/memory_capture/native.rs
log=$1
run() { # <name> <sed expression>
  git checkout -- "$f"
  sed -i "$2" "$f"
  if git diff --quiet -- "$f"; then echo "== $1: the edit changed nothing" >> "$log"; return; fi
  echo "== $1: $(git diff --stat -- "$f" | tail -1)" >> "$log"
  git diff -- "$f" | grep '^[+-][^+-]' >> "$log"
  cargo test --locked -p daemon --lib outside_h545 2>&1 | grep -E "^test |test result|panicked|assertion|left:|right:" | cut -c1-260 >> "$log"
  git checkout -- "$f"
}
: > "$log"
run "M1, a source that does not fit alone is kept in the piece's window" 's|                if render_capture_prompt_with_existing(&alone, &\[\])?.len() <= bound {|                if render_capture_prompt_with_existing(\&alone, \&[])?.len() <= usize::MAX {|'
run "M2, the room is not read into the bound" 's|            (room.saturating_sub(system.len())).min(MAX_NATIVE_PROMPT_BYTES)|            room.max(MAX_NATIVE_PROMPT_BYTES)|'
run "M3, a room of 0 is taken" 's|            Some(room) => match room.as_u64().filter(\|room\| \*room > 0) {|            Some(room) => match room.as_u64() {|'
run "M4, the sources of a piece fill the room and leave the stored rows none of it" "s#                    > bound / 2#                    > bound#"
git checkout -- "$f"
echo "== the tree behind the three: $(git status --short | wc -l) changed files" >> "$log"
