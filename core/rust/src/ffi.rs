//! C-compatible FFI surface.
//!
//! Every exported function follows these conventions:
//!   - All strings are NUL-terminated UTF-8 `*const c_char` (in) or caller-must-free `*mut c_char` (out).
//!   - Amounts are in **minor currency units** (e.g. fen for CNY).
//!   - Error codes: 0 = OK, non-zero = error (use `core_last_error` to retrieve the message).

use std::ffi::{CStr, CString};
use std::os::raw::{c_char, c_int, c_longlong};
use std::panic::catch_unwind;
use std::cell::RefCell;

use crate::ledger;
use crate::loan;

// ─── Thread-local error slot ─────────────────────────────────────────────────

thread_local! {
    static LAST_ERROR: RefCell<Option<String>> = RefCell::new(None);
}

fn set_last_error(msg: impl Into<String>) {
    LAST_ERROR.with(|e| *e.borrow_mut() = Some(msg.into()));
}

/// Retrieve the last error message (or NULL if no error).
/// The returned pointer is valid until the next FFI call on this thread.
/// The caller must NOT free it.
#[no_mangle]
pub extern "C" fn core_last_error() -> *const c_char {
    LAST_ERROR.with(|e| {
        match e.borrow().as_deref() {
            Some(msg) => CString::new(msg).map(|s| s.into_raw() as *const c_char).unwrap_or(std::ptr::null()),
            None => std::ptr::null(),
        }
    })
}

// ─── Amount validation ────────────────────────────────────────────────────────

/// Returns 1 if `amount != 0`, 0 otherwise.
#[no_mangle]
pub extern "C" fn core_validate_amount(amount: c_longlong) -> c_int {
    match ledger::validate_amount(amount as i64) {
        Ok(()) => 1,
        Err(e) => { set_last_error(e); 0 },
    }
}

// ─── Transfer ─────────────────────────────────────────────────────────────────

/// Apply a transfer.  Outputs new source/target balances via out-params.
/// Returns 0 on success, -1 on error.
#[no_mangle]
pub extern "C" fn core_apply_transfer(
    source: c_longlong,
    target: c_longlong,
    amount: c_longlong,
    out_source: *mut c_longlong,
    out_target: *mut c_longlong,
) -> c_int {
    let result = catch_unwind(|| ledger::apply_transfer(source as i64, target as i64, amount as i64));
    match result {
        Ok(Ok((ns, nt))) => {
            unsafe {
                if !out_source.is_null() { *out_source = ns as c_longlong; }
                if !out_target.is_null() { *out_target = nt as c_longlong; }
            }
            0
        }
        Ok(Err(e)) => { set_last_error(e); -1 }
        Err(_)     => { set_last_error("panic in core_apply_transfer"); -1 }
    }
}

// ─── Loan helpers ─────────────────────────────────────────────────────────────

/// Calculate monthly payment for a zero-interest loan (annual_rate_bps == 0).
/// For full amortisation supply the actual rate.  Returns -1 on invalid input.
#[no_mangle]
pub extern "C" fn core_monthly_payment(
    principal:       c_longlong,
    annual_rate_bps: u32,
    term_months:     u32,
) -> c_longlong {
    if term_months == 0 { return -1; }
    loan::monthly_payment(principal as i64, annual_rate_bps, term_months) as c_longlong
}

// ─── Free helpers ─────────────────────────────────────────────────────────────

/// Free a `*mut c_char` previously returned by this library.
#[no_mangle]
pub extern "C" fn core_free_string(ptr: *mut c_char) {
    if !ptr.is_null() {
        unsafe { let _ = CString::from_raw(ptr); }
    }
}
