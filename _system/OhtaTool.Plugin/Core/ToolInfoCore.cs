using System;
using System.Collections.Generic;
using System.IO;
using System.Text;

namespace OhtaTool.Plugin.Core
{
    public static class ToolInfoCore
    {
        public const string Developer = "A Hùng";
        public const string RepoUrl = "https://github.com/hungna51/OHTA_TOOL";
        public const string InfoTabId = "ohta_info";
        public const string InfoTabTitle = "Info";
        public const string InfoAccentColor = "#455A64";
        public const string ChangelogFileName = "CHANGELOG.md";

        public static int CountLispFiles(ModuleManifest manifest)
        {
            var files = new HashSet<string>(StringComparer.OrdinalIgnoreCase);
            if (manifest?.Tools != null)
            {
                foreach (ToolItem t in manifest.Tools)
                {
                    string f = (t?.LispFile ?? string.Empty).Trim().Replace('\\', '/');
                    while (f.StartsWith("./", StringComparison.Ordinal))
                        f = f.Substring(2);
                    if (f.Length > 0)
                        files.Add(f);
                }
            }
            return files.Count;
        }

        public static int CountCommands(ModuleManifest manifest)
        {
            int n = 0;
            if (manifest?.Tools != null)
            {
                foreach (ToolItem t in manifest.Tools)
                    if (!string.IsNullOrWhiteSpace(t?.Command))
                        n++;
            }
            return n;
        }

        public static string DescribeContents(ModuleManifest manifest) =>
            CountLispFiles(manifest) + " lisp · " + CountCommands(manifest) + " lệnh";

        public static string LatestChangelogEntry(string changelogText, out string version)
        {
            version = string.Empty;
            if (string.IsNullOrEmpty(changelogText))
                return string.Empty;

            var body = new StringBuilder();
            bool inside = false;
            foreach (string raw in changelogText.Replace("\r\n", "\n").Split('\n'))
            {
                string line = raw.TrimEnd();
                if (line.StartsWith("## ", StringComparison.Ordinal))
                {
                    if (inside)
                        break;
                    string head = line.Substring(3).Trim();
                    if (head.StartsWith("v", StringComparison.OrdinalIgnoreCase) && UpdateVersion.IsValid(head.Substring(1)))
                    {
                        inside = true;
                        version = head.Substring(1);
                    }
                    continue;
                }
                if (inside)
                    body.Append(line).Append('\n');
            }
            return body.ToString().Trim();
        }

        public static string ReadLatestChangelogEntry(string rootDir, out string version)
        {
            version = string.Empty;
            try
            {
                string path = Path.Combine(rootDir ?? string.Empty, ChangelogFileName);
                return File.Exists(path) ? LatestChangelogEntry(File.ReadAllText(path, Encoding.UTF8), out version) : string.Empty;
            }
            catch
            {
                return string.Empty;
            }
        }

        public static string DescribeUpdateStatus(UpdateState state, string currentVersion)
        {
            if (state == null || string.IsNullOrWhiteSpace(state.LastCheckDate))
                return "Chưa kiểm tra bản mới lần nào.";

            string prefix = "Kiểm tra gần nhất " + state.LastCheckDate + ": ";
            if (state.Latest == null)
                return prefix + "chưa có bản phát hành trên GitHub.";
            if (UpdateVersion.IsNewer(state.Latest.Version, currentVersion))
                return prefix + "có bản mới v" + state.Latest.Version + ".";
            return prefix + "đang dùng bản mới nhất.";
        }
    }
}
