#!/bin/bash
# A stand-in for `eidnara-host gateway`, for the outside seat h506: it reads request lines and answers each as its
# mode says, so that a client's words for a rejected or ignored answer can be read. Usage: standin.sh <mode>.
# The modes name the one line that is wrong; every other line is answered as a gateway of release 1 would.
mode=$1
bound() { printf '{"request_id":"%s","version":%s,"handle":"h-standin","capabilities":[{"source":"memory","operations":["find","read"]}],"scope":{"workspace":"ws-1","principal":"reference-client"}}\n' "$1" "$2"; }
found() { printf '{"request_id":"%s","results":[{"source":"memory","key":"k-1","revision":1,"label":"inferred"}],"sources":[{"source":"memory","outcome":"complete","freshness":"%s"}]}\n' "$1" "$2"; }
report() { printf '{"request_id":"%s","results":[],"sources":[{"source":"memory","outcome":"%s"}]}\n' "$1" "$2"; }
content() { printf '{"request_id":"%s","outcome":"content","revision":%s,"content":{"category":"FACT","summary":"the harbor opens at six","rationale":""},"provenance":{"source_kind":"assistant","lineage":"eidnara_memory","label":"inferred"%s}}\n' "$1" "$2" "${3-,\"scope\":\"workspace\"}"; }
log() { printf '{"event":"answered","request_id":"%s","outcome":"%s","duration_us":100,"wait_us":0}\n' "$1" "$2" >&2; }
if [ "$mode" = exit-3 ]; then
  echo 'eidnara-host: gateway: the stand-in cannot serve' >&2
  exit 3
fi
while IFS= read -r line; do
  id=$(printf '%s' "$line" | jq -r '.[] | .request_id')
  op=$(printf '%s' "$line" | jq -r 'keys[0]')
  case "$op" in
    bind)
      case "$mode" in
        bind-unoffered) bound "$id" 2; log "$id" bound ;;
        bind-other-id) bound "not-$id" 1; log "not-$id" bound ;;
        bind-no-line) : ;;
        bind-not-json) echo 'this is no JSON line'; log "$id" bound ;;
        bind-unsupported) printf '{"request_id":"%s","refusal":"unsupported_version","versions":[7]}\n' "$id"; log "$id" unsupported_version ;;
        bind-unreachable) printf '{"request_id":"%s","refusal":"daemon_unreachable"}\n' "$id"; printf '{"event":"answered","request_id":"%s","outcome":"daemon_unreachable","duration_us":100,"wait_us":0,"cause":"discovery_failed"}\n' "$id" >&2 ;;
        *) bound "$id" 1; log "$id" bound ;;
      esac ;;
    find)
      case "$mode" in
        find-other-id) found "not-$id" current; log "not-$id" complete ;;
        find-two-results) printf '{"request_id":"%s","results":[{"source":"memory","key":"k-1","revision":1,"label":"inferred"},{"source":"memory","key":"k-2","revision":1,"label":"inferred"}],"sources":[{"source":"memory","outcome":"complete","freshness":"current"}]}\n' "$id"; log "$id" complete ;;
        find-other-source) printf '{"request_id":"%s","results":[],"sources":[{"source":"notes","outcome":"complete","freshness":"current"}]}\n' "$id"; log "$id" complete ;;
        find-not-json) echo '{"request_id":'; log "$id" complete ;;
        find-late) sleep 6; found "$id" current; log "$id" complete ;;
        find-unavailable) report "$id" unavailable; log "$id" unavailable ;;
        find-denied) report "$id" denied; log "$id" denied ;;
        find-key-over-bound) printf '{"request_id":"%s","results":[{"source":"memory","key":"%s","revision":1,"label":"inferred"}],"sources":[{"source":"memory","outcome":"complete","freshness":"current"}]}\n' "$id" "$(printf 'k%.0s' $(seq 513))"; log "$id" complete ;;
        find-no-match) printf '{"request_id":"%s","results":[],"sources":[{"source":"memory","outcome":"complete","freshness":"current"}]}\n' "$id"; log "$id" complete ;;
        find-partial) printf '{"request_id":"%s","results":[],"sources":[{"source":"memory","outcome":"partial","gap":"deadline","freshness":"current"}]}\n' "$id"; log "$id" partial ;;
        find-stale) found "$id" stale; log "$id" complete ;;
        find-exit) exit 1 ;;
        *) found "$id" current; log "$id" complete ;;
      esac ;;
    read)
      case "$mode" in
        read-no-scope) content "$id" 1 ""; log "$id" content ;;
        read-revision-over-bound) printf '{"request_id":"%s","outcome":"changed","key":"k-1","revision":9007199254740992}\n' "$id"; log "$id" changed ;;
        read-other-id) content "not-$id" 1; log "not-$id" content ;;
        read-other-revision) content "$id" 2; log "$id" content ;;
        read-late) sleep 6; content "$id" 1; log "$id" content ;;
        read-missing) printf '{"request_id":"%s","outcome":"missing"}\n' "$id"; log "$id" missing ;;
        read-unavailable) printf '{"request_id":"%s","outcome":"unavailable"}\n' "$id"; log "$id" unavailable ;;
        read-denied) printf '{"request_id":"%s","outcome":"denied"}\n' "$id"; log "$id" denied ;;
        *) content "$id" 1; log "$id" content ;;
      esac ;;
  esac
done
echo '{"event":"input_ended"}' >&2
