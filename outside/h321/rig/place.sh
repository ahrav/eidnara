#!/bin/bash
# Seat h321: one place for a link, one person. bash place.sh <person> <place>
# The person's state behind the day is put back, the directory of the place is moved to "the other disk" ($S/d2/<person>, mode 0700)
# and a link is left where it stood; then the acts (lacts.ts), then what stands on each side of the link.
S=/data/tsw/tmp/h321.B1pic7
p=$1; place=$2
bash /home/tsw/research/outside/rig/restore.sh "$p" || exit 7
source /home/tsw/research/outside/rig/env.sh "$p" || exit 9
D=$S/d2/$p
out=$S/out/place-$p-$place.txt
mv_link() { mv "$1" "$2" && ln -s "$2" "$1" && echo "moved $1 to $2 and left the link: $(ls -ld "$1" | cut -d' ' -f9-)"; }
{
echo "== place $place, person $p, $(date -u +%T)"
case "$place" in
  none) echo "no link: the control" ;;
  datahome) mv_link "$HOME/.local/share" "$D/share" ;;
  datahome775) chmod 775 "$HOME/.local"; mv_link "$HOME/.local/share" "$D/share"; ls -ld "$HOME/.local" ;;
  eidnara) mv_link "$HOME/.local/share/eidnara" "$D/eidnara" ;;
  context) mv_link "$HOME/.local/share/eidnara/context" "$D/context" ;;
  kernel) mv_link "$HOME/.local/share/eidnara/context/kernel" "$D/kernel" ;;
  leases) mv_link "$HOME/.local/share/eidnara/context/kernel/leases" "$D/leases" ;;
  openedpi) mv_link "$HOME/.local/share/eidnara/context/opened-pi" "$D/opened-pi" ;;
  artifacts) mv_link "$HOME/.local/share/eidnara/context/kernel/artifacts" "$D/artifacts" ;;
  run) mkdir -p -m 700 "$HOME/.local/share/eidnara/run"; mv_link "$HOME/.local/share/eidnara/run" "$D/run" ;;
  coordination) mv_link "$HOME/.local/share/.eidnara-coordination" "$D/coordination" ;;
  tmp) mv_link "$S/t/$p" "$D/tmp" ;;
  project) mv_link "$HOME/work/shop" "$D/shop" ;;
  install) mv_link "$HOME/eidnara-install" "$D/eidnara-install" ;;
  home) mv "$S/$p" "$D/home" && ln -s "$D/home" "$S/$p" && echo "moved $S/$p to $D/home and left the link: $(ls -ld "$S/$p" | cut -d' ' -f9-)" ;;
  *) echo "no such place"; exit 6 ;;
esac
} > "$out" 2>&1
cat "$out"
cd /home/tsw/research/outside/rig && timeout 1500 bun lacts.ts "$p" "$place" > "$S/out/acts-run-$p-$place.log" 2>&1
tail -n 1 "$S/out/acts-run-$p-$place.log"
{
echo "== behind the acts, $(date -u +%T): what stands at each place (type, name, link's target)"
for f in "$S/$p" "$HOME/.local" "$HOME/.local/share" "$HOME/.local/share/eidnara" "$HOME/.local/share/.eidnara-coordination" "$HOME/.local/share/eidnara/context" "$HOME/.local/share/eidnara/context/kernel" "$HOME/.local/share/eidnara/context/kernel/artifacts" "$HOME/.local/share/eidnara/run" "$S/t/$p" "$HOME/work/shop" "$HOME/eidnara-install" "$HOME/context-copy"; do
  if [ -L "$f" ]; then echo "LINK $f -> $(readlink "$f")"; elif [ -d "$f" ]; then echo "DIR  $f ($(find "$f" -xdev -type f 2>/dev/null | wc -l) files, links not followed)"; else echo "NONE $f"; fi
done
echo "== the other disk $D"
find "$D" -maxdepth 2 -printf '%y %p\n' 2>/dev/null | sort | head -n 60
echo "== store files by place (bytes): store.db and kernel.sqlite as each spelling reaches them"
for f in "$HOME/.local/share/eidnara/context/store.db" "$HOME/.local/share/eidnara/context/kernel/kernel.sqlite"; do ls -laL "$f" 2>&1 | cut -c1-200; done
find "$D" -name 'store.db' -o -name 'kernel.sqlite' 2>/dev/null | while read -r f; do ls -la "$f" | cut -c1-200; done
} >> "$out" 2>&1
echo "PLACE-DONE $p $place $(date -u +%T)"
