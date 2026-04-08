/* AccountingCore.h — C header for the Rust core FFI.
 *
 * Usage (iOS / macOS):
 *   Add this header to your bridging header or module.modulemap.
 *   Link against libaccounting_core.a (or .dylib).
 */

#pragma once
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

/// Returns the last error message for this thread, or NULL.
/// The pointer is valid until the next FFI call on this thread.
const char* core_last_error(void);

/// Validate that amount != 0.  Returns 1 = valid, 0 = invalid.
int core_validate_amount(int64_t amount);

/// Apply a transfer between two accounts.
/// out_source / out_target receive the updated balances.
/// Returns 0 on success, -1 on error (check core_last_error).
int core_apply_transfer(
    int64_t source, int64_t target, int64_t amount,
    int64_t* out_source, int64_t* out_target);

/// Calculate monthly instalment payment (minor units).
/// Returns -1 if term_months == 0.
int64_t core_monthly_payment(
    int64_t principal,
    uint32_t annual_rate_bps,
    uint32_t term_months);

/// Free a string previously returned by this library.
void core_free_string(char* ptr);

#ifdef __cplusplus
}
#endif
