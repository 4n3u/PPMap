using System;
using System.IO;
using System.Linq;
using System.Threading;
using System.Windows;

namespace ResourceMapLauncher
{
    public partial class App : Application
    {
        private Mutex? _instanceMutex;

        public App()
        {
            // XAML load failures can happen in generated Main before OnStartup;
            // record the first-chance exception so launcher_startup.log shows it.
            AppDomain.CurrentDomain.FirstChanceException += (_, e) =>
            {
                if (e.Exception is FileNotFoundException) LogStartupError(e.Exception);
            };
        }

        protected override void OnStartup(StartupEventArgs e)
        {
            AppDomain.CurrentDomain.UnhandledException += (_, args) => LogStartupError(args.ExceptionObject as Exception);
            DispatcherUnhandledException += (_, args) =>
            {
                LogStartupError(args.Exception);
                MessageBox.Show("启动器遇到错误，详细信息已写入 launcher_startup.log。", "资源地图", MessageBoxButton.OK, MessageBoxImage.Error);
                args.Handled = true;
                Shutdown(1);
            };
            try
            {
                _instanceMutex = new Mutex(true, "PetitPlanetResourceMapLauncher_SingleInstance", out var createdNew);
                if (!createdNew)
                {
                    MessageBox.Show("星布谷地资源地图已经在运行。\n\n请切换到已经打开的窗口；如果要重新启动，请先在旧窗口中退出软件。", "资源地图", MessageBoxButton.OK, MessageBoxImage.Information);
                    Shutdown();
                    return;
                }
                ThemeManager.Initialize();
                base.OnStartup(e);
            }
            catch (Exception ex)
            {
                LogStartupError(ex);
                throw;
            }
        }

        private static readonly object StartupLogLock = new object();

        private static void LogStartupError(Exception? ex)
        {
            try
            {
                lock (StartupLogLock)
                {
                    var path = Path.Combine(AppDomain.CurrentDomain.BaseDirectory, "launcher_startup.log");
                    if (File.Exists(path) && new FileInfo(path).Length > 1_000_000)
                    {
                        var lines = File.ReadAllLines(path);
                        File.WriteAllLines(path, lines.Skip(Math.Max(0, lines.Length - 500)));
                    }
                    File.AppendAllText(path,
                        $"[{DateTime.Now:yyyy-MM-dd HH:mm:ss}] {ex}{Environment.NewLine}");
                }
            }
            catch { }
        }

        protected override void OnExit(ExitEventArgs e)
        {
            try { _instanceMutex?.ReleaseMutex(); } catch { }
            _instanceMutex?.Dispose();
            base.OnExit(e);
        }
    }
}
