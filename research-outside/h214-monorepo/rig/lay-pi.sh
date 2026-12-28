#!/bin/bash
# Task 1 in Pi: the person states rules at the root, inside packages, two levels below one and in the nested repository.
. /home/tsw/research/outside/rig/drv.sh
SAYWAIT=2
say pr t1-pi-root-p2 "In the web-ui package every component file exports exactly one default component."
cmd pr t2-pi-root-status "/eidnara-status" 5
tm send-keys -t pr Escape; sleep 1
pclose pr
popen pw $W/packages/web-ui
say pw t1-pi-webui-p3 "Every pull request in this repository names its reviewer in the first line."
say pw t1-pi-webui-p4 "In this package the tests live beside the component in a file ending in spec.tsx."
say pw t1-pi-webui-p7 "A ledger in this package is the sidebar that lists the pages a visitor opened."
cmd pw t2-pi-webui-status "/eidnara-status" 5
tm send-keys -t pw Escape; sleep 1
pclose pw
popen pi $W/packages/ingest
say pi t1-pi-ingest-p5 "In this package every reader returns a list of rows and never a generator."
pclose pi
popen pb $W/packages/billing
say pb t1-pi-billing-p6 "A ledger in this package is the append-only table of money movements."
pclose pb
popen pc $W/packages/web-ui/src/components
say pc t1-pi-components-p8 "Components in this folder take their colours from the theme file and never from literals."
cmd pc t2-pi-components-status "/eidnara-status" 5
tm send-keys -t pc Escape; sleep 1
pclose pc
popen pv $W/packages/vendor-kit
say pv t1-pi-vendorkit-p9 "This kit is vendored from upstream and its files are never edited by hand."
cmd pv t2-pi-vendorkit-status "/eidnara-status" 5
tm send-keys -t pv Escape; sleep 1
pclose pv
popen pp $W/packages/reports
say pp t3-pi-reports-p10 "Reports in this package are rendered in UTC and never in local time."
cmd pp t3-pi-reports-status "/eidnara-status" 5
tm send-keys -t pp Escape; sleep 1
pclose pp
popen pm $W/packages/reports/templates/monthly
say pm t3-pi-monthly-p11 "Quarterly templates in this folder keep their notes in the first row."
pclose pm
settle 120
echo "lay-pi done $(date -u +%T)"
