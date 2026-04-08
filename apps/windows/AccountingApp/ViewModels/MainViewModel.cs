using CommunityToolkit.Mvvm.ComponentModel;
using CommunityToolkit.Mvvm.Input;
using AccountingApp.Models;
using System.Collections.ObjectModel;

namespace AccountingApp.ViewModels;

public partial class MainViewModel : ObservableObject
{
    [ObservableProperty]
    private int _selectedTab = 0;

    [ObservableProperty]
    private SyncStatus _syncStatus = SyncStatus.Idle;

    [ObservableProperty]
    private DateTimeOffset? _lastSyncedAt;

    public ObservableCollection<AccountSummary>  Accounts     { get; } = new();
    public ObservableCollection<TransactionItem> Transactions { get; } = new();
    public ObservableCollection<LoanItem>        Loans        { get; } = new();
    public ObservableCollection<BudgetItem>      Budgets      { get; } = new();

    public long TotalBalance    => Accounts.Sum(a => a.Balance);
    public long MonthlySpent    => Transactions.Where(t => t.Amount < 0).Sum(t => -t.Amount);
    public IEnumerable<BudgetItem> OverBudget => Budgets.Where(b => b.IsOverLimit);
    public bool HasOverBudget   => OverBudget.Any();

    public void LoadSampleData()
    {
        Accounts.Clear();
        Accounts.Add(new("acc-1", "Cash",      "CNY",  50_000));
        Accounts.Add(new("acc-2", "Bank Card", "CNY", 120_000));

        Transactions.Clear();
        Transactions.Add(new("t1", "acc-1", -3_000, "CNY", "food",  "Grocery", DateTimeOffset.Now));
        Transactions.Add(new("t2", "acc-2",100_000, "CNY",  null,   "Salary",  DateTimeOffset.Now));

        Loans.Clear();
        Loans.Add(new("l1", "Car Loan", 200_000, 150_000, "CNY", 36));

        Budgets.Clear();
        Budgets.Add(new("b1", "Food", 10_000, 3_000, "CNY"));
    }

    [RelayCommand]
    public async Task TriggerSyncAsync()
    {
        SyncStatus = SyncStatus.Syncing;
        // Real: POST /sync/push + GET /sync/pull via HttpClient
        await Task.Delay(300);
        SyncStatus = SyncStatus.Success;
        LastSyncedAt = DateTimeOffset.Now;
    }
}

public enum SyncStatus { Idle, Syncing, Success, Failure }
