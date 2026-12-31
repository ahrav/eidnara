#!/usr/bin/env bash
# Outside seat h462: the result table of the matrix, one row a state, made from the records under m/.
# Usage: table.sh > table.md
R=/home/tsw/research/outside/h462/m
declare -A WHAT=(
 [a00]="baseline: what the real setup left (user's opencode.jsonc: auto false, prune false)"
 [a01]="user's opencode.jsonc: compaction.auto true"
 [a02]="user's opencode.jsonc: no compaction key (OpenCode's default)"
 [a03]="user's opencode.jsonc: compaction.prune true"
 [a04]="proj/opencode.json: auto true"
 [g04]="a04 with proj/opencode.json committed in git"
 [a05]="proj/.opencode/opencode.jsonc: auto true"
 [a06]="proj/opencode.json: auto true; start below"
 [a07]="proj/opencode.json: prune true; start below"
 [a12]="proj/.opencode/opencode.json: auto true; start below"
 [a08]="OPENCODE_CONFIG file: auto true"
 [a09]="OPENCODE_CONFIG_CONTENT: auto true"
 [a10]="~/.opencode/opencode.json: auto true"
 [a11]="OPENCODE_CONFIG_DIR directory: auto true"
 [a16]="user's file auto true with OPENCODE_DISABLE_AUTOCOMPACT=1"
 [b01]="user's file lists @tarquinen/opencode-dcp"
 [b02]="user's file lists @tarquinen/opencode-dcp@latest"
 [b03]="user's file lists [@tarquinen/opencode-dcp, {}]"
 [b04]="user's file lists DCP 3.2.2 by file:// path"
 [b05]="a pruning plugin as ~/.config/opencode/plugins/dcp.ts"
 [b06]="proj/opencode.json lists DCP@latest; start below"
 [b07]="user's legacy config.json lists DCP@latest"
 [b08]="~/.opencode/opencode.json lists DCP@latest"
 [b09]="OPENCODE_CONFIG_CONTENT lists DCP@latest"
 [b10]="proj/opencode.json lists DCP@latest"
 [b11]="proj/.opencode/opencode.json lists DCP@latest; start below"
 [b12]="opencode plugin -g DCP@latest (user's opencode.jsonc and tui.jsonc)"
 [b13]="opencode plugin DCP@latest run in proj (proj/.opencode)"
 [b14]="opencode plugin DCP@latest run in proj/packages/app (proj/.opencode)"
 [c01]="user's file lists oh-my-opencode; no OMO file"
 [c02]="user's file lists oh-my-opencode@latest; no OMO file"
 [c05]="user's file lists oh-my-opencode; oh-my-opencode.json holds {}"
 [c03]="proj/opencode.json lists oh-my-opencode@latest; start below"
 [c04]="user's file lists oh-my-opencode by file:// path"
 [p01]="~/.opencode: auto true; proj/opencode.json: auto false"
 [p02]="~/.opencode: auto true; proj/.opencode: auto false"
 [p03]="proj/opencode.json: auto true; proj/packages/app/opencode.json: auto false; start below"
 [p04]="no checkout; proj/opencode.json: auto true; start below"
 [p05]="proj/.opencode: auto true; proj/opencode.json: auto false"
 [p06]="user's file: auto true; ~/.opencode: auto false"
 [p07]="proj/opencode.json: auto true; proj/opencode.jsonc: auto false"
 [p08]="~/.opencode: auto true; OPENCODE_CONFIG_DIR: auto false"
 [p09]="~/.opencode: auto false; OPENCODE_CONFIG_DIR: auto true"
 [p10]="~/.opencode: auto true; OPENCODE_DISABLE_PROJECT_CONFIG=1"
 [p11]="proj/opencode.json: auto true; start below; OPENCODE_DISABLE_PROJECT_CONFIG=1"
)
doc() { # the verdict of one doctor record
  local f=$1 out=""
  grep -q 'No conflicts detected' "$f" && out="pass"
  grep -q 'Conflict: OpenCode auto-compaction' "$f" && out="${out:+$out, }auto"
  grep -q 'Conflict: OpenCode prune' "$f" && out="${out:+$out, }prune"
  grep -q 'Conflict: opencode-dcp' "$f" && out="${out:+$out, }DCP"
  grep -q 'Conflict: oh-my-opencode' "$f" && out="${out:+$out, }OMO x$(grep -c 'Conflict: oh-my-opencode' "$f")"
  grep -q 'Not repairable by a config file edit' "$f" && out="$out (source named)"
  echo "${out:-?}"
}
oc() { # what opencode debug config showed, and the plugin's word
  local f=$1 c p d
  grep -q '^not run' "$f" && { echo "not run | not run"; return; }
  c=$(grep '^effective compaction' "$f" | sed 's/.*"compaction": *//; s/[{}" ]//g; s/auto://; s/prune://; s/true/T/g; s/false/F/g')
  case "$(grep '^effective compaction' "$f")" in *auto*prune*) c="auto ${c%,*}, prune ${c#*,}";; *auto*) c="auto $c";; *prune*) c="prune $c";; *) c="no key";; esac
  grep '^plugin origins' "$f" | grep -q -E 'opencode-dcp|plugins/dcp' && d=", DCP loads" || d=""
  grep -q 'disabled due to conflicts' "$f" && p="off" || p="on"
  echo "$c$d | $p"
}
echo "| state | what stands where | doctor | in effect, plugin | doctor --force wrote | doctor behind it | in effect, plugin behind it |"
echo "|---|---|---|---|---|---|---|"
for id in a00 a01 a02 a03 a04 g04 a05 a08 a11 a09 a16 a06 a07 a12 a10 b01 b02 b03 b12 b10 b13 b09 b07 b04 b05 b06 b11 b14 b08 c01 c02 c05 c04 c03 p01 p02 p03 p04 p05 p06 p07 p08 p09 p10 p11; do
  d=$R/$id; [ -d "$d" ] || continue
  w=$(grep '^>' "$d/written.diff" | cut -c21- | sed 's|h/.config/opencode/|~/.config/opencode/|; s|h/.opencode/|~/.opencode/|' | tr '\n' ' '); [ -z "$w" ] && w="nothing"
  f=$(grep -E 'Fixed: ' "$d/doctor2-force.txt" | sed 's/.*Fixed: //' | tr '\n' ';' | sed 's/;$//'); [ -n "$f" ] && w="$w(\"$f\")"
  grep -q 'Still unresolved' "$d/doctor2-force.txt" && w="$w; \"Still unresolved\" x$(grep -c 'Still unresolved' "$d/doctor2-force.txt")"
  echo "| $id | ${WHAT[$id]} | $(doc "$d/doctor1.txt") | $(oc "$d/oc1.txt" | sed 's/ | /, /') | $w | $(doc "$d/doctor3.txt") | $(oc "$d/oc2.txt" | sed 's/ | /, /') |"
done
