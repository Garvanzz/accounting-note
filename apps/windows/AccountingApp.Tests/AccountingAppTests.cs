using AccountingApp.Models;
using AccountingApp.ViewModels;

namespace AccountingApp.Tests;

public class MainViewModelTests
{
    private static MainViewModel BuildVm()
    {
        var vm = new MainViewModel();
        vm.LoadSampleData();
        return vm;
    }

    [Fact]
    public void MainViewModel_ShouldExposeOverviewSections()
    {
        var vm = BuildVm();
        Assert.NotEmpty(vm.Accounts);
        Assert.NotEmpty(vm.Transactions);
        Assert.NotEmpty(vm.Loans);
        Assert.NotEmpty(vm.Budgets);
    }

    [Fact]
    public void TotalBalance_SumsAllAccounts()
    {
        var vm = BuildVm();
        var expected = vm.Accounts.Sum(a => a.Balance);
        Assert.Equal(expected, vm.TotalBalance);
    }

    [Fact]
    public void MonthlySpent_CountsOnlyExpenses()
    {
        var vm = BuildVm();
        var expected = vm.Transactions.Where(t => t.Amount < 0).Sum(t => -t.Amount);
        Assert.Equal(expected, vm.MonthlySpent);
    }

    [Fact]
    public void OverBudget_ReturnsItemsExceedingLimit()
    {
        var vm = new MainViewModel();
        vm.Budgets.Add(new BudgetItem("b1", "Food",      10_000,  3_000, "CNY"));
        vm.Budgets.Add(new BudgetItem("b2", "Transport",  5_000, 12_000, "CNY")); // over
        var overBudget = vm.OverBudget.ToList();
        Assert.Single(overBudget);
        Assert.Equal("b2", overBudget[0].Id);
    }

    [Fact]
    public void SyncStatus_StartsAsIdle()
    {
        var vm = new MainViewModel();
        Assert.Equal(SyncStatus.Idle, vm.SyncStatus);
    }

    [Fact]
    public async Task TriggerSync_SetsSuccessStatus()
    {
        var vm = new MainViewModel();
        await vm.TriggerSyncAsync();
        Assert.Equal(SyncStatus.Success, vm.SyncStatus);
        Assert.NotNull(vm.LastSyncedAt);
    }

    [Fact]
    public void BudgetItem_IsOverLimit_WhenSpentExceedsLimit()
    {
        var b = new BudgetItem("b1", "Food", 5_000, 7_000, "CNY");
        Assert.True(b.IsOverLimit);
        Assert.Equal(-2_000, b.Remaining);
    }

    [Fact]
    public void BudgetItem_NotOverLimit_WhenSpentEquals()
    {
        var b = new BudgetItem("b1", "Food", 5_000, 5_000, "CNY");
        Assert.False(b.IsOverLimit);
    }
}
