using System.Windows;
using System.Windows.Controls;
using System.Windows.Media;

namespace ResourceMapLauncher
{
    /// <summary>
    /// The window's root Border is clipped to its rounded shape so child content
    /// follows the corners. Clipping also cuts the root border stroke at the
    /// corners, leaving a visible gap. Draw the stroke on an unclipped sibling
    /// frame instead, so all corners keep their full outline.
    /// </summary>
    internal static class WindowFrame
    {
        public static void AddRoundedFrame(Window window, Border root, string? borderResourceKey = null)
        {
            if (window.Content != root) return;

            var frame = new Border
            {
                CornerRadius = root.CornerRadius,
                BorderThickness = root.BorderThickness,
                IsHitTestVisible = false,
                SnapsToDevicePixels = true,
                Background = Brushes.Transparent
            };
            if (!string.IsNullOrEmpty(borderResourceKey))
                frame.SetResourceReference(Border.BorderBrushProperty, borderResourceKey);
            else
                frame.BorderBrush = root.BorderBrush;

            root.BorderBrush = Brushes.Transparent;

            var grid = new Grid();
            window.Content = null;
            grid.Children.Add(root);
            grid.Children.Add(frame);
            window.Content = grid;
        }
    }
}
