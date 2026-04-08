using Microsoft.UI.Xaml.Controls;
using Microsoft.UI.Xaml.Navigation;
using AccountingApp.ViewModels;

namespace AccountingApp.Views;

public sealed partial class AccountsView : Page
{
    public AccountsView() => InitializeComponent();

    protected override void OnNavigatedTo(NavigationEventArgs e)
    {
        if (e.Parameter is MainViewModel vm)
            AccountList.ItemsSource = vm.Accounts;
    }
}
