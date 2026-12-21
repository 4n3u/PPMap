using System.Diagnostics;
using System.Windows;
using System.Windows.Input;
using System.Windows.Media;
using System.Windows.Navigation;

namespace ResourceMapLauncher
{
    public partial class AnnouncementWindow : Window
    {
        public AnnouncementWindow()
        {
            InitializeComponent();
            WindowFrame.AddRoundedFrame(this, Root, "E_DCC9A7");
            Loaded += (_, __) =>
            {
                AnnScroll.ScrollToTop();
                Root.Focus();
            };
        }

        private void Window_SizeChanged(object sender, SizeChangedEventArgs e)
        {
            if (Root.ActualWidth > 0 && Root.ActualHeight > 0)
                Root.Clip = new RectangleGeometry(new Rect(0, 0, Root.ActualWidth, Root.ActualHeight), 20, 20);
        }

        private void Window_KeyDown(object sender, KeyEventArgs e)
        {
            if (e.Key == Key.Escape) Close();
        }

        private void Close_Click(object sender, RoutedEventArgs e) => Close();

        private const string AfdianUrl = "https://afdian.com/a/WNF074";
        private const string GithubUrl = "https://github.com/WeskNissenFOX/petitplanet-resource-map";

        private static void OpenUrl(string url)
        {
            try
            {
                Process.Start(new ProcessStartInfo(url) { UseShellExecute = true });
            }
            catch { }
        }

        private void Afdian_Click(object sender, RoutedEventArgs e) => OpenUrl(AfdianUrl);
        private void Github_Click(object sender, RoutedEventArgs e) => OpenUrl(GithubUrl);

        private void DonationLink_RequestNavigate(object sender, RequestNavigateEventArgs e)
        {
            OpenUrl(e.Uri.AbsoluteUri);
            e.Handled = true;
        }
    }
}
