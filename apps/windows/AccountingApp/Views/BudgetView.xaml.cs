using Microsoft.UI.Xaml.Controls;
using Microsoft.UI.Xaml.Navigation;
using AccountingApp.ViewModels;

namespace AccountingApp.Views;

public sealed partial class BudgetView : Page
{
    public BudgetView() => InitializeComponent();

    protected override void OnNavigatedTo(NavigationEventArgs e)
    {
        if (e.Parameter is MainViewModel vm)
            BudgetList.ItemsSource = vm.Budgets;
    }
}
