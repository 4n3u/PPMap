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
        private readonly Action _openSettings;

        public ToolboxWindow(string root, Action openSettings)
        {
            InitializeComponent();
            WindowFrame.AddRoundedFrame(this, Root, "E_DCC9A7");
            _root = root;
            _openSettings = openSettings;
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

        private void Settings_Click(object sender, RoutedEventArgs e) => _openSettings?.Invoke();

        private void Codex_Click(object sender, RoutedEventArgs e)
        {
            var win = new CodexWindow(_root);
            try { win.Owner = this; } catch { }
            win.Show();
        }

        private void Recipe_Click(object sender, RoutedEventArgs e)
        {
            var win = new RecipeWindow(_root);
            try { win.Owner = this; } catch { }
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

        private void AutoFish_Click(object sender, RoutedEventArgs e)
        {
            try
            {
                Process.Start(new ProcessStartInfo("https://github.com/xiaoyangcheng84-svg/petit-planet-autofish") { UseShellExecute = true });
            }
            catch (Exception ex)
            {
                MessageBox.Show("打开 GitHub 页面失败：\n" + ex.Message, "自动钓鱼", MessageBoxButton.OK, MessageBoxImage.Warning);
            }
        }
    }
}
