#!/usr/bin/env bash
# seat h515 (after the seats h454 and h458): mkmanifest.sh <tree>: a payload manifest in the pinned build's shape for the release build under $S/<tree>/build, and its digest
S=/data/tsw/tmp/h515.PBlvGe; d="$S/$1/build"; b="$d/payload/bin/eidnara-host"
jq -c -n -S --arg sha "$(sha256sum < "$b" | cut -c1-64)" --argjson size "$(stat -c %s "$b")" --arg lock "$("$b" input-lock-digest)" --arg contract "237efe2a543330c8160a2c6b79bca4b9b17e949c6350adf20c7e24a2f53e91ea" \
  '{files:[{mode:"755",path:"payload/bin/eidnara-host",sha256:$sha,size:$size,type:"file"}],launcher:"payload/bin/eidnara-host",local_embeddings:"certified_cpu",mode:"production",package:{name:"@eidnara/host-linux-x64-gnu",target:"linux-x64-gnu",version:"0.1.0"},platform_floor:{glibc_min:"2.28",kernel_min:"4.18",procfs_self_fd_exec:true},production_inputs_lock_sha256:$lock,release:{id:"eidnara-host-release",version:"0.1.0"},release_contract_sha256:$contract,schema:"eidnara.payload-manifest/v1"}' > "$d/payload-manifest.json"
head -c -1 "$d/payload-manifest.json" | sha256sum | cut -c1-64 > "$S/$1/digest"; echo "$1: binary $(sha256sum < "$b" | cut -c1-16) manifest digest $(cut -c1-16 "$S/$1/digest")"
