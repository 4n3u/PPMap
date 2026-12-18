using System.Collections.Generic;
using System.Runtime.Serialization;
using System.Windows.Media;

namespace ResourceMapLauncher
{
    [DataContract]
    public class RecipeCatalogFile
    {
        [DataMember(Name = "count")] public int count { get; set; }
        [DataMember(Name = "entries")] public List<RecipeCatalogEntry>? entries { get; set; }
    }

    [DataContract]
    public class RecipeCatalogEntry
    {
        [DataMember(Name = "id")] public string? id { get; set; }
        [DataMember(Name = "name")] public string? name { get; set; }
        [DataMember(Name = "method")] public string? method { get; set; }
        [DataMember(Name = "quality")] public string? quality { get; set; }
        [DataMember(Name = "ingredients")] public string? ingredients { get; set; }
        [DataMember(Name = "icon")] public string? icon { get; set; }
        [DataMember(Name = "stamina")] public int? stamina { get; set; }
        [DataMember(Name = "flavor")] public string? flavor { get; set; }
        [DataMember(Name = "description")] public string? description { get; set; }
        [DataMember(Name = "difficulty")] public string? difficulty { get; set; }
        [DataMember(Name = "tastetype")] public string? tastetype { get; set; }
    }

    [DataContract]
    public class RecipeStateFile
    {
        [DataMember(Name = "captured_at")] public long captured_at { get; set; }
        [DataMember(Name = "total")] public int total { get; set; }
        [DataMember(Name = "learned_count")] public int learned_count { get; set; }
        [DataMember(Name = "learned")] public List<int>? learned { get; set; }
        [DataMember(Name = "all_ids")] public List<int>? all_ids { get; set; }
    }

    [DataContract]
    public class RecipeCaptureResponse
    {
        [DataMember(Name = "ok")] public bool ok { get; set; }
        [DataMember(Name = "total")] public int total { get; set; }
        [DataMember(Name = "learned")] public int learned { get; set; }
        [DataMember(Name = "error")] public string? error { get; set; }
    }

    public class RecipeCard
    {
        public string Name { get; set; } = "";
        public string Method { get; set; } = "";
        public string QualityLabel { get; set; } = "";
        public string Ingredients { get; set; } = "";
        public string Materials { get; set; } = "";
        public string StaminaText { get; set; } = "";
        public string Flavor { get; set; } = "";
        public string Taste { get; set; } = "";
        public string Difficulty { get; set; } = "";
        public string Description { get; set; } = "";
        public string Badge { get; set; } = "";
        public ImageSource? Icon { get; set; }
        public Brush QualityBrush { get; set; } = Brushes.Gray;
        public Brush CardBackground { get; set; } = Brushes.Transparent;
        public Brush CardBorder { get; set; } = Brushes.Transparent;
        public Brush BadgeBackground { get; set; } = Brushes.Transparent;
        public Brush BadgeForeground { get; set; } = Brushes.Gray;
    }
}
