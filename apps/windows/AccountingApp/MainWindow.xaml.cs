using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using AccountingApp.ViewModels;
using AccountingApp.Views;

namespace AccountingApp;

public sealed partial class MainWindow : Window
{
    public MainViewModel ViewModel { get; } = new();

    public MainWindow()
    {
        InitializeComponent();
        ViewModel.LoadSampleData();
        // Navigate to the home page on launch
        ContentFrame.Navigate(typeof(HomeView), ViewModel);
    }

    private void NavView_SelectionChanged(NavigationView sender, NavigationViewSelectionChangedEventArgs e)
    {
        if (e.SelectedItem is NavigationViewItem item)
        {
            Type? page = item.Tag?.ToString() switch
            {
                "home"         => typeof(HomeView),
                "transactions" => typeof(TransactionListView),
                "loans"        => typeof(LoanListView),
                "budgets"      => typeof(BudgetView),
                "accounts"     => typeof(AccountsView),
                "sync"         => typeof(SyncStatusView),
                _              => null,
            };
            if (page is not null)
                ContentFrame.Navigate(page, ViewModel);
        }
    }
}
