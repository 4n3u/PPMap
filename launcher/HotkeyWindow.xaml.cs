using System.Windows;
using System.Windows.Controls;
using System.Windows.Input;
using System.Windows.Media;

namespace ResourceMapLauncher
{
    public partial class HotkeyWindow : Window
    {
        public HotkeySettings Result { get; private set; }

        public HotkeyWindow(HotkeySettings current)
        {
            InitializeComponent();
            WindowFrame.AddRoundedFrame(this, Root, "E_DCC9A7");
            CaptureBox.Text = current.capture ?? "";
            AutoBox.Text = current.toggleAuto ?? "";
            Result = new HotkeySettings { capture = CaptureBox.Text, toggleAuto = AutoBox.Text };
        }

        private void HotkeyBox_GotKeyboardFocus(object sender, KeyboardFocusChangedEventArgs e)
        {
            Hint.Text = "正在录制：请按下想要的组合键（Esc 取消，Backspace 清除）。";
        }

        private void HotkeyBox_LostKeyboardFocus(object sender, KeyboardFocusChangedEventArgs e)
        {
            Hint.Text = "";
        }

        private void CaptureBox_PreviewKeyDown(object sender, KeyEventArgs e) =>
            Record(CaptureBox, e);

        private void AutoBox_PreviewKeyDown(object sender, KeyEventArgs e) =>
            Record(AutoBox, e);

        private void Record(TextBox box, KeyEventArgs e)
        {
            var key = e.Key == Key.System ? e.SystemKey : e.Key;
            if (key == Key.ImeProcessed) return;
            if (HotkeyUtil.IsModifierKey(key))
            {
                e.Handled = true;
                return;
            }
            if (key == Key.Escape && Keyboard.Modifiers == ModifierKeys.None)
            {
                DialogResult = false;
                Close();
                e.Handled = true;
                return;
            }
            if (key == Key.Back && Keyboard.Modifiers == ModifierKeys.None)
            {
                box.Text = "";
                e.Handled = true;
                return;
            }
            var modifiers = Keyboard.Modifiers;
            if (modifiers == ModifierKeys.None && !(key >= Key.F1 && key <= Key.F12))
            {
                Hint.Text = "字母/数字/符号需要带 Ctrl / Alt / Shift / Win；F1–F12 可单独设置。";
                e.Handled = true;
                return;
            }
            var description = HotkeyUtil.Describe(key, modifiers);
            if (!HotkeyUtil.TryParse(description, out _, out _, out var normalized))
            {
                Hint.Text = "这个按键不支持，请换一个组合。";
                e.Handled = true;
                return;
            }
            box.Text = normalized;
            Hint.Text = "已记录：" + normalized;
            e.Handled = true;
        }

        private void ClearCapture_Click(object sender, RoutedEventArgs e)
        {
            CaptureBox.Text = "";
            CaptureBox.Focus();
        }

        private void ClearAuto_Click(object sender, RoutedEventArgs e)
        {
            AutoBox.Text = "";
            AutoBox.Focus();
        }

        private void Save_Click(object sender, RoutedEventArgs e)
        {
            var capture = CaptureBox.Text.Trim();
            var auto = AutoBox.Text.Trim();
            if (!string.IsNullOrEmpty(capture))
            {
                if (!HotkeyUtil.TryParse(capture, out _, out _, out var captureNormalized))
                {
                    Hint.Text = "“抓取一次”的快捷键格式不正确。";
                    return;
                }
                capture = captureNormalized;
            }
            if (!string.IsNullOrEmpty(auto))
            {
                if (!HotkeyUtil.TryParse(auto, out _, out _, out var autoNormalized))
                {
                    Hint.Text = "“持续抓取”的快捷键格式不正确。";
                    return;
                }
                auto = autoNormalized;
            }
            if (!string.IsNullOrEmpty(capture) && !string.IsNullOrEmpty(auto) &&
                string.Equals(capture, auto, System.StringComparison.OrdinalIgnoreCase))
            {
                Hint.Text = "两个功能不能使用同一个快捷键。";
                return;
            }
            Result = new HotkeySettings { capture = capture, toggleAuto = auto };
            DialogResult = true;
            Close();
        }

        private void Window_SizeChanged(object sender, SizeChangedEventArgs e)
        {
            if (Root != null && Root.ActualWidth > 0 && Root.ActualHeight > 0)
                Root.Clip = new RectangleGeometry(new Rect(0, 0, Root.ActualWidth, Root.ActualHeight), 20, 20);
        }

        private void Cancel_Click(object sender, RoutedEventArgs e)
        {
            DialogResult = false;
            Close();
        }

        private void Header_MouseLeftButtonDown(object sender, MouseButtonEventArgs e)
        {
            if (e.LeftButton != MouseButtonState.Pressed) return;
            try { DragMove(); } catch { }
        }

        private void Window_KeyDown(object sender, KeyEventArgs e)
        {
            if (e.Key == Key.Escape)
            {
                DialogResult = false;
                Close();
            }
        }
    }
}
