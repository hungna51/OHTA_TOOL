using System;
using System.Collections.Generic;
using System.Threading.Tasks;
using OhtaTool.Plugin.Core;
using OhtaTool.Plugin.Services;
using OhtaTool.Plugin.Views;

[assembly: CommandClass(typeof(OhtaTool.Plugin.BugCommands))]

namespace OhtaTool.Plugin
{
    public sealed class BugCommands
    {
        public static string AutoFile =>
            System.IO.Path.Combine(Environment.GetEnvironmentVariable("TEMP") ?? System.IO.Path.GetTempPath(), "ohta_bug_auto.txt");

        [CommandMethod("OHTABUGAUTO")]
        public static void CmdBugAuto()
        {
            try
            {
                string path = AutoFile;
                if (!System.IO.File.Exists(path))
                    return;
                string text = System.IO.File.ReadAllText(path, System.Text.Encoding.UTF8);
                System.IO.File.Delete(path);
                int nl = text.IndexOf('\n');
                string nguon = (nl > 0 ? text.Substring(0, nl) : "LISP").Trim();
                string loi = (nl > 0 ? text.Substring(nl + 1) : text).Trim();
                BugGuard.ReportLispError(nguon.Length == 0 ? "LISP" : nguon, loi);
            }
            catch (Exception ex)
            {
                BugLog.Write("BUG", ex);
            }
        }

        [CommandMethod("OHTABUG")]
        public static void CmdBugReport() => OpenForm(OhtaPaletteCommands.CurrentTabTitle() ?? "OHTA");

        public static void OpenForm(string tabLenh)
        {
            byte[] anh = CadScreenshot.CaptureMainWindowJpeg();
            BugLog.Write("BUG", "mo form bao loi (" + tabLenh + ")");
            BugReportWindow.Show(tabLenh, null, null, anh);
        }

        public static void WireGuard()
        {
            BugGuard.Capture = CadScreenshot.CaptureMainWindowJpeg;
            BugGuard.AskUser = (nguon, loi) => System.Windows.MessageBox.Show(
                "Lệnh " + nguon + " gặp lỗi:\n\n" + loi + "\n\nGửi báo lỗi cho admin (kèm ảnh cửa sổ CAD và nhật ký)?",
                "OHTA TOOL — Gặp lỗi", System.Windows.MessageBoxButton.YesNo, System.Windows.MessageBoxImage.Warning)
                == System.Windows.MessageBoxResult.Yes;
            BugGuard.ShowForm = BugReportWindow.Show;
            BugGuard.Notify = CadCompat.WriteMessage;
            BugSender.Init();
            CommandLog.Hook();
        }

        [LispFunction("OHTA_NET_BUG_AUTO")]
        public static object OhtaNetBugAuto(ResultBuffer rb)
        {
            List<string> args = StringArgs(rb);
            BugGuard.ReportLispError(args.Count > 0 && args[0].Length > 0 ? args[0] : "LISP", args.Count > 1 ? args[1] : "");
            return true;
        }

        [LispFunction("OHTA_NET_LOG")]
        public static object OhtaNetLog(ResultBuffer rb)
        {
            List<string> args = StringArgs(rb);
            BugLog.Write(args.Count > 0 ? args[0] : "", args.Count > 1 ? args[1] : "");
            return true;
        }

        internal static List<string> StringArgs(ResultBuffer rb)
        {
            var list = new List<string>();
            if (rb != null)
                foreach (var tv in rb.AsArray())
                    list.Add(tv.Value as string ?? tv.Value?.ToString() ?? "");
            return list;
        }
    }
}
