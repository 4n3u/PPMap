using System;
using System.Diagnostics;
using System.Windows;
using System.Windows.Input;
using System.Windows.Media;

namespace ResourceMapLauncher
{
    public partial class ToolboxWindow : Window
    {
        private readonly string _root;
        private readonly Action _showAnnouncement;
        private readonly Action _showHotkeys;
        private readonly Action _openLog;
        private readonly Action _checkUpdate;
        private readonly Action _exportDiagnostics;

        public ToolboxWindow(string root, Action showAnnouncement, Action showHotkeys, Action openLog, Action checkUpdate, Action exportDiagnostics)
        {
            InitializeComponent();
            _root = root;
            _showAnnouncement = showAnnouncement;
            _showHotkeys = showHotkeys;
            _openLog = openLog;
            _checkUpdate = checkUpdate;
            _exportDiagnostics = exportDiagnostics;
        }

        private void Window_SizeChanged(object sender, SizeChangedEventArgs e)
        {
            if (Root != null && Root.ActualWidth > 0 && Root.ActualHeight > 0)
                Root.Clip = new RectangleGeometry(new Rect(0, 0, Root.ActualWidth, Root.ActualHeight), 20, 20);
        }

        private void Window_KeyDown(object sender, KeyEventArgs e)
        {
            if (e.Key == Key.Escape) Close();
        }

        private void Header_MouseLeftButtonDown(object sender, MouseButtonEventArgs e)
        {
            if (e.LeftButton != MouseButtonState.Pressed) return;
            try { DragMove(); } catch { }
        }

        private void Close_Click(object sender, RoutedEventArgs e) => Close();

        private void Codex_Click(object sender, RoutedEventArgs e)
        {
            var win = new CodexWindow(_root);
            try { win.Owner = Application.Current.MainWindow; } catch { }
            win.Show();
        }

        private void Recipe_Click(object sender, RoutedEventArgs e)
        {
            var win = new RecipeWindow(_root);
            try { win.Owner = Application.Current.MainWindow; } catch { }
            win.Show();
        }

        private void Xingguang_Click(object sender, RoutedEventArgs e)
        {
            try
            {
                Process.Start(new ProcessStartInfo("https://xbgd.sanha2333.cn/") { UseShellExecute = true });
            }
            catch { }
        }

        private void Announcement_Click(object sender, RoutedEventArgs e) => _showAnnouncement?.Invoke();
        private void Hotkey_Click(object sender, RoutedEventArgs e) => _showHotkeys?.Invoke();
        private void Log_Click(object sender, RoutedEventArgs e) => _openLog?.Invoke();
        private void Update_Click(object sender, RoutedEventArgs e) => _checkUpdate?.Invoke();
        private void Diagnostics_Click(object sender, RoutedEventArgs e) => _exportDiagnostics?.Invoke();
    }
}
