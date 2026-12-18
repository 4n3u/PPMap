using System;
using System.ComponentModel;
using System.Diagnostics;
using System.IO;
using System.Linq;
using System.Net.Http;
using System.Runtime.InteropServices;
using System.Text;
using System.Threading;
using System.Threading.Tasks;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Input;
using System.Windows.Media;
using System.Windows.Threading;

namespace ResourceMapLauncher
{
    public partial class MainWindow : Window
    {
        private const string BaseUrl = "http://127.0.0.1:8791";
        private const string GithubUrl = "https://github.com/WeskNissenFOX/petitplanet-resource-map";
        private const string AfdianUrl = "https://afdian.com/a/WNF074";

        [StructLayout(LayoutKind.Sequential, CharSet = CharSet.Unicode)]
        private struct PROCESSENTRY32
        {
            public uint dwSize;
            public uint cntUsage;
            public uint th32ProcessID;
            public IntPtr th32DefaultHeapID;
            public uint th32ModuleID;
            public uint cntThreads;
            public uint th32ParentProcessID;
            public int pcPriClassBase;
            public uint dwFlags;
            [MarshalAs(UnmanagedType.ByValTStr, SizeConst = 260)]
            public string szExeFile;
        }

        [DllImport("kernel32.dll", SetLastError = true)]
        private static extern IntPtr CreateToolhelp32Snapshot(uint dwFlags, uint th32ProcessID);
        [DllImport("kernel32.dll", CharSet = CharSet.Unicode)]
        private static extern bool Process32First(IntPtr hSnapshot, ref PROCESSENTRY32 lppe);
        [DllImport("kernel32.dll", CharSet = CharSet.Unicode)]
        private static extern bool Process32Next(IntPtr hSnapshot, ref PROCESSENTRY32 lppe);
        [DllImport("kernel32.dll")]
        private static extern bool CloseHandle(IntPtr hObject);
        [DllImport("user32.dll", CharSet = CharSet.Unicode)]
        private static extern IntPtr FindWindow(string? lpClassName, string lpWindowName);

        private enum ServiceState { Stopped, Starting, Running, Stopping, Failed }

        private readonly string _root;
        private readonly HttpClient _http;
        private readonly DispatcherTimer _timer;
        private readonly object _logLock = new();
        private Process? _serverProcess;
        private ServiceState _serviceState = ServiceState.Stopped;
        private bool _busy;
        private bool _exiting;
        private bool _allowClose;
        private bool? _lastGameFound;

        public MainWindow()
        {
            InitializeComponent();
            _root = FindRoot();
            AppendLog("启动器启动 root=" + _root + " version=v1.0.1");
            _http = new HttpClient(new HttpClientHandler { UseProxy = false }) { Timeout = TimeSpan.FromSeconds(1.5) };
            _timer = new DispatcherTimer { Interval = TimeSpan.FromSeconds(2) };
            _timer.Tick += Timer_Tick;
            _timer.Start();
            SetState(ServiceState.Starting);
            UpdateGameStatus();
        }

        private static string FindRoot()
        {
            var env = Environment.GetEnvironmentVariable("PP_ROOT");
            if (!string.IsNullOrWhiteSpace(env) && File.Exists(Path.Combine(env, "snapshot_server.py")))
                return Path.GetFullPath(env);

            var dir = AppDomain.CurrentDomain.BaseDirectory.TrimEnd(Path.DirectorySeparatorChar);
            for (var i = 0; i < 5 && !string.IsNullOrEmpty(dir); i++)
            {
                if (File.Exists(Path.Combine(dir, "snapshot_server.py")))
                    return dir;
                var parent = Directory.GetParent(dir);
                if (parent == null) break;
                dir = parent.FullName;
            }
            return AppDomain.CurrentDomain.BaseDirectory;
        }

        private string FindPython()
        {
            var bundled = Path.Combine(_root, "runtime", "python.exe");
            if (File.Exists(bundled)) return bundled;
            return "python.exe";
        }

        private async void Window_Loaded(object sender, RoutedEventArgs e)
        {
            UpdateGameStatus();
            var startTask = StartServiceAsync();
            ShowAnnouncement();
            await startTask;
        }

        private void ShowAnnouncement()
        {
            var window = new AnnouncementWindow { Owner = this };
            window.ShowDialog();
        }

        private void Window_SizeChanged(object sender, SizeChangedEventArgs e)
        {
            if (Root.ActualWidth > 0 && Root.ActualHeight > 0)
                Root.Clip = new RectangleGeometry(new Rect(0, 0, Root.ActualWidth, Root.ActualHeight), 16, 16);
        }

        private void Window_Closing(object? sender, CancelEventArgs e)
        {
            if (_allowClose) return;
            e.Cancel = true;
            _ = RequestExitAsync();
        }

        private void TitleBar_MouseLeftButtonDown(object sender, MouseButtonEventArgs e)
        {
            if (e.ButtonState != MouseButtonState.Pressed) return;
            if (FindParent<Button>(e.OriginalSource as DependencyObject) != null) return;
            try
            {
                if (e.ClickCount == 2) return;
                DragMove();
            }
            catch { }
        }

        private static T? FindParent<T>(DependencyObject? child) where T : DependencyObject
        {
            while (child != null)
            {
                if (child is T match) return match;
                child = VisualTreeHelper.GetParent(child);
            }
            return null;
        }

        private void Minimize_Click(object sender, RoutedEventArgs e) => WindowState = WindowState.Minimized;

        private void Close_Click(object sender, RoutedEventArgs e) => _ = RequestExitAsync();

        private void ExitButton_Click(object sender, RoutedEventArgs e) => _ = RequestExitAsync();

        private async void PrimaryButton_Click(object sender, RoutedEventArgs e)
        {
            if (_busy) return;
            if (_serviceState == ServiceState.Running)
            {
                OpenUrl(BaseUrl + "/");
                return;
            }
            await StartServiceAsync();
        }

        private async void StopButton_Click(object sender, RoutedEventArgs e) => await StopServiceAsync();

        private void RetryGame_Click(object sender, RoutedEventArgs e) => UpdateGameStatus();

        private void AnnouncementButton_Click(object sender, RoutedEventArgs e)
        {
            ShowAnnouncement();
        }

        private void SourceButton_Click(object sender, RoutedEventArgs e) => OpenUrl(GithubUrl);

        private void DonateButton_Click(object sender, RoutedEventArgs e) => OpenUrl(AfdianUrl);

        private void OpenLogButton_Click(object sender, RoutedEventArgs e)
        {
            var path = Path.Combine(_root, "state", "launcher.log");
            try
            {
                Directory.CreateDirectory(Path.GetDirectoryName(path)!);
                if (!File.Exists(path))
                    File.WriteAllText(path, $"[{DateTime.Now:yyyy-MM-dd HH:mm:ss}] 日志文件已创建。{Environment.NewLine}");
                Process.Start(new ProcessStartInfo
                {
                    FileName = "notepad.exe",
                    Arguments = "\"" + path + "\"",
                    UseShellExecute = false
                });
            }
            catch (Exception ex)
            {
                AppendLog("打开日志失败：" + ex.Message);
                MessageBox.Show(this, "无法打开日志：" + ex.Message + "\n\n日志位置：" + path,
                    "资源地图", MessageBoxButton.OK, MessageBoxImage.Information);
            }
        }

        private void OpenUrl(string url)
        {
            try
            {
                Process.Start(new ProcessStartInfo(url) { UseShellExecute = true });
            }
            catch (Exception ex)
            {
                ShowError("无法打开链接：" + ex.Message);
            }
        }

        private void ShowError(string message) => MessageBox.Show(this, message, "资源地图", MessageBoxButton.OK, MessageBoxImage.Warning);

        private void UpdateGameStatus()
        {
            var found = false;
            try
            {
                var processes = Process.GetProcessesByName("PetitPlanet");
                found = processes.Length > 0;
                foreach (var p in processes) p.Dispose();
            }
            catch { }

            if (!found)
            {
                // Some elevated/game processes can be filtered by the managed
                // process helper. Toolhelp32 and tasklist are low-level fallbacks.
                found = IsGameRunningByToolhelp() || IsGameRunningByTasklist() || IsGameWindowPresent();
            }

            if (_lastGameFound != found)
            {
                _lastGameFound = found;
                AppendLog(found ? "检测到游戏进程 PetitPlanet.exe" : "未检测到游戏进程 PetitPlanet.exe");
            }

            GameTitle.Text = found ? "已检测到游戏" : "未检测到游戏";
            GameSub.Text = found ? "PetitPlanet.exe · 进程运行中" : "请启动 PetitPlanet.exe 并进入岛屿";
            GameDot.Fill = Brush(found ? "#6E9B47" : "#C08A3E");
        }

        private static bool IsGameRunningByToolhelp()
        {
            IntPtr snap = IntPtr.Zero;
            try
            {
                snap = CreateToolhelp32Snapshot(0x00000002, 0);
                if (snap == IntPtr.Zero || snap == new IntPtr(-1)) return false;
                var entry = new PROCESSENTRY32 { dwSize = (uint)Marshal.SizeOf(typeof(PROCESSENTRY32)) };
                if (!Process32First(snap, ref entry)) return false;
                do
                {
                    if (string.Equals(entry.szExeFile, "PetitPlanet.exe", StringComparison.OrdinalIgnoreCase))
                        return true;
                } while (Process32Next(snap, ref entry));
            }
            catch { }
            finally
            {
                if (snap != IntPtr.Zero && snap != new IntPtr(-1)) CloseHandle(snap);
            }
            return false;
        }

        private static bool IsGameWindowPresent()
        {
            try
            {
                return FindWindow(null, "星布谷地") != IntPtr.Zero;
            }
            catch { return false; }
        }

        private static bool IsGameRunningByTasklist()
        {
            try
            {
                var psi = new ProcessStartInfo
                {
                    FileName = "tasklist.exe",
                    Arguments = "/FI \"IMAGENAME eq PetitPlanet.exe\" /FO CSV /NH",
                    UseShellExecute = false,
                    CreateNoWindow = true,
                    RedirectStandardOutput = true,
                    RedirectStandardError = true
                };
                using (var p = Process.Start(psi))
                {
                    if (p == null) return false;
                    var text = p.StandardOutput.ReadToEnd();
                    p.WaitForExit(1800);
                    return text.IndexOf("PetitPlanet.exe", StringComparison.OrdinalIgnoreCase) >= 0;
                }
            }
            catch { return false; }
        }

        private async void Timer_Tick(object? sender, EventArgs e)
        {
            UpdateGameStatus();
            if (_busy) return;
            var healthy = await IsHealthyAsync();
            if (healthy && _serviceState != ServiceState.Running)
            {
                if (_serviceState == ServiceState.Starting) return;
                SetState(ServiceState.Running);
            }
            else if (!healthy && _serviceState == ServiceState.Running)
            {
                DisposeServerProcess();
                SetState(ServiceState.Stopped);
            }
        }

        private async Task<bool> IsHealthyAsync()
        {
            try
            {
                using (var resp = await _http.GetAsync(BaseUrl + "/api/snapshot/status"))
                    return resp.IsSuccessStatusCode;
            }
            catch { return false; }
        }

        private async Task StartServiceAsync()
        {
            if (_busy || _serviceState == ServiceState.Running) return;
            _busy = true;
            SetState(ServiceState.Starting);

            try
            {
                if (await IsHealthyAsync())
                {
                    _busy = false;
                    SetState(ServiceState.Running);
                    return;
                }

                var python = FindPython();
                if (python != "python.exe" && !File.Exists(python))
                {
                    throw new FileNotFoundException("找不到内置 Python 运行时：" + python);
                }

                DisposeServerProcess();
                var psi = new ProcessStartInfo
                {
                    FileName = python,
                    Arguments = "-X utf8 snapshot_server.py 8791",
                    WorkingDirectory = _root,
                    UseShellExecute = false,
                    CreateNoWindow = true,
                    RedirectStandardOutput = true,
                    RedirectStandardError = true,
                    StandardOutputEncoding = new UTF8Encoding(false),
                    StandardErrorEncoding = new UTF8Encoding(false)
                };
                psi.EnvironmentVariables["PYTHONUTF8"] = "1";
                psi.EnvironmentVariables["PYTHONIOENCODING"] = "utf-8";

                var process = new Process { StartInfo = psi, EnableRaisingEvents = true };
                AppendLog("启动本地服务：" + python + " -X utf8 snapshot_server.py 8791");
                process.OutputDataReceived += (_, args) => { if (args.Data != null) AppendLog("PY " + args.Data); };
                process.ErrorDataReceived += (_, args) => { if (args.Data != null) AppendLog("PY-ERR " + args.Data); };
                process.Start();
                process.BeginOutputReadLine();
                process.BeginErrorReadLine();
                _serverProcess = process;
            }
            catch (Exception ex)
            {
                AppendLog("启动失败：" + ex.Message);
                _busy = false;
                DisposeServerProcess();
                SetState(ServiceState.Failed);
                return;
            }

            var healthy = false;
            for (var i = 0; i < 60; i++)
            {
                await Task.Delay(200);
                if (await IsHealthyAsync()) { healthy = true; break; }
                if (_serverProcess != null && _serverProcess.HasExited) break;
            }
            _busy = false;
            if (healthy)
            {
                AppendLog("本地服务已就绪");
                SetState(ServiceState.Running);
            }
            else
            {
                AppendLog("服务启动失败：请检查 8791 端口是否被占用，或查看 state/launcher.log。");
                SetState(ServiceState.Failed);
            }
        }

        private async Task StopServiceAsync(bool force = false)
        {
            if (_busy)
            {
                if (!force) return;
                for (var i = 0; i < 70 && _busy; i++) await Task.Delay(150);
            }

            if (_serviceState == ServiceState.Stopped && _serverProcess == null) return;
            _busy = true;
            SetState(ServiceState.Stopping);

            try
            {
                using (var req = new HttpRequestMessage(HttpMethod.Post, BaseUrl + "/api/shutdown"))
                {
                    req.Headers.Add("X-PetitPlanet-Action", "1");
                req.Headers.Add("X-PetitPlanet-Stop", "1");
                    using (var resp = await _http.SendAsync(req)) { }
                }
            }
            catch { }

            for (var i = 0; i < 15; i++)
            {
                await Task.Delay(150);
                if (!await IsHealthyAsync()) break;
            }

            try
            {
                if (_serverProcess != null)
                {
                    if (!_serverProcess.HasExited && !_serverProcess.WaitForExit(1200))
                        _serverProcess.Kill();
                }
            }
            catch { }
            DisposeServerProcess();
            _busy = false;
            SetState(ServiceState.Stopped);
        }

        private void DisposeServerProcess()
        {
            try
            {
                if (_serverProcess != null)
                {
                    if (!_serverProcess.HasExited) _serverProcess.Kill();
                    _serverProcess.Dispose();
                }
            }
            catch { }
            _serverProcess = null;
        }

        private async Task RequestExitAsync()
        {
            if (_exiting) return;
            _exiting = true;
            try
            {
                var shouldStop = _serviceState != ServiceState.Stopped || _serverProcess != null;
                if (shouldStop)
                {
                    var result = MessageBox.Show(this,
                        "退出软件会停止本地地图服务，浏览器中的地图页面将失效。\n\n确定退出吗？",
                        "退出星布谷地资源地图", MessageBoxButton.YesNo, MessageBoxImage.Question);
                    if (result != MessageBoxResult.Yes)
                    {
                        _exiting = false;
                        return;
                    }
                    await StopServiceAsync(force: true);
                }
                _allowClose = true;
                Close();
            }
            catch
            {
                _allowClose = true;
                Close();
            }
        }

        private void SetState(ServiceState state)
        {
            _serviceState = state;
            switch (state)
            {
                case ServiceState.Stopped:
                    StatusText.Text = "已停止";
                    StatusDot.Fill = Brush("#A38F70");
                    StatusPill.Background = Brush("#F5EEDF");
                    StatusPill.BorderBrush = Brush("#E4D5BA");
                    StatusText.Foreground = Brush("#8C7A5D");
                    PrimaryLabel.Text = "启动服务";
                    PrimaryIconOpen.Visibility = Visibility.Collapsed;
                    PrimaryIconPlay.Visibility = Visibility.Visible;
                    PrimaryButton.IsEnabled = true;
                    StopButton.Visibility = Visibility.Collapsed;
                    ServiceHint.Text = "点击启动本地服务，然后打开地图。";
                    break;
                case ServiceState.Starting:
                    StatusText.Text = "正在启动…";
                    StatusDot.Fill = Brush("#D5A947");
                    StatusPill.Background = Brush("#FFF5DF");
                    StatusPill.BorderBrush = Brush("#EAD5A5");
                    StatusText.Foreground = Brush("#8B6A2C");
                    PrimaryLabel.Text = "正在启动…";
                    PrimaryIconOpen.Visibility = Visibility.Collapsed;
                    PrimaryIconPlay.Visibility = Visibility.Collapsed;
                    PrimaryButton.IsEnabled = false;
                    StopButton.Visibility = Visibility.Collapsed;
                    ServiceHint.Text = "正在启动本地服务，请稍候…";
                    break;
                case ServiceState.Running:
                    StatusText.Text = "服务运行中";
                    StatusDot.Fill = Brush("#6E9B47");
                    StatusPill.Background = Brush("#EDF4E2");
                    StatusPill.BorderBrush = Brush("#CBDCA9");
                    StatusText.Foreground = Brush("#4F7339");
                    PrimaryLabel.Text = "打开资源地图";
                    PrimaryIconOpen.Visibility = Visibility.Visible;
                    PrimaryIconPlay.Visibility = Visibility.Collapsed;
                    PrimaryButton.IsEnabled = true;
                    StopButton.Visibility = Visibility.Visible;
                    ServiceHint.Text = "点击后使用默认浏览器打开地图；关闭网页不会停止后台服务。";
                    break;
                case ServiceState.Stopping:
                    StatusText.Text = "正在停止…";
                    StatusDot.Fill = Brush("#D5A947");
                    StatusPill.Background = Brush("#FFF5DF");
                    StatusPill.BorderBrush = Brush("#EAD5A5");
                    StatusText.Foreground = Brush("#8B6A2C");
                    PrimaryLabel.Text = "正在停止…";
                    PrimaryIconOpen.Visibility = Visibility.Collapsed;
                    PrimaryIconPlay.Visibility = Visibility.Collapsed;
                    PrimaryButton.IsEnabled = false;
                    StopButton.Visibility = Visibility.Collapsed;
                    ServiceHint.Text = "正在停止本地服务，请稍候…";
                    break;
                case ServiceState.Failed:
                    StatusText.Text = "启动失败";
                    StatusDot.Fill = Brush("#C15B45");
                    StatusPill.Background = Brush("#FFF0EA");
                    StatusPill.BorderBrush = Brush("#EFC5B7");
                    StatusText.Foreground = Brush("#A34B37");
                    PrimaryLabel.Text = "重新启动";
                    PrimaryIconOpen.Visibility = Visibility.Collapsed;
                    PrimaryIconPlay.Visibility = Visibility.Visible;
                    PrimaryButton.IsEnabled = true;
                    StopButton.Visibility = Visibility.Collapsed;
                    ServiceHint.Text = "服务启动失败。请检查 state\\launcher.log，或确认 8791 端口未被占用。";
                    break;
            }
        }

        private static SolidColorBrush Brush(string hex)
        {
            return new SolidColorBrush((Color)ColorConverter.ConvertFromString(hex));
        }

        private void AppendLog(string line)
        {
            try
            {
                lock (_logLock)
                {
                    var dir = Path.Combine(_root, "state");
                    Directory.CreateDirectory(dir);
                    var path = Path.Combine(dir, "launcher.log");
                    // Keep the log small enough to read: only the latest part is kept.
                    if (File.Exists(path) && new FileInfo(path).Length > 2_000_000)
                    {
                        var lines = File.ReadAllLines(path);
                        File.WriteAllLines(path, lines.Skip(Math.Max(0, lines.Length - 3000)));
                    }
                    File.AppendAllText(path,
                        $"[{DateTime.Now:yyyy-MM-dd HH:mm:ss}] {line}{Environment.NewLine}");
                }
            }
            catch { }
        }
    }
}
