using Microsoft.UI.Xaml.Controls;
using Microsoft.UI.Xaml.Navigation;
using AccountingApp.ViewModels;

namespace AccountingApp.Views;

public sealed partial class HomeView : Page
{
    private MainViewModel? _vm;

    public HomeView() => InitializeComponent();

    protected override void OnNavigatedTo(NavigationEventArgs e)
    {
        _vm = e.Parameter as MainViewModel;
        if (_vm is null) return;

        TotalBalanceText.Text  = $"¥ {_vm.TotalBalance   / 100.0:N2}";
        MonthlySpentText.Text  = $"This month: ¥ {_vm.MonthlySpent / 100.0:N2}";
        AlertsList.ItemsSource = _vm.OverBudget.Select(b => b.Name + " — over limit").ToList();
        RecentList.ItemsSource = _vm.Transactions.Take(5).ToList();
    }
}
