#!/bin/sh
# Outside seat h432: the shares that the finding quotes, from the rows of table A or C.
# usage: sh derive.sh table-a-run1.txt
# input_bytes: system and prompt of all works. read_system: the system prompt of every work but the first, which is
# what a cache reads of the tip's works. read_without_marks: that and what each prompt shares with the prompt before
# it from its first byte (the most a cache that needs no marks can read). read_at_marks: the system prompt and what
# a cache reads at the places the work names (prompt_cuts, prompt_marks); 0 marks for the tip's order.
awk -F'|' 'NR==1 { print "order|seeded|stay|text_scale|calls|input_bytes|read_system|read_without_marks|read_at_marks|share_without_marks|share_at_marks"; next }
{ calls=$8; sys=$9; input=sys+$10; sysread=sys*(calls-1)/calls;
  printf "%s|%s|%s|%s|%d|%d|%d|%d|%d|%.1f|%.1f\n", $3,$4,$5,$7,calls,input,sysread,sysread+$13,sysread+$18,100*(sysread+$13)/input,100*(sysread+$18)/input }' "$1"
