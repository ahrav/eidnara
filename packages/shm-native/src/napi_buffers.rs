use std::cell::Cell;
use std::ffi::c_void;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

use napi::{Env, Error, JsValue, Result, Status, Unknown, sys};

static LEAK_DIAGNOSTICS: AtomicU64 = AtomicU64::new(0);
static ACTIVE_EXTERNAL_REFS: AtomicU64 = AtomicU64::new(0);
/// Borrowed external views whose finalizer has run, process-wide.
static FINALIZED_VIEWS: AtomicU64 = AtomicU64::new(0);

thread_local! {
    static FAIL_EXTERNAL_VIEW_AFTER: Cell<u32> = const { Cell::new(0) };
    static FAIL_DETACH_AFTER: Cell<u32> = const { Cell::new(0) };
    static FAIL_DELETE_AFTER: Cell<u32> = const { Cell::new(0) };
    static FAIL_REFERENCE_AFTER: Cell<u32> = const { Cell::new(0) };
}

/// Counts a failpoint down: `0` is disarmed, `1` fires now and disarms, `n` fires on the
/// `n`th call from now.
pub(crate) fn failpoint_fires(counter: &'static std::thread::LocalKey<Cell<u32>>) -> bool {
    counter.with(|remaining| match remaining.get() {
        0 => false,
        1 => {
            remaining.set(0);
            true
        }
        count => {
            remaining.set(count - 1);
            false
        }
    })
}

pub(crate) struct ExternalRef {
    reference: sys::napi_ref,
    released: Arc<AtomicBool>,
}

struct FinalizerState {
    released: Arc<AtomicBool>,
}

struct OwnedProbe(Box<[u8]>);

unsafe extern "C" fn finalize_borrowed(_env: sys::napi_env, _data: *mut c_void, hint: *mut c_void) {
    // SAFETY: create_external_view allocates exactly one FinalizerState hint.
    let state = unsafe { Box::from_raw(hint.cast::<FinalizerState>()) };
    FINALIZED_VIEWS.fetch_add(1, Ordering::Relaxed);
    if !state.released.load(Ordering::Acquire) {
        LEAK_DIAGNOSTICS.fetch_add(1, Ordering::Relaxed);
    }
}

unsafe extern "C" fn finalize_owned(_env: sys::napi_env, _data: *mut c_void, hint: *mut c_void) {
    // SAFETY: create_owned_probe allocates exactly one OwnedProbe hint.
    drop(unsafe { Box::from_raw(hint.cast::<OwnedProbe>()) });
}

/// Detaches `arraybuffer` and records it as released. A runtime may run the external
/// finalizer inside `napi_detach_arraybuffer` itself (Bun does), so `released` is set before
/// the call and cleared again if the call fails; a finalizer that runs at any point after a
/// successful detach reads it set.
fn detach_marking_released(
    env: &Env,
    arraybuffer: sys::napi_value,
    released: &AtomicBool,
) -> Result<()> {
    released.store(true, Ordering::Release);
    // SAFETY: arraybuffer is a live external ArrayBuffer in env.
    let detached = check(
        unsafe { sys::napi_detach_arraybuffer(env.raw(), arraybuffer) },
        "ArrayBuffer detachment failed",
    );
    if detached.is_err() {
        released.store(false, Ordering::Release);
    }
    detached
}

/// On typed-array or reference creation failure, `abandon_arraybuffer` attempts to detach the
/// external ArrayBuffer; `finalize_borrowed` increments `LEAK_DIAGNOSTICS` only if that
/// detachment failed.
fn abandon_arraybuffer(env: &Env, arraybuffer: sys::napi_value, released: &Arc<AtomicBool>) {
    let _ = detach_marking_released(env, arraybuffer, released);
}

fn check(status: sys::napi_status, message: &'static str) -> Result<()> {
    if status == sys::Status::napi_ok {
        Ok(())
    } else if status == sys::Status::napi_no_external_buffers_allowed {
        Err(Error::new(
            Status::GenericFailure,
            "external ArrayBuffer unavailable",
        ))
    } else {
        Err(Error::new(Status::GenericFailure, message))
    }
}

pub(crate) fn create_external_view<'env>(
    env: &'env Env,
    data: *mut u8,
    len: usize,
) -> Result<(Unknown<'env>, ExternalRef)> {
    if failpoint_fires(&FAIL_EXTERNAL_VIEW_AFTER) {
        return Err(Error::new(
            Status::GenericFailure,
            "external view creation failpoint",
        ));
    }
    let released = Arc::new(AtomicBool::new(false));
    let hint = Box::into_raw(Box::new(FinalizerState {
        released: Arc::clone(&released),
    }));
    let mut arraybuffer = std::ptr::null_mut();
    // SAFETY: caller keeps data mapped while returned strong reference exists.
    let status = unsafe {
        sys::napi_create_external_arraybuffer(
            env.raw(),
            data.cast(),
            len,
            Some(finalize_borrowed),
            hint.cast(),
            &mut arraybuffer,
        )
    };
    if let Err(error) = check(status, "external ArrayBuffer creation failed") {
        // SAFETY: N-API rejected ownership of hint.
        drop(unsafe { Box::from_raw(hint) });
        return Err(error);
    }
    let mut typedarray = std::ptr::null_mut();
    // SAFETY: arraybuffer is live and byte offset zero with exact length.
    if let Err(error) = check(
        unsafe {
            sys::napi_create_typedarray(
                env.raw(),
                sys::TypedarrayType::uint8_array,
                len,
                arraybuffer,
                0,
                &mut typedarray,
            )
        },
        "Uint8Array creation failed",
    ) {
        abandon_arraybuffer(env, arraybuffer, &released);
        return Err(error);
    }
    if failpoint_fires(&FAIL_REFERENCE_AFTER) {
        abandon_arraybuffer(env, arraybuffer, &released);
        return Err(Error::new(
            Status::GenericFailure,
            "external reference creation failpoint",
        ));
    }
    let mut reference = std::ptr::null_mut();
    // SAFETY: arraybuffer is a live N-API value in this environment.
    if let Err(error) = check(
        unsafe { sys::napi_create_reference(env.raw(), arraybuffer, 1, &mut reference) },
        "ArrayBuffer reference creation failed",
    ) {
        abandon_arraybuffer(env, arraybuffer, &released);
        return Err(error);
    }
    ACTIVE_EXTERNAL_REFS.fetch_add(1, Ordering::Relaxed);
    // SAFETY: typedarray was created in env and remains in current callback scope.
    let view = unsafe { Unknown::from_raw_unchecked(env.raw(), typedarray) };
    Ok((
        view,
        ExternalRef {
            reference,
            released,
        },
    ))
}

pub(crate) fn detach(env: &Env, external: &ExternalRef) -> Result<()> {
    // The failpoint stands in for a runtime that refuses to detach: the alias stays attached
    // and `released` stays false, exactly as a real refusal leaves them.
    if failpoint_fires(&FAIL_DETACH_AFTER) {
        return Err(Error::new(
            Status::GenericFailure,
            "ArrayBuffer detachment failpoint",
        ));
    }
    let mut value = std::ptr::null_mut();
    // SAFETY: reference belongs to env until delete is called.
    check(
        unsafe { sys::napi_get_reference_value(env.raw(), external.reference, &mut value) },
        "ArrayBuffer reference lookup failed",
    )?;
    if value.is_null() {
        return Err(Error::new(
            Status::GenericFailure,
            "ArrayBuffer alias state is unknown",
        ));
    }
    detach_marking_released(env, value, &external.released)?;
    let mut detached = false;
    // `arraybuffer` remains valid until `napi_delete_reference` deletes `reference`.
    let verified = check(
        unsafe { sys::napi_is_detached_arraybuffer(env.raw(), value, &mut detached) },
        "ArrayBuffer detachment verification failed",
    )
    .and_then(|()| {
        if detached {
            Ok(())
        } else {
            Err(Error::new(
                Status::GenericFailure,
                "ArrayBuffer detachment verification failed",
            ))
        }
    });
    if verified.is_err() {
        external.released.store(false, Ordering::Release);
    }
    verified
}

pub(crate) fn delete_ref(env: &Env, external: ExternalRef) -> Result<()> {
    // A refused deletion leaks the reference: the strong reference keeps the detached
    // ArrayBuffer alive, so the count of active references does not move, and the caller
    // decides what the leak means for its channel.
    if failpoint_fires(&FAIL_DELETE_AFTER) {
        return Err(Error::new(
            Status::GenericFailure,
            "ArrayBuffer reference deletion failpoint",
        ));
    }
    // SAFETY: reference belongs to env and is deleted once.
    check(
        unsafe { sys::napi_delete_reference(env.raw(), external.reference) },
        "ArrayBuffer reference deletion failed",
    )?;
    ACTIVE_EXTERNAL_REFS.fetch_sub(1, Ordering::Relaxed);
    Ok(())
}

pub(crate) fn detach_all(env: &Env, refs: &[ExternalRef]) -> Result<()> {
    let mut failed = false;
    for reference in refs {
        if detach(env, reference).is_err() {
            failed = true;
        }
    }
    if failed {
        Err(Error::new(
            Status::GenericFailure,
            "ArrayBuffer detachment failed",
        ))
    } else {
        Ok(())
    }
}

pub(crate) fn delete_all(env: &Env, refs: Vec<ExternalRef>) -> Result<()> {
    let mut failed = false;
    for reference in refs {
        if delete_ref(env, reference).is_err() {
            failed = true;
        }
    }
    if failed {
        Err(Error::new(
            Status::GenericFailure,
            "ArrayBuffer reference deletion failed",
        ))
    } else {
        Ok(())
    }
}

pub(crate) fn set_external_view_failpoint(call: u32) {
    FAIL_EXTERNAL_VIEW_AFTER.with(|remaining| remaining.set(call));
}

pub(crate) fn set_detach_failpoint(call: u32) {
    FAIL_DETACH_AFTER.with(|remaining| remaining.set(call));
}

pub(crate) fn set_reference_failpoint(call: u32) {
    FAIL_REFERENCE_AFTER.with(|remaining| remaining.set(call));
}

pub(crate) fn finalized_views() -> u64 {
    FINALIZED_VIEWS.load(Ordering::Relaxed)
}

pub(crate) fn set_delete_failpoint(call: u32) {
    FAIL_DELETE_AFTER.with(|remaining| remaining.set(call));
}

pub(crate) fn active_external_refs() -> u64 {
    ACTIVE_EXTERNAL_REFS.load(Ordering::Relaxed)
}

pub(crate) fn create_owned_probe<'env>(env: &'env Env, len: usize) -> Result<Unknown<'env>> {
    let mut owned = Box::new(OwnedProbe(vec![0u8; len].into_boxed_slice()));
    let data = owned.0.as_mut_ptr();
    let hint = Box::into_raw(owned);
    let mut arraybuffer = std::ptr::null_mut();
    // SAFETY: OwnedProbe hint retains data until N-API finalization.
    let status = unsafe {
        sys::napi_create_external_arraybuffer(
            env.raw(),
            data.cast(),
            len,
            Some(finalize_owned),
            hint.cast(),
            &mut arraybuffer,
        )
    };
    if let Err(error) = check(status, "external ArrayBuffer creation failed") {
        // SAFETY: N-API rejected ownership of hint.
        drop(unsafe { Box::from_raw(hint) });
        return Err(error);
    }
    let mut typedarray = std::ptr::null_mut();
    // SAFETY: `arraybuffer` is live and has byte length `len`.
    check(
        unsafe {
            sys::napi_create_typedarray(
                env.raw(),
                sys::TypedarrayType::uint8_array,
                len,
                arraybuffer,
                0,
                &mut typedarray,
            )
        },
        "Uint8Array creation failed",
    )?;
    // SAFETY: typedarray was created in env.
    Ok(unsafe { Unknown::from_raw_unchecked(env.raw(), typedarray) })
}

pub(crate) fn detach_value(env: &Env, value: Unknown<'_>) -> Result<bool> {
    let raw = value.raw();
    let mut is_arraybuffer = false;
    // SAFETY: raw is a live value in env for the duration of this call.
    check(
        unsafe { sys::napi_is_arraybuffer(env.raw(), raw, &mut is_arraybuffer) },
        "ArrayBuffer type probe failed",
    )?;
    if !is_arraybuffer {
        return Err(Error::new(
            Status::InvalidArg,
            "detachment requires an ArrayBuffer",
        ));
    }
    // SAFETY: raw was verified to be an ArrayBuffer above.
    check(
        unsafe { sys::napi_detach_arraybuffer(env.raw(), raw) },
        "ArrayBuffer detachment failed",
    )?;
    let mut detached = false;
    // SAFETY: raw remains in current callback scope.
    check(
        unsafe { sys::napi_is_detached_arraybuffer(env.raw(), raw, &mut detached) },
        "ArrayBuffer detachment verification failed",
    )?;
    Ok(detached)
}

pub(crate) fn leak_diagnostics() -> u64 {
    LEAK_DIAGNOSTICS.load(Ordering::Relaxed)
}

pub(crate) struct UnsharedBytes {
    data: *const u8,
    len: usize,
}

impl UnsharedBytes {
    /// `None` when any byte of the body lies in a live shared mapping, which a peer may write
    /// while Rust reads it.
    pub(crate) fn of(env: &Env, value: Unknown<'_>) -> Result<Option<Self>> {
        let mut kind = 0;
        let mut len = 0;
        let mut data = std::ptr::null_mut();
        let mut buffer = std::ptr::null_mut();
        let mut offset = 0;
        // SAFETY: `value` is a live value in `env` for the duration of this call.
        check(
            unsafe {
                sys::napi_get_typedarray_info(
                    env.raw(),
                    value.raw(),
                    &mut kind,
                    &mut len,
                    &mut data,
                    &mut buffer,
                    &mut offset,
                )
            },
            "body must be a Uint8Array",
        )?;
        if kind != sys::TypedarrayType::uint8_array {
            return Err(Error::new(Status::InvalidArg, "body must be a Uint8Array"));
        }
        let mut unshared = false;
        // SAFETY: `buffer` is the live backing of `value`.
        check(
            unsafe { sys::napi_is_arraybuffer(env.raw(), buffer, &mut unshared) },
            "body backing probe failed",
        )?;
        if !unshared {
            return Err(Error::new(
                Status::InvalidArg,
                "body must not share its backing",
            ));
        }
        let data: *const u8 = data.cast_const().cast();
        if shm_transport::backend::retained::overlaps_live_shared_mapping(data, len) {
            return Ok(None);
        }
        Ok(Some(Self { data, len }))
    }

    pub(crate) const fn len(&self) -> usize {
        self.len
    }

    /// # Safety
    /// No JavaScript may run between [`UnsharedBytes::of`] and the last use of the slice, so
    /// nothing detaches, resizes, or writes the backing from JavaScript while Rust reads it,
    /// and the body is quiescent: its contents are final, with no native operation such as an
    /// unfinished `fs.read` writing it.
    pub(crate) unsafe fn as_slice(&self) -> &[u8] {
        if self.len == 0 {
            return &[];
        }
        // SAFETY: `napi_get_typedarray_info` reported `len` readable bytes at `data` in an
        // unshared backing outside every live shared mapping, the caller keeps JavaScript from
        // running while the slice lives, and the body is quiescent.
        unsafe { std::slice::from_raw_parts(self.data, self.len) }
    }
}
