using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using Microsoft.UI.Xaml.Navigation;
using AccountingApp.ViewModels;

namespace AccountingApp.Views;

public sealed partial class SyncStatusView : Page
{
    private MainViewModel? _vm;

    public SyncStatusView() => InitializeComponent();

    protected override void OnNavigatedTo(NavigationEventArgs e)
    {
        _vm = e.Parameter as MainViewModel;
        RefreshStatus();
    }

    private void RefreshStatus()
    {
        if (_vm is null) return;
        StatusText.Text = _vm.SyncStatus switch
        {
            SyncStatus.Idle    => "Ready",
            SyncStatus.Syncing => "Syncing…",
            SyncStatus.Success => "Synced successfully",
            SyncStatus.Failure => "Sync failed",
            _                  => "Unknown",
        };
        LastSyncedText.Text = _vm.LastSyncedAt.HasValue
            ? $"Last synced: {_vm.LastSyncedAt.Value:g}"
            : "Never synced";
        SyncBtn.IsEnabled = _vm.SyncStatus != SyncStatus.Syncing;
    }

    private async void SyncBtn_Click(object sender, RoutedEventArgs e)
    {
        if (_vm is null) return;
        await _vm.TriggerSyncAsync();
        RefreshStatus();
    }
}
