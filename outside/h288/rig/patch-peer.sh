#!/bin/bash
# Seat h288's change to the scripted model: a person who asks the agent to use the memory tool gets that call.
# "Record this decision with the memory tool: <text>" -> eidnara_memory create; "Revise memory <id> to: <text>" -> revise.
f=/data/tsw/tmp/h288.RugW/rig/peer2.ts
n=$(grep -n 'const question = typed.split' $f | cut -d: -f1)
head -n $((n-1)) $f > $f.new
cat >> $f.new <<'TS'
    const plainTyped = typed.replace(/<[^>]*>/g, "").replace(/§\d+§/g, "").trim();
    const record = /Record this decision with the memory tool:\s*(.+)$/m.exec(plainTyped);
    if (record && tools.includes("eidnara_memory"))
        return { caller: "conversation", reply: { kind: "tool", name: "eidnara_memory", input: { action: "create", category: "ARCHITECTURE", content: (record[1] as string).trim() } } };
    const revise = /Revise memory (mem_[0-9a-f]{32}) to:\s*(.+)$/m.exec(plainTyped);
    if (revise && tools.includes("eidnara_memory"))
        return { caller: "conversation", reply: { kind: "tool", name: "eidnara_memory", input: { action: "revise", objectId: revise[1], category: "PROJECT_RULES", content: (revise[2] as string).trim() } } };
TS
tail -n +$n $f >> $f.new && mv $f.new $f
