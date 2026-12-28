#!/bin/bash
# Task 1 in OpenCode: the person states rules at the root, inside packages, two levels below one and in the nested repository.
. /home/tsw/research/outside/rig/drv.sh
SAYWAIT=2
oclose or
oopen ow $W/packages/web-ui
say ow t1-oc-webui-o3 "Every release tag in this repository is signed by the person who cut it."
say ow t1-oc-webui-o4 "In this package the stories live in a folder named stories under src."
say ow t1-oc-webui-o7 "A docket in this package is the drawer that shows a visitor's saved filters."
ocmd ow t2-oc-webui-status "/eidnara-status" 5
tm send-keys -t ow Escape; sleep 1
oclose ow
oopen oi $W/packages/ingest
say oi t1-oc-ingest-o5 "In this package every parser raises a ParseFault and never returns None."
oclose oi
oopen ob $W/packages/billing
say ob t1-oc-billing-o6 "A docket in this package is the queue of invoices that wait for a tax check."
oclose ob
oopen oc $W/packages/web-ui/src/components
say oc t1-oc-components-o8 "Widgets in this folder read their spacing from the scale file and never from pixels."
ocmd oc t2-oc-components-status "/eidnara-status" 5
tm send-keys -t oc Escape; sleep 1
oclose oc
oopen ov $W/packages/vendor-kit
say ov t1-oc-vendorkit-o9 "This kit follows upstream's formatter settings and never the outer repository's."
ocmd ov t2-oc-vendorkit-status "/eidnara-status" 5
tm send-keys -t ov Escape; sleep 1
oclose ov
oopen op $W/packages/reports
say op t3-oc-reports-o10 "Charts in this package use the house palette and never the library default."
ocmd op t3-oc-reports-status "/eidnara-status" 5
tm send-keys -t op Escape; sleep 1
oclose op
oopen om $W/packages/reports/templates/monthly
say om t3-oc-monthly-o11 "Monthly templates in this folder keep their totals in the last row."
ocmd om t3-oc-monthly-status "/eidnara-status" 5
tm send-keys -t om Escape; sleep 1
oclose om
settle 120
echo "lay-oc done $(date -u +%T)"
