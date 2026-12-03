using System;
using System.Collections.Generic;
using System.Runtime.Serialization;

namespace OhtaTool.Plugin.Core
{
    [DataContract]
    public sealed class ModuleManifest
    {
        [DataMember(Name = "id", IsRequired = false)]
        public string Id { get; set; }

        [DataMember(Name = "enabled", IsRequired = false)]
        public bool? Enabled { get; set; }

        [DataMember(Name = "adminOnly", IsRequired = false)]
        public bool? AdminOnly { get; set; }

        [DataMember(Name = "order", IsRequired = false)]
        public int? Order { get; set; }

        [DataMember(Name = "tabTitle", IsRequired = false)]
        public string TabTitle { get; set; }

        [DataMember(Name = "title", IsRequired = false)]
        public string Title { get; set; }

        [DataMember(Name = "description", IsRequired = false)]
        public string Description { get; set; }

        [DataMember(Name = "version", IsRequired = false)]
        public string Version { get; set; }

        [DataMember(Name = "stage", IsRequired = false)]
        public string Stage { get; set; }

        [DataMember(Name = "accentColor", IsRequired = false)]
        public string AccentColor { get; set; }

        [DataMember(Name = "startupLisp", IsRequired = false)]
        public List<string> StartupLisp { get; set; }

        [DataMember(Name = "tools", IsRequired = false)]
        public List<ToolItem> Tools { get; set; }

        [DataMember(Name = "groups", IsRequired = false)]
        public List<string> Groups { get; set; }

        public string FolderName { get; set; }
        public string DirectoryPath { get; set; }
        public string ReadmePath { get; set; }
        public string RulesDirectoryPath { get; set; }
        public bool HasManifestFile { get; set; }
        public string LoadWarning { get; set; }

        public bool IsEnabled => Enabled ?? true;
        public bool IsAdminOnly => AdminOnly ?? false;
        public int EffectiveOrder => Order ?? 1000;

        public string VersionLabel
        {
            get
            {
                string v = (Version ?? string.Empty).Trim();
                if (v.Length == 0)
                    return string.Empty;
                if (!v.StartsWith("v", StringComparison.OrdinalIgnoreCase))
                    v = "v" + v;
                string stage = (Stage ?? string.Empty).Trim();
                return stage.Length == 0 ? v : v + " (" + stage + ")";
            }
        }

        public string DisplayTitle
        {
            get
            {
                string label = VersionLabel;
                string title = (Title ?? string.Empty).Trim();
                if (label.Length == 0)
                    return title;
                return title.Length == 0 ? label : title + " · " + label;
            }
        }
    }

    [DataContract]
    public sealed class ToolItem
    {
        [DataMember(Name = "id", IsRequired = false)]
        public string Id { get; set; }

        [DataMember(Name = "category", IsRequired = false)]
        public string Category { get; set; }

        [DataMember(Name = "name", IsRequired = false)]
        public string Name { get; set; }

        [DataMember(Name = "badge", IsRequired = false)]
        public string Badge { get; set; }

        [DataMember(Name = "command", IsRequired = false)]
        public string Command { get; set; }

        [DataMember(Name = "lispFile", IsRequired = false)]
        public string LispFile { get; set; }

        [DataMember(Name = "description", IsRequired = false)]
        public string Description { get; set; }

        [DataMember(Name = "icon", IsRequired = false)]
        public string Icon { get; set; }

        [DataMember(Name = "locked", IsRequired = false)]
        public bool? Locked { get; set; }

        public bool IsLocked => Locked ?? false;
    }
}

