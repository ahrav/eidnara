//! What the daemon's log says of a panic. Its words can quote what the code works on, a user's text among it, as those of
//! a text that is cut in the middle of a character do.

use std::io::Write;
use std::panic::PanicHookInfo;

use tokio::task::JoinError;

/// Has the log name the place of a panic, and none of its words. It holds for every thread and task that starts behind it.
/// The hook of `host_runtime` for a handler's panic is put ahead of this one here too, and not once the threads run, since
/// the standard hook stands for a moment while one is exchanged for the other.
pub fn keep_words_out_of_the_log() {
    std::panic::set_hook(Box::new(|info| {
        // The process can end with this panic, so the line does not wait in the log's queue.
        let _ = writeln!(
            std::io::stderr(),
            "{}",
            host_runtime::dated_line(&report(info))
        );
    }));
    host_runtime::redact_handler_panics();
}

fn report(info: &PanicHookInfo<'_>) -> String {
    let place = info
        .location()
        .map_or_else(|| "a place unknown".to_owned(), ToString::to_string);
    // No type of the words tells whether they are the source's own: a `&'static str` can be made at run time too.
    format!("daemon: panicked at {place} (words left out)")
}

/// How the work behind `error` ended, for a report. The error's own text quotes the words of a panic.
pub(crate) fn how_it_ended(error: &JoinError) -> &'static str {
    if error.is_panic() {
        "it panicked"
    } else {
        "it was cancelled"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn a_cancelled_task_is_not_said_to_have_panicked() {
        let cancelled = tokio::spawn(std::future::pending::<()>());
        cancelled.abort();
        let panicked: tokio::task::JoinHandle<()> =
            tokio::spawn(async { std::panic::resume_unwind(Box::new(())) });
        assert_eq!(
            [cancelled.await, panicked.await].map(|ended| how_it_ended(&ended.unwrap_err())),
            ["it was cancelled", "it panicked"]
        );
    }
}
