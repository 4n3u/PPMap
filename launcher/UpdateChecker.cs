using System;
using System.Collections.Generic;
using System.Linq;
using System.Net;
using System.Net.Http;
using System.Reflection;
using System.Runtime.Serialization;
using System.Runtime.Serialization.Json;
using System.Text.RegularExpressions;
using System.Threading.Tasks;
using System.Xml.Linq;

namespace ResourceMapLauncher
{
    [DataContract]
    internal sealed class UpdateManifest
    {
        [DataMember(Name = "version")] public string? Version { get; set; }
        [DataMember(Name = "name")] public string? Name { get; set; }
        [DataMember(Name = "notes")] public string? Notes { get; set; }
        [DataMember(Name = "summary")] public string[]? Summary { get; set; }
        [DataMember(Name = "html_url")] public string? HtmlUrl { get; set; }
        [DataMember(Name = "download_url")] public string? DownloadUrl { get; set; }
        [DataMember(Name = "lanzou_url")] public string? LanzouUrl { get; set; }
        [DataMember(Name = "lanzou_password")] public string? LanzouPassword { get; set; }
    }

    [DataContract]
    internal sealed class GitHubAsset
    {
        [DataMember(Name = "name")] public string? Name { get; set; }
        [DataMember(Name = "browser_download_url")] public string? BrowserDownloadUrl { get; set; }
    }

    [DataContract]
    internal sealed class GitHubRelease
    {
        [DataMember(Name = "tag_name")] public string? TagName { get; set; }
        [DataMember(Name = "name")] public string? Name { get; set; }
        [DataMember(Name = "body")] public string? Body { get; set; }
        [DataMember(Name = "html_url")] public string? HtmlUrl { get; set; }
        [DataMember(Name = "assets")] public GitHubAsset[]? Assets { get; set; }
    }

    public sealed class ReleaseInfo
    {
        public string Version { get; set; } = "";
        public string Name { get; set; } = "";
        public string Notes { get; set; } = "";
        public string HtmlUrl { get; set; } = "";
        public string LanzouUrl { get; set; } = "";
        public string LanzouPassword { get; set; } = "";
        /// <summary>Direct download URL for the Windows ZIP, when available.</summary>
        public string AssetUrl { get; set; } = "";
        /// <summary>Up to ten short changelog lines for the update dialog.</summary>
        public string Summary { get; set; } = "";
    }

    /// <summary>
    /// Read-only update check against the public GitHub Release.  This only
    /// discovers a newer version and offers download links; it never downloads
    /// or replaces files automatically.
    /// </summary>
    public static class UpdateChecker
    {
        private const string LatestReleaseApi =
            "https://api.github.com/repos/WeskNissenFOX/petitplanet-resource-map/releases/latest";
        private const string ReleasesAtom =
            "https://github.com/WeskNissenFOX/petitplanet-resource-map/releases.atom";
        private const string ManifestCloudflare =
        "https://840746612.xyz/petitplanet/update.json";
    private const string ManifestCloudflareDl =
        "https://dl.840746612.xyz/update.json";
    private const string ManifestJsDelivr =
            "https://cdn.jsdelivr.net/gh/WeskNissenFOX/petitplanet-resource-map@main/update.json";
        private const string ManifestFastly =
            "https://fastly.jsdelivr.net/gh/WeskNissenFOX/petitplanet-resource-map@main/update.json";
        private const string ManifestGitHubRaw =
            "https://raw.githubusercontent.com/WeskNissenFOX/petitplanet-resource-map/main/update.json";

        public static string CurrentVersion
        {
            get
            {
                var info = typeof(UpdateChecker).Assembly
                    .GetCustomAttribute<AssemblyInformationalVersionAttribute>()?.InformationalVersion;
                if (!string.IsNullOrWhiteSpace(info))
                {
                    var v = info!.Trim();
                    return v.StartsWith("v", StringComparison.OrdinalIgnoreCase) ? v : "v" + v;
                }
                var a = typeof(UpdateChecker).Assembly.GetName().Version;
                return a == null ? "v1.0.6.1" : $"v{a.Major}.{a.Minor}.{a.Build}";
            }
        }

        /// <summary>Returns null when the running version is already current.</summary>
        public static async Task<ReleaseInfo?> CheckAsync()
        {
            using (var http = new HttpClient { Timeout = TimeSpan.FromSeconds(8) })
            {
                http.DefaultRequestHeaders.UserAgent.ParseAdd("PetitPlanetResourceMapLauncher");
                http.DefaultRequestHeaders.Accept.ParseAdd("application/vnd.github+json");

                // Notification-only Cloudflare proxy comes first. It serves
                // update.json only; download_url still points at GitHub, so
                // GitHub / Lanzou remain the download channels.
                var manifest = await FetchManifestAsync(http).ConfigureAwait(false);
                if (manifest != null)
                {
                    if (!IsNewer(manifest.Version, CurrentVersion)) return null;
                    return manifest;
                }

                try
                {
                    using (var resp = await http.GetAsync(LatestReleaseApi).ConfigureAwait(false))
                    {
                        if (!resp.IsSuccessStatusCode)
                            throw new InvalidOperationException("GitHub API 请求失败：" + (int)resp.StatusCode);
                        var json = await resp.Content.ReadAsStringAsync().ConfigureAwait(false);
                        GitHubRelease? release;
                        var serializer = new DataContractJsonSerializer(typeof(GitHubRelease));
                        using (var ms = new System.IO.MemoryStream(System.Text.Encoding.UTF8.GetBytes(json)))
                            release = serializer.ReadObject(ms) as GitHubRelease;
                        if (release == null || string.IsNullOrWhiteSpace(release.TagName))
                            throw new InvalidOperationException("更新信息格式不正确");
                        if (!IsNewer(release.TagName!, CurrentVersion))
                            return null;
                        var asset = release.Assets?.FirstOrDefault(a =>
                            !string.IsNullOrWhiteSpace(a.BrowserDownloadUrl) &&
                            (a.Name ?? "").EndsWith(".zip", StringComparison.OrdinalIgnoreCase) &&
                            (a.Name ?? "").IndexOf("windows-x64", StringComparison.OrdinalIgnoreCase) >= 0)
                            ?? release.Assets?.FirstOrDefault(a =>
                                !string.IsNullOrWhiteSpace(a.BrowserDownloadUrl) &&
                                (a.Name ?? "").EndsWith(".zip", StringComparison.OrdinalIgnoreCase));
                        return BuildInfo(release.TagName!, release.Name, release.Body ?? "",
                            release.HtmlUrl ?? "https://github.com/WeskNissenFOX/petitplanet-resource-map/releases/latest",
                            asset?.BrowserDownloadUrl ?? "");
                    }
                }
                catch (Exception apiEx)
                {
                    // Anonymous GitHub API calls are limited per IP. Fall back
                    // to the public Releases Atom feed, which has no such
                    // per-IP quota and carries the same release notes.
                    var atom = await FetchAtomAsync(http).ConfigureAwait(false);
                    if (atom != null)
                    {
                        if (!IsNewer(atom.Version, CurrentVersion)) return null;
                        return atom;
                    }
                    throw new InvalidOperationException(
                        "Cloudflare 备用更新清单、GitHub API 与 Releases Atom 均无法访问（" + apiEx.Message +
                        "）。请稍后重试或手动打开 Releases / 蓝奏云页面");
                }
            }
        }

        private static ReleaseInfo BuildInfo(string tag, string? name, string body, string htmlUrl,
            string assetUrl = "")
        {
            var lanzou = Regex.Match(body, @"https://(?:[A-Za-z0-9-]+\.)?lanzn\.com/[A-Za-z0-9]+").Value;
            var pass = Regex.Match(body, @"密码\s*[:：]\s*`?([^\s`（）()]+)`?").Groups[1].Value.TrimEnd('。',',',';');
            return new ReleaseInfo
            {
                Version = tag.Trim(),
                Name = string.IsNullOrWhiteSpace(name) ? tag.Trim() : name!,
                Notes = body,
                HtmlUrl = htmlUrl,
                LanzouUrl = lanzou,
                LanzouPassword = pass,
                AssetUrl = assetUrl,
                Summary = BuildSummary(body, tag)
            };
        }

        private static async Task<ReleaseInfo?> FetchAtomAsync(HttpClient http)
        {
            try
            {
                using (var resp = await http.GetAsync(ReleasesAtom).ConfigureAwait(false))
                {
                    if (!resp.IsSuccessStatusCode) return null;
                    var xml = await resp.Content.ReadAsStringAsync().ConfigureAwait(false);
                    var doc = XDocument.Parse(xml);
                    XNamespace ns = "http://www.w3.org/2005/Atom";
                    var entry = doc.Root?.Elements(ns + "entry").FirstOrDefault();
                    if (entry == null) return null;
                    string title = (string?)entry.Element(ns + "title") ?? "";
                    var links = entry.Elements(ns + "link").ToList();
                    string htmlUrl = (string?)links.FirstOrDefault(e => (string?)e.Attribute("rel") == "alternate")
                        ?.Attribute("href") ?? "https://github.com/WeskNissenFOX/petitplanet-resource-map/releases/latest";
                    var tagMatch = Regex.Match(htmlUrl, @"/releases/tag/([^/?#]+)");
                    var tag = tagMatch.Success ? tagMatch.Groups[1].Value : title.Trim();
                    if (string.IsNullOrWhiteSpace(tag)) return null;
                    var html = (string?)entry.Element(ns + "content") ?? "";
                    var body = Regex.Replace(html, @"<br\s*/?>", "\n", RegexOptions.IgnoreCase);
                    body = Regex.Replace(body, @"</p\s*>", "\n\n", RegexOptions.IgnoreCase);
                    body = Regex.Replace(body, @"<li[^>]*>", "- ", RegexOptions.IgnoreCase);
                    body = Regex.Replace(body, @"</li\s*>", "\n", RegexOptions.IgnoreCase);
                    body = Regex.Replace(body, @"</h[1-6]\s*>", "\n", RegexOptions.IgnoreCase);
                    body = Regex.Replace(body, @"<[^>]+>", "");
                    body = WebUtility.HtmlDecode(body).Trim();
                    var assetName = "PetitPlanet-Resource-Map-" + tag + "-windows-x64.zip";
                    var assetUrl = "https://github.com/WeskNissenFOX/petitplanet-resource-map/releases/download/"
                                   + Uri.EscapeDataString(tag) + "/" + Uri.EscapeDataString(assetName);
                    return BuildInfo(tag, title, body, htmlUrl, assetUrl);
                }
            }
            catch
            {
                return null;
            }
        }

        private static async Task<ReleaseInfo?> FetchManifestAsync(HttpClient http)
        {
            var urls = new List<string>();
            var custom = Environment.GetEnvironmentVariable("PP_UPDATE_MANIFEST_URL");
            if (!string.IsNullOrWhiteSpace(custom)) urls.Add(custom!);
            urls.Add(ManifestCloudflare);
            urls.Add(ManifestCloudflareDl);
            urls.Add(ManifestJsDelivr);
            urls.Add(ManifestFastly);
            urls.Add(ManifestGitHubRaw);
            foreach (var url in urls)
            {
                try
                {
                    using (var resp = await http.GetAsync(url).ConfigureAwait(false))
                    {
                        if (!resp.IsSuccessStatusCode) continue;
                        var json = await resp.Content.ReadAsStringAsync().ConfigureAwait(false);
                        var serializer = new DataContractJsonSerializer(typeof(UpdateManifest));
                        UpdateManifest? m;
                        using (var ms = new System.IO.MemoryStream(System.Text.Encoding.UTF8.GetBytes(json)))
                            m = serializer.ReadObject(ms) as UpdateManifest;
                        if (m == null || string.IsNullOrWhiteSpace(m.Version)) continue;
                        var summary = m.Summary == null ? "" : string.Join("\n", m.Summary.Take(10));
                        if (string.IsNullOrWhiteSpace(summary))
                            summary = BuildSummary(m.Notes ?? "", m.Version!);
                        return new ReleaseInfo
                        {
                            Version = m.Version!.Trim(),
                            Name = string.IsNullOrWhiteSpace(m.Name) ? m.Version!.Trim() : m.Name!,
                            Notes = m.Notes ?? "",
                            Summary = summary,
                            HtmlUrl = m.HtmlUrl ?? "https://github.com/WeskNissenFOX/petitplanet-resource-map/releases/latest",
                            AssetUrl = m.DownloadUrl ?? "",
                            LanzouUrl = m.LanzouUrl ?? "",
                            LanzouPassword = m.LanzouPassword ?? ""
                        };
                    }
                }
                catch { }
            }
            return null;
        }

        private static string BuildSummary(string body, string version)
        {
            var lines = (body ?? "").Replace("\r", "").Split('\n');
            var bullets = new List<string>();
            var inSummary = false;
            for (var i = 0; i < lines.Length; i++)
            {
                var line = lines[i].Trim();
                if (Regex.IsMatch(line, @"^#{2,4}\s*更新摘要"))
                {
                    inSummary = true;
                    continue;
                }
                if (inSummary)
                {
                    if (line.StartsWith("#"))
                    {
                        if (bullets.Count > 0) break;
                        continue;
                    }
                    var b = CleanBullet(line);
                    if (!string.IsNullOrWhiteSpace(b)) bullets.Add(b);
                    if (bullets.Count >= 10) break;
                }
            }
            if (bullets.Count == 0)
            {
                var ver = version.TrimStart('v', 'V');
                var inVersion = false;
                foreach (var raw in lines)
                {
                    var line = raw.Trim();
                    if (Regex.IsMatch(line, @"^#{2,4}\s"))
                    {
                        if (inVersion) break;
                        inVersion = Regex.IsMatch(line, @"^#{2,4}\s*(?:v)?" + Regex.Escape(ver) + @"(?:\s|$)");
                        continue;
                    }
                    if (!inVersion) continue;
                    var b = CleanBullet(line);
                    if (!string.IsNullOrWhiteSpace(b)) bullets.Add(b);
                    if (bullets.Count >= 10) break;
                }
            }
            if (bullets.Count == 0)
            {
                foreach (var raw in lines)
                {
                    var b = CleanBullet(raw.Trim());
                    if (!string.IsNullOrWhiteSpace(b)) bullets.Add(b);
                    if (bullets.Count >= 10) break;
                }
            }
            if (bullets.Count == 0)
            {
                foreach (var raw in lines)
                {
                    var line = Regex.Replace(raw.Trim(), @"\s+", " ");
                    if (string.IsNullOrWhiteSpace(line) || line.StartsWith("#")) continue;
                    if (line.Contains("lanzn.com") || line.StartsWith("- GitHub")) continue;
                    bullets.Add(line);
                    if (bullets.Count >= 10) break;
                }
            }
            var result = bullets.Take(10).Select(ShortenBullet).ToList();
            return string.Join("\n", result);
        }

        private static string CleanBullet(string line)
        {
            if (string.IsNullOrWhiteSpace(line)) return "";
            if (!(line.StartsWith("- ") || line.StartsWith("* ") || line.StartsWith("• "))) return "";
            var s = line.Substring(2).Trim();
            s = Regex.Replace(s, @"\s+", " ");
            if (s.StartsWith("下载", StringComparison.OrdinalIgnoreCase) ||
                s.Contains("lanzn.com") || s.Contains("GitHub Release")) return "";
            return s;
        }

        private static string ShortenBullet(string text)
        {
            const int max = 58;
            if (text.Length <= max) return text;
            return text.Substring(0, max - 1) + "…";
        }

        private static bool IsNewer(string remote, string local)
        {
            var a = ParseVersion(remote);
            var b = ParseVersion(local);
            if (a != null && b != null) return a > b;
            return string.Compare(remote.TrimStart('v', 'V'), local.TrimStart('v', 'V'),
                StringComparison.OrdinalIgnoreCase) > 0;
        }

        private static Version? ParseVersion(string text)
        {
            var t = (text ?? "").Trim().TrimStart('v', 'V');
            var dash = t.IndexOfAny(new[] { '-', '+' });
            if (dash >= 0) t = t.Substring(0, dash);
            return Version.TryParse(t, out var v) ? v : null;
        }
    }
}
