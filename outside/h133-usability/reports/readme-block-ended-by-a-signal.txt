$ TMPDIR=<t> <the test binary of tests/suite.rs> &   # the README's block; 3 s later:
$ kill -TERM <the test's process>
(the test's process: gone)
$ du -sh <t>/*
61M	<t>/contract-160630
51M	<t>/portable-conformance-160630-999263856-0
$ ps -u "$(id -un)" -o pid,ppid,etime,rss,args | grep eidnara-host
 160770       1       00:03 147140 eidnara-host serve
$ XDG_DATA_HOME=<t>/contract-160630 <t>/portable-conformance-160630-999263856-0/build/build/payload/bin/eidnara-host status
{"schema":"eidnara.daemon/v1","command":"status","ok":true,"state":"running","reason":"healthy","remediation":
$ XDG_DATA_HOME=<t>/contract-160630 <t>/portable-conformance-160630-999263856-0/build/build/payload/bin/eidnara-host stop
{"schema":"eidnara.daemon/v1","command":"stop","ok":true,"state":"stopped","reason":"stopped","remediation":nu
$ … status
{"schema":"eidnara.daemon/v1","command":"status","ok":false,"state":"stopped","reason":"not_running","remediat
