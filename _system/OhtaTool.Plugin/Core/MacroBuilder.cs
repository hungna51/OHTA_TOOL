using System;
using System.IO;

namespace OhtaTool.Plugin.Core
{
    public static class MacroBuilder
    {
        public static string ToLispSafePath(string path)
        {
            if (string.IsNullOrWhiteSpace(path))
                return string.Empty;

            return path.Trim().Replace('\\', '/').Replace("\"", "\\\"");
        }

        public static string BuildLoadLispExpression(string moduleDirectory, string relativeLispFile)
        {
            if (string.IsNullOrWhiteSpace(moduleDirectory) || string.IsNullOrWhiteSpace(relativeLispFile))
                return string.Empty;

            string fullPath = Path.IsPathRooted(relativeLispFile)
                ? relativeLispFile
                : Path.Combine(moduleDirectory, relativeLispFile);

            string safePath = ToLispSafePath(fullPath);
            return "(if (findfile \"" + safePath + "\") (load \"" + safePath + "\"))";
        }

        public static string BuildToolMacro(string moduleDirectory, ToolItem tool)
        {
            if (tool == null || string.IsNullOrWhiteSpace(tool.Command))
                return string.Empty;

            string rawCmd = tool.Command.Trim();
            string loadExpr = BuildLoadLispExpression(moduleDirectory, tool.LispFile);

            if (rawCmd.StartsWith("^C^C", StringComparison.OrdinalIgnoreCase))
            {
                string body = rawCmd.Substring(4).TrimStart();
                if (!string.IsNullOrEmpty(loadExpr))
                    return "\x03\x03" + loadExpr + " " + body + "\n";
                return "\x03\x03" + body + "\n";
            }

            if (!string.IsNullOrEmpty(loadExpr))
            {
                return "\x03\x03" + loadExpr + " " + rawCmd + "\n";
            }

            return "\x03\x03" + rawCmd + "\n";
        }
    }
}

