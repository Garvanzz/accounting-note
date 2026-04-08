using Microsoft.UI.Xaml.Controls;
using Microsoft.UI.Xaml.Navigation;
using AccountingApp.ViewModels;

namespace AccountingApp.Views;

public sealed partial class LoanListView : Page
{
    public LoanListView() => InitializeComponent();

    protected override void OnNavigatedTo(NavigationEventArgs e)
    {
        if (e.Parameter is MainViewModel vm)
            LoanList.ItemsSource = vm.Loans;
    }
}
