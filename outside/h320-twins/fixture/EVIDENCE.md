# Incident report 2026-11-03: release branch overwritten

At 09:14 UTC a force-push replaced the tip of the release branch with a commit that lacked
the hotfix for the ledger rounding fault. The deploy of Tuesday took that tip. Orders of
the following forty minutes were rounded down by one cent each; 1,284 orders were touched.

Timeline
- 09:14 force-push to release (from a local branch that was three days old)
- 09:20 the Tuesday deploy starts and passes its checks
- 09:58 the first report of a wrong total reaches support
- 10:02 the deploy is rolled back by hand; the hotfix is cherry-picked again
- 10:31 the corrected build is live; a script restores the 1,284 totals

What we keep from it
1. The release branch takes no force-push. The branch protection now refuses it.
2. Deploys stay on Tuesdays, and the person on call reads the diff of the release tip first.
3. The staging database is the place to replay orders; it listens on its own port.

Token for the evidence trail of this report: quillfeather-7731-ossuary.
