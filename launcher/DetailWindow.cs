using System;
using System.Collections.Generic;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Input;
using System.Windows.Media;

namespace ResourceMapLauncher
{
    public class DetailWindow : Window
    {
        public DetailWindow(string title, string kicker, ImageSource? icon, IEnumerable<(string key, string value)> rows)
        {
            Title = title + " · 星布谷地资源地图";
            Width = 660; Height = 560;
            WindowStyle = WindowStyle.None; AllowsTransparency = true; Background = Brushes.Transparent;
            ResizeMode = ResizeMode.NoResize; WindowStartupLocation = WindowStartupLocation.CenterOwner; ShowInTaskbar = false;
            Icon = new System.Windows.Media.Imaging.BitmapImage(new Uri("pack://application:,,,/Assets/app_icon.png"));
            FontFamily = new FontFamily("Microsoft YaHei UI"); UseLayoutRounding = true;
            TextOptions.SetTextFormattingMode(this, TextFormattingMode.Display);
            SizeChanged += (_, __) => { if (Root != null && Root.ActualWidth > 0 && Root.ActualHeight > 0) Root.Clip = new RectangleGeometry(new Rect(0, 0, Root.ActualWidth, Root.ActualHeight), 20, 20); };
            KeyDown += (_, e) => { if (e.Key == Key.Escape) Close(); };

            Root = new Border { CornerRadius = new CornerRadius(20), Background = new SolidColorBrush(ThemeManager.Color(0xFF, 0xFC, 0xF6)), BorderBrush = new SolidColorBrush(ThemeManager.Color(0xDC, 0xC9, 0xA7)), BorderThickness = new Thickness(1), ClipToBounds = true };
            var grid = new Grid();
            grid.RowDefinitions.Add(new RowDefinition { Height = GridLength.Auto });
            grid.RowDefinitions.Add(new RowDefinition { Height = new GridLength(1, GridUnitType.Star) });
            grid.Children.Add(BuildHeader(title, kicker, icon));
            grid.Children.Add(BuildBody(rows));
            Root.Child = grid;
            Content = Root;
            WindowFrame.AddRoundedFrame(this, Root);
        }

        private Border? Root;

        private Border BuildHeader(string title, string kicker, ImageSource? icon)
        {
            var header = new Border { Background = new SolidColorBrush(ThemeManager.Color(0xF7, 0xEF, 0xDE)), BorderBrush = new SolidColorBrush(ThemeManager.Color(0xEB, 0xDC, 0xC0)), BorderThickness = new Thickness(0, 0, 0, 1), Padding = new Thickness(22, 17, 16, 14), Cursor = Cursors.SizeAll };
            header.MouseLeftButtonDown += (_, e) => { if (e.LeftButton == MouseButtonState.Pressed) { try { DragMove(); } catch { } } };
            var grid = new Grid();
            grid.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });
            grid.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });
            grid.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });
            var iconBox = new Border { Width = 48, Height = 48, CornerRadius = new CornerRadius(14), Background = new SolidColorBrush(ThemeManager.Color(0xFF, 0xFD, 0xF7)), BorderBrush = new SolidColorBrush(ThemeManager.Color(0xE3, 0xD0, 0xAA)), BorderThickness = new Thickness(1) };
            if (icon != null) iconBox.Child = new Image { Source = icon, Width = 42, Height = 42, Stretch = Stretch.Uniform };
            grid.Children.Add(iconBox);
            var stack = new StackPanel { Margin = new Thickness(13, 0, 0, 0), VerticalAlignment = VerticalAlignment.Center };
            stack.Children.Add(new TextBlock { Text = kicker, FontSize = 9.5, FontWeight = FontWeights.Bold, Foreground = new SolidColorBrush(ThemeManager.Color(0x9A, 0x7D, 0x53)) });
            stack.Children.Add(new TextBlock { Text = title, FontSize = 19, FontWeight = FontWeights.Bold, Foreground = new SolidColorBrush(ThemeManager.Color(0x3F, 0x2E, 0x1C)), Margin = new Thickness(0, 2, 0, 0) });
            Grid.SetColumn(stack, 1); grid.Children.Add(stack);
            var close = new Button { Width = 32, Height = 32, Background = Brushes.Transparent, BorderThickness = new Thickness(0), FontSize = 20, Foreground = new SolidColorBrush(ThemeManager.Color(0x8B, 0x74, 0x54)), Content = "×", Cursor = Cursors.Hand, VerticalAlignment = VerticalAlignment.Top };
            close.Click += (_, __) => Close();
            Grid.SetColumn(close, 2); grid.Children.Add(close);
            header.Child = grid;
            return header;
        }

        private ScrollViewer BuildBody(IEnumerable<(string key, string value)> rows)
        {
            var scroll = new ScrollViewer { VerticalScrollBarVisibility = ScrollBarVisibility.Auto, HorizontalScrollBarVisibility = ScrollBarVisibility.Disabled, Padding = new Thickness(22, 18, 22, 18) };
            var panel = new StackPanel();
            foreach (var (key, value) in rows)
            {
                var border = new Border { CornerRadius = new CornerRadius(12), Background = new SolidColorBrush(ThemeManager.Color(0xFF, 0xF8, 0xEA)), BorderBrush = new SolidColorBrush(ThemeManager.Color(0xEA, 0xD7, 0xB4)), BorderThickness = new Thickness(1), Padding = new Thickness(13, 9, 13, 9), Margin = new Thickness(0, 0, 0, 9) };
                var sp = new StackPanel();
                sp.Children.Add(new TextBlock { Text = key, FontSize = 10.5, Foreground = new SolidColorBrush(ThemeManager.Color(0x9A, 0x80, 0x5A)) });
                sp.Children.Add(new TextBlock { Text = value, FontSize = 13, Foreground = new SolidColorBrush(ThemeManager.Color(0x3F, 0x2E, 0x1C)), TextWrapping = TextWrapping.Wrap, Margin = new Thickness(0, 4, 0, 0), LineHeight = 20 });
                border.Child = sp; panel.Children.Add(border);
            }
            scroll.Content = panel;
            Grid.SetRow(scroll, 1);
            return scroll;
        }
    }
}
