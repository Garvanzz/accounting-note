using System;
using System.Runtime.InteropServices;

namespace AccountingCore;

/// <summary>
/// P/Invoke wrapper for the Rust accounting_core shared library.
/// The native library must be placed at a path discoverable by the runtime
/// (e.g. same directory as the .exe for Windows, or via rpath on macOS/Linux).
/// </summary>
public static class Core
{
    private const string LibName = "accounting_core";

    [DllImport(LibName, CallingConvention = CallingConvention.Cdecl)]
    private static extern IntPtr core_last_error();

    [DllImport(LibName, CallingConvention = CallingConvention.Cdecl)]
    private static extern int core_validate_amount(long amount);

    [DllImport(LibName, CallingConvention = CallingConvention.Cdecl)]
    private static extern int core_apply_transfer(
        long source, long target, long amount,
        out long outSource, out long outTarget);

    [DllImport(LibName, CallingConvention = CallingConvention.Cdecl)]
    private static extern long core_monthly_payment(
        long principal, uint annualRateBps, uint termMonths);

    [DllImport(LibName, CallingConvention = CallingConvention.Cdecl)]
    private static extern void core_free_string(IntPtr ptr);

    // ─── Public API ───────────────────────────────────────────────────────

    private static string? LastError()
    {
        var ptr = core_last_error();
        return ptr == IntPtr.Zero ? null : Marshal.PtrToStringUTF8(ptr);
    }

    /// <summary>Returns true if amount is non-zero.</summary>
    public static bool ValidateAmount(long amount) => core_validate_amount(amount) != 0;

    /// <summary>
    /// Apply a transfer.  Returns <c>(newSource, newTarget)</c> in minor units.
    /// Throws <see cref="InvalidOperationException"/> on failure.
    /// </summary>
    public static (long NewSource, long NewTarget) ApplyTransfer(long source, long target, long amount)
    {
        int rc = core_apply_transfer(source, target, amount, out long ns, out long nt);
        if (rc != 0)
            throw new InvalidOperationException(LastError() ?? "core_apply_transfer failed");
        return (ns, nt);
    }

    /// <summary>Calculate monthly instalment payment in minor units.</summary>
    public static long MonthlyPayment(long principal, uint annualRateBps, uint termMonths)
        => core_monthly_payment(principal, annualRateBps, termMonths);
}
