using System.Windows;
using System.Windows.Input;
using System.Windows.Media;

namespace ResourceMapLauncher
{
    public enum CloseChoiceResult
    {
        Cancel,
        MinimizeToTray,
        Exit
    }

    public partial class CloseChoiceWindow : Window
    {
        public CloseChoiceResult Result { get; private set; } = CloseChoiceResult.Cancel;

        public CloseChoiceWindow(bool serviceRunning)
        {
            InitializeComponent();
            WindowFrame.AddRoundedFrame(this, Root, "E_DCC9A7");
            if (!serviceRunning)
                ServiceNote.Visibility = Visibility.Collapsed;
        }

        private void Window_SizeChanged(object sender, SizeChangedEventArgs e)
        {
            if (Root != null && Root.ActualWidth > 0 && Root.ActualHeight > 0)
                Root.Clip = new RectangleGeometry(new Rect(0, 0, Root.ActualWidth, Root.ActualHeight), 20, 20);
        }

        private void Header_MouseLeftButtonDown(object sender, MouseButtonEventArgs e)
        {
            if (e.LeftButton != MouseButtonState.Pressed) return;
            try { DragMove(); } catch { }
        }

        private void Window_KeyDown(object sender, KeyEventArgs e)
        {
            if (e.Key == Key.Escape)
                Cancel();
        }

        private void Cancel_Click(object sender, RoutedEventArgs e) => Cancel();
        private void Minimize_Click(object sender, RoutedEventArgs e) => Finish(CloseChoiceResult.MinimizeToTray);
        private void Exit_Click(object sender, RoutedEventArgs e) => Finish(CloseChoiceResult.Exit);

        private void Cancel()
        {
            Result = CloseChoiceResult.Cancel;
            try { DialogResult = false; } catch { Close(); }
        }

        private void Finish(CloseChoiceResult result)
        {
            Result = result;
            try { DialogResult = true; } catch { Close(); }
        }
    }
}
