// patch-proto3.ts: seat h227's third prototype: the lifecycle owner gives the message-index cleanup its caller.
import { readFileSync, writeFileSync } from "node:fs";
const root = "/data/tsw/checkout/";
const edit = (path: string, from: string, to: string) => {
    const text = readFileSync(root + path, "utf8");
    if (!text.includes(from)) throw new Error(`no anchor in ${path}: ${from.slice(0, 60)}`);
    writeFileSync(root + path, text.replace(from, to));
};
const owner = "crates/daemon/src/search_lifecycle_owner.rs";
edit(
    owner,
    `    /// Where the canonical-claim source runner stands; a restart begins its bootstrap again.
    claims: Mutex<ClaimProgress>,`,
    `    /// Where the canonical-claim source runner stands; a restart begins its bootstrap again.
    claims: Mutex<ClaimProgress>,
    /// Where the message-index cleanup resumes in the selected family (a prototype of outside seat h227).
    cleanup_cursor: Mutex<Option<String>>,`,
);
edit(
    owner,
    `            claims: Mutex::new(ClaimProgress::default()),
            claims_paused: Arc::default(),`,
    `            claims: Mutex::new(ClaimProgress::default()),
            cleanup_cursor: Mutex::new(None),
            claims_paused: Arc::default(),`,
);
edit(
    owner,
    `                .is_some_and(|acknowledged| acknowledged >= local)
        {
            return Ok(None);
        }`,
    `                .is_some_and(|acknowledged| acknowledged >= local)
        {
            self.clean_messages(selection, identity, local, budget);
            return Ok(None);
        }`,
);
edit(
    owner,
    `    /// Keeps one supervisor maintaining the selected family for the current tenant.`,
    `    /// A prototype of outside seat h227: one bounded slice of the message-index cleanup on the selected family, run
    /// where the family stands at the Kernel's tip and the consumer has acknowledged it. It takes the occurrences of
    /// ended \`messages\` captures with their vectors and their payload rows, which hold the captures' text and which
    /// no other caller removes short of a rebuild. The gate decides as for every hook; a refusal, a quarantine or a
    /// failed pin leaves the family as it is, and the next slice begins where this one stopped.
    fn clean_messages(
        &self,
        selection: &SearchSelection,
        identity: &ProjectionIdentity,
        acknowledged: i64,
        budget: &EvalBudget,
    ) {
        let Ok(reader) = selection.pin(&self.kernel, self.admission.gate(), budget) else {
            return;
        };
        let mut cursor = self.cleanup_cursor.lock().unwrap_or_else(|p| p.into_inner());
        let bounds = crate::message_cleanup::CleanupBounds {
            page_rows: NonZeroUsize::new(64).expect("nonzero"),
            max_pages: NonZeroUsize::new(4).expect("nonzero"),
            max_reclaimed: NonZeroUsize::new(256).expect("nonzero"),
        };
        let mut cleanup = crate::message_cleanup::MessageCleanup::new(
            reader.projection(),
            identity.kernel_incarnation_id.clone(),
            acknowledged,
        )
        .resuming(cursor.take());
        if let Ok(report) = cleanup.run_slice(self.admission.gate(), bounds, budget) {
            *cursor = report.cursor;
        }
    }

    /// Keeps one supervisor maintaining the selected family for the current tenant.`,
);
// The seat's test waits for the slice behind the catch-up: the cleanup runs in the slice that finds the family level.
edit(
    "crates/daemon/tests/workspace_lifecycle/evidence.rs",
    `    let mut families = databases(root);
    families.retain(|database| database.starts_with(FAMILIES));
    assert_eq!(cells(root, families, &ended), []);`,
    `    let held = || {
        let mut families = databases(root);
        families.retain(|database| database.starts_with(FAMILIES));
        cells(root, families, &ended)
    };
    // The slice that finds the family level comes within the owner's idle interval; 30 s cover several.
    let deadline = Instant::now() + Duration::from_secs(30);
    while !held().is_empty() && Instant::now() < deadline {
        tokio::time::sleep(Duration::from_millis(250)).await;
    }
    assert_eq!(held(), []);`,
);
