using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Net.Http;
using System.Runtime.Serialization.Json;
using System.Text;
using System.Text.RegularExpressions;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Input;
using System.Windows.Media;
using System.Windows.Media.Imaging;

namespace ResourceMapLauncher
{
    public partial class RecipeWindow : Window
    {
        private readonly string _root;
        private readonly HttpClient _http = new HttpClient(new HttpClientHandler { UseProxy = false }) { Timeout = TimeSpan.FromSeconds(180) };
        private List<RecipeCatalogEntry> _catalog = new List<RecipeCatalogEntry>();
        private HashSet<int> _learned = new HashSet<int>();
        private bool _initializing;
        private bool _capturing;

        public RecipeWindow(string root)
        {
            InitializeComponent();
            _root = root;
            _initializing = true;
            MethodBox.SelectedValue = "all";
            QualityBox.SelectedValue = "all";
            DifficultyBox.SelectedValue = "all";
            StateBox.SelectedValue = "all";
            _initializing = false;
            UpdateSearchPlaceholder();
            LoadData();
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

        private void RecipeCard_Click(object sender, MouseButtonEventArgs e)
        {
            if ((sender as FrameworkElement)?.DataContext is not RecipeCard card) return;
            var win = new DetailWindow(card.Name, "菜谱详情", card.Icon, new (string, string)[]
            {
                ("做法", card.Method),
                ("品质", card.QualityLabel),
                ("材料", card.Materials),
                ("食用效果", card.StaminaText),
                ("星系风味", card.Flavor),
                ("口味", string.IsNullOrEmpty(card.Taste) ? "—" : card.Taste),
                ("难度", string.IsNullOrEmpty(card.Difficulty) ? "—" : card.Difficulty),
                ("描述", string.IsNullOrEmpty(card.Description) ? "—" : card.Description)
            }) { Owner = this };
            win.ShowDialog();
        }

        private static T? ReadJson<T>(string path) where T : class
        {
            try
            {
                using var fs = File.OpenRead(path);
                return (T?)new DataContractJsonSerializer(typeof(T)).ReadObject(fs);
            }
            catch { return null; }
        }

        private ImageSource? LoadIcon(string? file)
        {
            try
            {
                if (string.IsNullOrWhiteSpace(file)) return null;
                var path = Path.Combine(_root, "icons", file!);
                if (!File.Exists(path)) return null;
                var bmp = new BitmapImage();
                bmp.BeginInit();
                bmp.CacheOption = BitmapCacheOption.OnLoad;
                bmp.DecodePixelWidth = 72;
                bmp.UriSource = new Uri(path, UriKind.Absolute);
                bmp.EndInit();
                bmp.Freeze();
                return bmp;
            }
            catch { return null; }
        }

        private void LoadData()
        {
            var file = ReadJson<RecipeCatalogFile>(Path.Combine(_root, "state", "recipe_catalog.json"));
            _catalog = file?.entries ?? new List<RecipeCatalogEntry>();
            var state = ReadJson<RecipeStateFile>(Path.Combine(_root, "state", "recipe_state.json"));
            _learned = new HashSet<int>(state?.learned ?? new List<int>());
            HeaderCount.Text = $"共 {_catalog.Count} 道";
            DataNotice.Text = state == null
                ? "尚未抓取菜谱状态；点击“抓取菜谱”读取运行中游戏。"
                : "";
            BuildStats();
            ApplyFilters();
        }

        private Button MakeStat(string title, string value, Color accent, string tag, Action onClick)
        {
            var btn = new Button { Style = (Style)FindResource("StatStyle"), Tag = tag, ToolTip = "点击筛选" };
            var panel = new StackPanel();
            var titleRow = new StackPanel { Orientation = Orientation.Horizontal };
            titleRow.Children.Add(new Border
            {
                Width = 8, Height = 8, CornerRadius = new CornerRadius(4), Background = new SolidColorBrush(accent),
                Margin = new Thickness(0, 0, 6, 0), VerticalAlignment = VerticalAlignment.Center
            });
            titleRow.Children.Add(new TextBlock { Text = title, FontSize = 11.5, FontWeight = FontWeights.Bold, Foreground = new SolidColorBrush(Color.FromRgb(0x49, 0x35, 0x1F)) });
            panel.Children.Add(titleRow);
            panel.Children.Add(new TextBlock { Text = value, FontSize = 11, Foreground = new SolidColorBrush(Color.FromRgb(0x7E, 0x65, 0x42)), Margin = new Thickness(0, 4, 0, 0) });
            btn.Content = panel;
            btn.Click += (_, __) => onClick();
            return btn;
        }

        private void BuildStats()
        {
            StatsPanel.Children.Clear();
            int total = _catalog.Count;
            int learnedMatched = _catalog.Count(e => e.id != null && int.TryParse(e.id, out var id) && _learned.Contains(id));
            StatsPanel.Children.Add(MakeStat("已学菜谱", $"{learnedMatched} / {total}", Color.FromRgb(0x7D, 0x9B, 0x4E), "learned", () =>
            {
                _initializing = true; StateBox.SelectedValue = "learned"; _initializing = false; ApplyFilters();
            }));
            StatsPanel.Children.Add(MakeStat("煮锅", $"{_catalog.Count(e => e.method == "煮锅")} 道", Color.FromRgb(0x7D, 0x9B, 0x4E), "煮锅", () =>
            {
                _initializing = true; MethodBox.SelectedValue = "煮锅"; _initializing = false; ApplyFilters();
            }));
            StatsPanel.Children.Add(MakeStat("烤箱", $"{_catalog.Count(e => e.method == "烤箱")} 道", Color.FromRgb(0x8A, 0x4F, 0xA0), "烤箱", () =>
            {
                _initializing = true; MethodBox.SelectedValue = "烤箱"; _initializing = false; ApplyFilters();
            }));
            StatsPanel.Children.Add(MakeStat("榨汁机", $"{_catalog.Count(e => e.method == "榨汁机")} 道", Color.FromRgb(0xB5, 0x83, 0x1D), "榨汁机", () =>
            {
                _initializing = true; MethodBox.SelectedValue = "榨汁机"; _initializing = false; ApplyFilters();
            }));
            FilterSummary.Text = $"已学 {learnedMatched} / {total}";
        }

        private void Filter_Changed(object sender, EventArgs e)
        {
            UpdateSearchPlaceholder();
            if (_initializing) return;
            ApplyFilters();
        }

        private void UpdateSearchPlaceholder()
        {
            if (SearchPlaceholder != null)
                SearchPlaceholder.Visibility = string.IsNullOrEmpty(SearchBox?.Text) ? Visibility.Visible : Visibility.Collapsed;
        }

        private static string FormatMaterials(string raw)
        {
            var s = (raw ?? "").Replace("（紫以上）", "紫").Replace("(紫以上)", "紫")
                .Replace("紫以上", "紫").Replace("紫品质", "紫").Replace("金品质", "金");
            s = Regex.Replace(s, @"[\(（]\s*(紫|金)\s*[\)）]", "$1");
            s = Regex.Replace(s, "(紫|金)", "（$1）");
            s = Regex.Replace(s, @"（\s*（(紫|金)）\s*）", "（$1）");
            var parts = s.Split(new[] { '、' }, StringSplitOptions.RemoveEmptyEntries)
                .Select(p => "· " + p.Trim().Replace("/", " / "));
            return string.Join("\n", parts);
        }

        private static Brush Brush(Color c) => new SolidColorBrush(c);
        private static readonly Color GreenBg = Color.FromRgb(0xED, 0xF3, 0xE3);
        private static readonly Color GreenBorder = Color.FromRgb(0xA9, 0xBF, 0x86);
        private static readonly Color PurpleBg = Color.FromRgb(0xF0, 0xDF, 0xF7);
        private static readonly Color PurpleBorder = Color.FromRgb(0xB7, 0x7A, 0xC8);
        private static readonly Color GoldBg = Color.FromRgb(0xFB, 0xEC, 0xBE);
        private static readonly Color GoldBorder = Color.FromRgb(0xD2, 0xA8, 0x4C);

        private void ApplyFilters()
        {
            var query = (SearchBox.Text ?? "").Trim();
            var method = (MethodBox.SelectedValue as string) ?? "all";
            var quality = (QualityBox.SelectedValue as string) ?? "all";
            var difficulty = (DifficultyBox.SelectedValue as string) ?? "all";
            var state = (StateBox.SelectedValue as string) ?? "all";
            var cards = new List<RecipeCard>();
            foreach (var e in _catalog)
            {
                if (!string.IsNullOrEmpty(query) &&
                    (e.name ?? "").IndexOf(query, StringComparison.OrdinalIgnoreCase) < 0 &&
                    (e.ingredients ?? "").IndexOf(query, StringComparison.OrdinalIgnoreCase) < 0) continue;
                if (method != "all" && e.method != method) continue;
                if (quality != "all" && e.quality != quality) continue;
                if (difficulty != "all" && e.difficulty != difficulty) continue;
                int? id = int.TryParse(e.id, out var rid) ? rid : (int?)null;
                bool learned = id.HasValue && _learned.Contains(id.Value);
                if (state == "learned" && !learned) continue;
                if (state == "missing" && learned) continue;
                if (state != "all" && !id.HasValue) continue;
                Color bg, border, qcolor;
                if (e.quality == "gold") { bg = GoldBg; border = GoldBorder; qcolor = Color.FromRgb(0xB5, 0x83, 0x1D); }
                else if (e.quality == "purple") { bg = PurpleBg; border = PurpleBorder; qcolor = Color.FromRgb(0x8A, 0x4F, 0xA0); }
                else { bg = GreenBg; border = GreenBorder; qcolor = Color.FromRgb(0x6F, 0x8E, 0x46); }
                string badge; Color bbg, bfg;
                if (!id.HasValue) { badge = "待匹配"; bbg = Color.FromRgb(0xEF, 0xE8, 0xD9); bfg = Color.FromRgb(0x8A, 0x73, 0x50); }
                else if (learned) { badge = "已学"; bbg = Color.FromRgb(0xE8, 0xF0, 0xDC); bfg = Color.FromRgb(0x54, 0x73, 0x3B); }
                else { badge = "未学"; bbg = Color.FromRgb(0xFB, 0xEA, 0xE3); bfg = Color.FromRgb(0xA9, 0x53, 0x3B); }
                cards.Add(new RecipeCard
                {
                    Name = e.name ?? "",
                    Method = e.method ?? "",
                    QualityLabel = e.quality == "gold" ? "金色品质" : e.quality == "purple" ? "紫色品质" : "绿色品质",
                    Ingredients = "材料：" + (e.ingredients ?? ""),
                    Materials = FormatMaterials(e.ingredients ?? ""),
                    StaminaText = e.stamina.HasValue ? $"增加 {e.stamina.Value} 力气" : "暂无数据",
                    Flavor = e.flavor ?? "通行风味",
                    Taste = e.tastetype ?? "",
                    Difficulty = e.difficulty ?? "",
                    Description = e.description ?? "",
                    Badge = badge,
                    Icon = LoadIcon(e.icon),
                    QualityBrush = Brush(qcolor),
                    CardBackground = Brush(bg),
                    CardBorder = Brush(border),
                    BadgeBackground = Brush(bbg),
                    BadgeForeground = Brush(bfg)
                });
            }
            CardsControl.ItemsSource = cards;
            EmptyHint.Visibility = cards.Count == 0 ? Visibility.Visible : Visibility.Collapsed;
            ResultCount.Text = $"显示 {cards.Count} / {_catalog.Count}";
        }

        private async void CaptureRecipe_Click(object sender, RoutedEventArgs e)
        {
            if (_capturing) return;
            _capturing = true;
            CaptureRecipeButton.IsEnabled = false;
            CaptureRecipeButton.Content = "抓取中…";
            DataNotice.Text = "正在只抓取运行中游戏的菜谱状态…";
            try
            {
                using var req = new HttpRequestMessage(HttpMethod.Post, "http://127.0.0.1:8791/api/recipe/capture");
                req.Headers.TryAddWithoutValidation("X-PetitPlanet-Action", "1");
                using var resp = await _http.SendAsync(req);
                var text = await resp.Content.ReadAsStringAsync();
                var result = ReadJsonText<RecipeCaptureResponse>(text);
                if (result == null || !result.ok)
                {
                    var err = result?.error ?? $"HTTP {(int)resp.StatusCode}";
                    if (err.Contains("capture_in_progress")) err = "其他抓取正在进行，请稍后再试";
                    else if (err.Contains("WinError 5") || err.Contains("拒绝访问")) err = "读取游戏进程被拒绝，请以管理员身份运行";
                    DataNotice.Text = "菜谱抓取失败：" + err;
                    return;
                }
                LoadData();
                DataNotice.Text = $"已抓取菜谱状态：已学 {result.learned} / {result.total} 条（CookModule）";
            }
            catch (Exception ex)
            {
                DataNotice.Text = "菜谱抓取失败：无法连接本地服务（" + ex.Message + "）";
            }
            finally
            {
                _capturing = false;
                CaptureRecipeButton.IsEnabled = true;
                CaptureRecipeButton.Content = "抓取菜谱";
            }
        }

        private async void ClearRecipeCache_Click(object sender, RoutedEventArgs e)
        {
            if (_capturing) return;
            if (MessageBox.Show("清除菜谱缓存后，已学记录会回到未学状态，下一次抓取会重新建立缓存。继续吗？",
                    "清除菜谱缓存", MessageBoxButton.YesNo, MessageBoxImage.Warning) != MessageBoxResult.Yes)
                return;
            _capturing = true;
            ClearRecipeCacheButton.IsEnabled = false;
            try
            {
                using var req = new HttpRequestMessage(HttpMethod.Post, "http://127.0.0.1:8791/api/recipe/cache/clear");
                req.Headers.TryAddWithoutValidation("X-PetitPlanet-Action", "1");
                using var resp = await _http.SendAsync(req);
                var text = await resp.Content.ReadAsStringAsync();
                var result = ReadJsonText<RecipeCaptureResponse>(text);
                if (result == null || !result.ok)
                {
                    DataNotice.Text = "清除菜谱缓存失败：" + (result?.error ?? $"HTTP {(int)resp.StatusCode}");
                    return;
                }
                LoadData();
                DataNotice.Text = "菜谱缓存已清除；下次抓取菜谱将重新建立进度缓存";
            }
            catch (Exception ex)
            {
                DataNotice.Text = "清除菜谱缓存失败：无法连接本地服务（" + ex.Message + "）";
            }
            finally
            {
                _capturing = false;
                ClearRecipeCacheButton.IsEnabled = true;
            }
        }

        private static T? ReadJsonText<T>(string json) where T : class
        {
            try
            {
                using var ms = new MemoryStream(Encoding.UTF8.GetBytes(json));
                return (T?)new DataContractJsonSerializer(typeof(T)).ReadObject(ms);
            }
            catch { return null; }
        }
    }
}
