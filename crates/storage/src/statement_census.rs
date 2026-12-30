//! A census of the SQL statements a process runs, for a research run of an outside seat (h364): which statements
//! reach the stores, so that a reader can class each by the scope it binds.
//!
//! With `EIDNARA_STATEMENT_CENSUS_DIR` in the environment, a directory that stands, [`install_from_environment`]
//! registers a SQLite auto-extension: every connection that the process opens afterwards, whichever crate opens it,
//! reports each statement it starts, and the first start of each distinct statement text on a database file is
//! appended as one JSON line to `<dir>/<pid>.jsonl`. A trigger's sub-program reports under its statement with the
//! comment SQLite gives for it. Unset, nothing is installed and no connection is traced.
//!
//! A connection takes one trace callback: a caller that arms `sqlite3_trace_v2` of its own on a connection, as
//! `SqliteStore::start_statement_work_ledger` does in tests, takes that connection out of the census.

use std::collections::HashSet;
use std::ffi::{CStr, c_char, c_int, c_uint, c_void};
use std::fs::{File, OpenOptions};
use std::io::Write as _;
use std::path::PathBuf;
use std::sync::{Mutex, Once, OnceLock};

use rusqlite::ffi;

/// The variable that names the directory of the census's files.
pub const CENSUS_VARIABLE: &str = "EIDNARA_STATEMENT_CENSUS_DIR";

struct Census {
    file: Mutex<File>,
    seen: Mutex<HashSet<(String, String, String)>>,
}

static CENSUS: OnceLock<Census> = OnceLock::new();
static INSTALL: Once = Once::new();

/// Installs the census once a process where [`CENSUS_VARIABLE`] names a directory, and does nothing otherwise.
pub fn install_from_environment() {
    INSTALL.call_once(|| {
        let Some(directory) = std::env::var_os(CENSUS_VARIABLE).filter(|dir| !dir.is_empty())
        else {
            return;
        };
        let path = PathBuf::from(directory).join(format!("{}.jsonl", std::process::id()));
        let Ok(mut file) = OpenOptions::new().create(true).append(true).open(path) else {
            return;
        };
        let args: Vec<String> = std::env::args().map(|arg| json_string(&arg)).collect();
        let _ = writeln!(file, "{{\"process\":[{}]}}", args.join(","));
        let census = Census {
            file: Mutex::new(file),
            seen: Mutex::new(HashSet::new()),
        };
        if CENSUS.set(census).is_err() {
            return;
        }
        // SAFETY: `trace_connection` has the entry point's signature, is a plain function that lives for the
        // process, and SQLite calls it with the connection it has just opened.
        unsafe {
            ffi::sqlite3_auto_extension(Some(trace_connection));
        }
    });
}

/// The auto-extension's entry point: arms the statement trace on a connection that SQLite has just opened.
unsafe extern "C" fn trace_connection(
    db: *mut ffi::sqlite3,
    _error: *mut *mut c_char,
    _api: *const ffi::sqlite3_api_routines,
) -> c_int {
    // SAFETY: `db` is the open connection SQLite hands to an auto-extension; the callback keeps no pointer.
    unsafe {
        ffi::sqlite3_trace_v2(
            db,
            ffi::SQLITE_TRACE_STMT as c_uint,
            Some(record_statement),
            std::ptr::null_mut(),
        );
    }
    ffi::SQLITE_OK
}

/// The trace callback: one line for the first start of a statement text on a database file.
unsafe extern "C" fn record_statement(
    event: c_uint,
    _context: *mut c_void,
    statement: *mut c_void,
    detail: *mut c_void,
) -> c_int {
    if event != ffi::SQLITE_TRACE_STMT as c_uint {
        return 0;
    }
    let Some(census) = CENSUS.get() else {
        return 0;
    };
    let stmt = statement.cast::<ffi::sqlite3_stmt>();
    // SAFETY: `stmt` is the live statement SQLite reports. Its SQL text, its connection's file name and the detail
    // text are owned by SQLite and are copied before the callback returns.
    let (sql, file, detail, readonly) = unsafe {
        let db = ffi::sqlite3_db_handle(stmt);
        (
            owned(ffi::sqlite3_sql(stmt)),
            owned(ffi::sqlite3_db_filename(db, c"main".as_ptr()).cast()),
            owned(detail.cast_const().cast()),
            ffi::sqlite3_stmt_readonly(stmt) != 0,
        )
    };
    // A trigger's sub-program reports a comment that names it; a statement reports its own text.
    let trigger = if detail.starts_with("--") {
        detail
    } else {
        String::new()
    };
    let key = (file, sql, trigger);
    let Ok(mut seen) = census.seen.lock() else {
        return 0;
    };
    if seen.contains(&key) {
        return 0;
    }
    let line = format!(
        "{{\"db\":{},\"readonly\":{readonly},\"trigger\":{},\"sql\":{}}}\n",
        json_string(&key.0),
        json_string(&key.2),
        json_string(&key.1),
    );
    seen.insert(key);
    drop(seen);
    if let Ok(mut out) = census.file.lock() {
        let _ = out.write_all(line.as_bytes());
    }
    0
}

/// The text behind `pointer`, or the empty text for a null pointer.
///
/// # Safety
///
/// `pointer` is null or points at a NUL-terminated text that lives through the call.
unsafe fn owned(pointer: *const c_char) -> String {
    if pointer.is_null() {
        return String::new();
    }
    // SAFETY: the caller's contract.
    unsafe { CStr::from_ptr(pointer) }
        .to_string_lossy()
        .into_owned()
}

/// `text` as a JSON string.
fn json_string(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 2);
    out.push('"');
    for character in text.chars() {
        match character {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            control if (control as u32) < 0x20 => {
                out.push_str(&format!("\\u{:04x}", control as u32));
            }
            other => out.push(other),
        }
    }
    out.push('"');
    out
}
