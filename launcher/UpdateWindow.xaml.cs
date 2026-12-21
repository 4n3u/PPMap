using System;
using System.Diagnostics;
using System.IO;
using System.Net;
using System.Net.Http;
using System.Threading;
using System.Threading.Tasks;
using System.Windows;
using System.Windows.Input;
using System.Windows.Threading;
using System.Windows.Media;

namespace ResourceMapLauncher
{
    public partial class UpdateWindow : Window
    {
        private readonly ReleaseInfo _info;
        private readonly string _downloadUrl;
        private CancellationTokenSource? _cts;
        private string _zipPath = "";
        private bool _downloading;

        /// <summary>Raised after the ZIP has downloaded and the user asks to install it.</summary>
        public event Action<string>? InstallRequested;

        public UpdateWindow(ReleaseInfo info)
        {
            InitializeComponent();
            WindowFrame.AddRoundedFrame(this, Root, "E_D9C7A5");
            _info = info;
            Loaded += (_, __) => Dispatcher.BeginInvoke(new Action(() => { FitWindow(); ClipRoundedRoot(); }), DispatcherPriority.Loaded);
            SizeChanged += (_, __) => ClipRoundedRoot();
            VersionText.Text = $"当前版本 {UpdateChecker.CurrentVersion}   →   最新版本 {info.Version}";
            SummaryText.Text = string.IsNullOrWhiteSpace(info.Summary)
                ? "（此版本没有提供更新摘要）"
                : info.Summary;
            InstallHint.Text = "自动安装会保留 state 缓存：软件关闭后替换程序文件，再自动启动新版本。";
            _downloadUrl = (info.AssetUrl ?? "").Trim();

            if (string.IsNullOrWhiteSpace(info.LanzouUrl))
            {
                LanzouChoicePanel.Visibility = Visibility.Collapsed;
                LanzouCaption.Text = "";
            }
            else if (!string.IsNullOrWhiteSpace(info.LanzouPassword))
            {
                LanzouCaption.Text = "点击自动复制提取码";
            }
            else
            {
                LanzouCaption.Text = "蓝奏云备用下载";
            }

            if (string.IsNullOrWhiteSpace(_downloadUrl))
            {
                AutoButton.IsEnabled = false;
                AutoButton.ToolTip = "当前 Release 没有提供 ZIP 附件，请使用手动下载";
                ChoiceTitle.Text = "选择更新方式（自动安装不可用）";
            }
        }

        private void FitWindow()
        {
            if (!IsLoaded || FooterGrid == null) return;
            Root.Clip = null;
            Root.UpdateLayout();
            var footerBottom = FooterGrid.TranslatePoint(new Point(0, FooterGrid.ActualHeight), Root).Y;
            if (footerBottom > 100)
                Height = Math.Min(900, Math.Max(420, footerBottom + 19));
            Dispatcher.BeginInvoke(new Action(ClipRoundedRoot), DispatcherPriority.Loaded);
        }

        private void ClipRoundedRoot()
        {
            if (Root == null || Root.ActualWidth <= 0 || Root.ActualHeight <= 0) return;
            Root.Clip = new RectangleGeometry(new Rect(0, 0, Root.ActualWidth, Root.ActualHeight), 20, 20);
        }

        private void Header_MouseLeftButtonDown(object sender, MouseButtonEventArgs e)
        {
            if (e.LeftButton == MouseButtonState.Pressed) DragMove();
        }

        private void Window_KeyDown(object sender, KeyEventArgs e)
        {
            if (e.Key == Key.Escape) Close();
        }

        private void Github_Click(object sender, RoutedEventArgs e) => OpenUrl(_info.HtmlUrl);

        private void Lanzou_Click(object sender, RoutedEventArgs e)
        {
            if (string.IsNullOrWhiteSpace(_info.LanzouUrl)) return;
            if (!string.IsNullOrWhiteSpace(_info.LanzouPassword))
            {
                try { Clipboard.SetText(_info.LanzouPassword); } catch { }
            }
            OpenUrl(_info.LanzouUrl);
        }

        private void OpenFolder_Click(object sender, RoutedEventArgs e)
        {
            try
            {
                if (File.Exists(_zipPath))
                {
                    Process.Start(new ProcessStartInfo("explorer.exe",
                        "/select,\"" + _zipPath + "\"") { UseShellExecute = true });
                }
                else
                {
                    var dir = Path.GetDirectoryName(_zipPath);
                    if (!string.IsNullOrWhiteSpace(dir) && Directory.Exists(dir))
                        Process.Start(new ProcessStartInfo("explorer.exe", "\"" + dir + "\"") { UseShellExecute = true });
                }
            }
            catch { }
        }

        private async void AutoDownload_Click(object sender, RoutedEventArgs e)
        {
            if (_downloading) return;
            if (string.IsNullOrWhiteSpace(_downloadUrl))
            {
                ErrorText.Text = "当前 Release 没有提供 ZIP 附件，请使用手动下载。";
                return;
            }
            await DownloadAsync();
        }

        private async Task DownloadAsync()
        {
            if (_downloading) return;
            _downloading = true;
            _cts = new CancellationTokenSource();
            LaterButton.IsEnabled = false;
            ChoicePanel.Visibility = Visibility.Collapsed;
            DownloadedPanel.Visibility = Visibility.Collapsed;
            ProgressPanel.Visibility = Visibility.Visible;
            FitWindow();
            ErrorText.Text = "";
            ProgressTitle.Text = "正在下载更新包…";
            ProgressText.Text = "准备连接下载源…";
            DownloadProgress.IsIndeterminate = true;
            DownloadProgress.Value = 0;

            var part = "";
            var target = "";
            try
            {
                var dir = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),
                    "PetitPlanetResourceMap", "updates", SafeVersion(_info.Version));
                Directory.CreateDirectory(dir);
                var fileName = GetAssetFileName(_downloadUrl);
                target = Path.Combine(dir, fileName);
                part = target + ".part";
                if (File.Exists(part)) File.Delete(part);

                using (var http = new HttpClient(new HttpClientHandler
                       {
                           AutomaticDecompression = DecompressionMethods.GZip | DecompressionMethods.Deflate
                       })
                       {
                           Timeout = Timeout.InfiniteTimeSpan
                       })
                {
                    http.DefaultRequestHeaders.UserAgent.ParseAdd("PetitPlanetResourceMapLauncher");
                    using (var req = new HttpRequestMessage(HttpMethod.Get, _downloadUrl))
                    using (var resp = await http.SendAsync(req, HttpCompletionOption.ResponseHeadersRead, _cts.Token))
                    {
                        resp.EnsureSuccessStatusCode();
                        var total = resp.Content.Headers.ContentLength ?? -1;
                        DownloadProgress.IsIndeterminate = total <= 0;
                        using (var src = await resp.Content.ReadAsStreamAsync())
                        using (var dst = new FileStream(part, FileMode.Create, FileAccess.Write, FileShare.None, 81920, true))
                        {
                            var buffer = new byte[81920];
                            long done = 0;
                            var sw = Stopwatch.StartNew();
                            long lastTicks = 0;
                            long lastBytes = 0;
                            while (true)
                            {
                                var n = await src.ReadAsync(buffer, 0, buffer.Length, _cts.Token);
                                if (n <= 0) break;
                                await dst.WriteAsync(buffer, 0, n, _cts.Token);
                                done += n;
                                var now = sw.ElapsedTicks;
                                if (now - lastTicks >= Stopwatch.Frequency / 4)
                                {
                                    var elapsed = (now - lastTicks) / (double)Stopwatch.Frequency;
                                    var speed = elapsed > 0 ? (done - lastBytes) / 1048576.0 / elapsed : 0;
                                    UpdateProgress(done, total, speed);
                                    lastTicks = now;
                                    lastBytes = done;
                                }
                            }
                            UpdateProgress(done, total, 0, true);
                        }
                    }
                }

                if (File.Exists(target)) File.Delete(target);
                File.Move(part, target);
                _zipPath = target;
                ProgressPanel.Visibility = Visibility.Collapsed;
                DownloadedPanel.Visibility = Visibility.Visible;
                FilePathText.Text = target;
                LaterButton.IsEnabled = true;
            }
            catch (OperationCanceledException)
            {
                TryDelete(part);
                ShowChoice("已取消下载。");
            }
            catch (Exception ex)
            {
                TryDelete(part);
                ShowChoice("自动下载失败：" + ex.Message);
            }
            finally
            {
                _downloading = false;
                _cts?.Dispose();
                _cts = null;
                if (LaterButton != null) LaterButton.IsEnabled = true;
            }
        }

        private void UpdateProgress(long done, long total, double speedMBps, bool final = false)
        {
            var doneMB = done / 1048576.0;
            if (total > 0)
            {
                var totalMB = total / 1048576.0;
                var pct = Math.Min(100.0, done * 100.0 / total);
                DownloadProgress.IsIndeterminate = false;
                DownloadProgress.Value = pct;
                ProgressText.Text = final
                    ? $"下载完成 · {doneMB:0.0} MB / {totalMB:0.0} MB"
                    : $"{doneMB:0.0} / {totalMB:0.0} MB · {speedMBps:0.0} MB/s · {pct:0}%";
            }
            else
            {
                ProgressText.Text = final
                    ? $"下载完成 · {doneMB:0.0} MB"
                    : $"{doneMB:0.0} MB · {speedMBps:0.0} MB/s";
            }
        }

        private void CancelDownload_Click(object sender, RoutedEventArgs e)
        {
            try { _cts?.Cancel(); } catch { }
        }

        private void Install_Click(object sender, RoutedEventArgs e)
        {
            if (string.IsNullOrWhiteSpace(_zipPath) || !File.Exists(_zipPath))
            {
                ErrorText.Text = "下载文件不存在，请重新下载。";
                ShowChoice(ErrorText.Text);
                return;
            }
            ChoicePanel.Visibility = Visibility.Collapsed;
            ProgressPanel.Visibility = Visibility.Collapsed;
            DownloadedPanel.Visibility = Visibility.Collapsed;
            InstallingPanel.Visibility = Visibility.Visible;
            FitWindow();
            InstallRequested?.Invoke(_zipPath);
        }

        private void ShowChoice(string? error = null)
        {
            ProgressPanel.Visibility = Visibility.Collapsed;
            DownloadedPanel.Visibility = Visibility.Collapsed;
            InstallingPanel.Visibility = Visibility.Collapsed;
            ChoicePanel.Visibility = Visibility.Visible;
            ErrorText.Text = error ?? "";
            LaterButton.IsEnabled = true;
            FitWindow();
        }

        private void Close_Click(object sender, RoutedEventArgs e)
        {
            try { _cts?.Cancel(); } catch { }
            Close();
        }

        private static string SafeVersion(string version)
        {
            var v = (version ?? "").Trim().TrimStart('v', 'V');
            foreach (var c in Path.GetInvalidFileNameChars()) v = v.Replace(c, '_');
            return string.IsNullOrWhiteSpace(v) ? "latest" : v;
        }

        private static string GetAssetFileName(string url)
        {
            try
            {
                var name = Path.GetFileName(new Uri(url).AbsolutePath);
                name = Uri.UnescapeDataString(name);
                if (string.IsNullOrWhiteSpace(name)) name = "PetitPlanet-update.zip";
                if (!name.EndsWith(".zip", StringComparison.OrdinalIgnoreCase)) name += ".zip";
                return name;
            }
            catch { return "PetitPlanet-update.zip"; }
        }

        private static void TryDelete(string path)
        {
            try { if (!string.IsNullOrWhiteSpace(path) && File.Exists(path)) File.Delete(path); } catch { }
        }

        private static void OpenUrl(string url)
        {
            try
            {
                if (!string.IsNullOrWhiteSpace(url))
                    Process.Start(new ProcessStartInfo(url) { UseShellExecute = true });
            }
            catch { }
        }
    }
}
