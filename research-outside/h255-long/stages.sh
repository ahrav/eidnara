#!/bin/bash
# stages.sh LOG FROM TO: the median of each field of the daemon's pass-timing lines FROM..TO (by line number among those lines).
grep 'eidnara-pass-timing' "$1" | sed -n "$2,$3p" | tr ' ' '\n' | grep '=' | grep -v '^session=' | awk -F= '{n[$1]+=1; v[$1, n[$1]]=$2} END{for (k in n) { m=n[k]; for (i=1;i<=m;i++) a[i]=v[k,i]+0; asort(a, b, "@val_num_asc"); med=b[int((m+1)/2)]; delete a; delete b; printf "%s %.2f\n", k, med } }' | sort
