using Microsoft.UI.Xaml.Controls;
using Microsoft.UI.Xaml.Navigation;
using AccountingApp.ViewModels;

namespace AccountingApp.Views;

public sealed partial class TransactionListView : Page
{
    public TransactionListView() => InitializeComponent();

    protected override void OnNavigatedTo(NavigationEventArgs e)
    {
        if (e.Parameter is MainViewModel vm)
            TxnList.ItemsSource = vm.Transactions;
    }
}
