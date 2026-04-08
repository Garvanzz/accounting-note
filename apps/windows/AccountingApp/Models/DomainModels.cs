namespace AccountingApp.Models;

/// <summary>Summary of a single account's balance.</summary>
public record AccountSummary(string Id, string Name, string Currency, long Balance);

/// <summary>A transaction in minor currency units (positive=income, negative=expense).</summary>
public record TransactionItem(
    string Id,
    string AccountId,
    long Amount,
    string Currency,
    string? CategoryId,
    string? Note,
    DateTimeOffset TransactedAt);

/// <summary>A loan / installment plan.</summary>
public record LoanItem(
    string Id,
    string Name,
    long Principal,
    long RemainingPrincipal,
    string Currency,
    int TermMonths);

/// <summary>A spending budget for a category/period.</summary>
public record BudgetItem(
    string Id,
    string Name,
    long LimitAmount,
    long SpentAmount,
    string Currency)
{
    public bool IsOverLimit  => SpentAmount > LimitAmount;
    public long Remaining    => LimitAmount - SpentAmount;
}
