//! What the daemon's log says of a panic. Its words can quote what the code works on, a user's text among it, as those of
//! a text that is cut in the middle of a character do.

use std::io::Write;
use std::panic::PanicHookInfo;

use tokio::task::JoinError;

/// Has the log name the place of a panic, and its words only where they are a literal of the source. It holds for every
/// thread and task of the process. `host_runtime::run` takes the hook that stands for the one of all panics that are not a
/// handler's, so this comes ahead of it.
pub fn keep_words_out_of_the_log() {
    std::panic::set_hook(Box::new(|info| {
        // The process can end with this panic, so the line does not wait in the log's queue.
        let _ = writeln!(
            std::io::stderr(),
            "{}",
            host_runtime::dated_line(&report(info))
        );
    }));
}

fn report(info: &PanicHookInfo<'_>) -> String {
    let place = info
        .location()
        .map_or_else(|| "a place unknown".to_owned(), ToString::to_string);
    // Words that were put together at run time are a `String`.
    match info.payload().downcast_ref::<&'static str>() {
        Some(words) => format!("daemon: panicked at {place}: {words}"),
        None => format!("daemon: panicked at {place} (words left out)"),
    }
}

/// How the work behind `error` ended, for a report. The error's own text quotes the words of a panic.
pub(crate) fn how_it_ended(error: &JoinError) -> &'static str {
    if error.is_panic() {
        "it panicked"
    } else {
        "it was cancelled"
    }
}
