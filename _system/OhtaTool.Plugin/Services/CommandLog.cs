using System;
using System.Collections.Generic;
using System.IO;
using OhtaTool.Plugin.Core;

namespace OhtaTool.Plugin.Services
{
    public static class CommandLog
    {
        private static readonly HashSet<CadDocument> Hooked = new HashSet<CadDocument>();

        public static void Hook()
        {
            try
            {
                AppDomain.CurrentDomain.AssemblyLoad += (s, e) =>
                {
                    try
                    {
                        if (e.LoadedAssembly.IsDynamic)
                            return;
                        string loc = e.LoadedAssembly.Location;
                        string win = Environment.GetFolderPath(Environment.SpecialFolder.Windows);
                        if (string.IsNullOrEmpty(loc) || loc.StartsWith(win, StringComparison.OrdinalIgnoreCase))
                            return;
                        BugLog.Write("DLL", "nap " + e.LoadedAssembly.GetName().Name + " v" + e.LoadedAssembly.GetName().Version + ": " + loc);
                    }
                    catch
                    {
                    }
                };
                CadApp.DocumentManager.DocumentCreated += (s, e) => Attach(e.Document);
                foreach (CadDocument d in CadApp.DocumentManager)
                    Attach(d);
            }
            catch (Exception ex)
            {
                BugLog.Write("LOG", ex);
            }
        }

        private static string RegistryDump(string subKey)
        {
            try
            {
                using (Microsoft.Win32.RegistryKey k = Microsoft.Win32.Registry.CurrentUser.OpenSubKey(subKey))
                {
                    if (k == null)
                        return "(chua co " + subKey + ")";
                    var parts = new List<string>();
                    foreach (string n in k.GetValueNames())
                        parts.Add(n + "=" + k.GetValue(n));
                    return string.Join("; ", parts);
                }
            }
            catch (Exception ex)
            {
                return "(khong doc duoc: " + ex.Message + ")";
            }
        }

        private static void Attach(CadDocument doc)
        {
            if (doc == null || !Hooked.Add(doc))
                return;
            try
            {
                string ten = Path.GetFileName(doc.Name ?? "");
                BugLog.Write("CAD", "ban ve: " + ten);
                doc.CommandWillStart += (s, e) => BugLog.Write("CAD", "lenh " + e.GlobalCommandName + "  [" + ten + "]");
                doc.CommandCancelled += (s, e) => BugLog.Write("CAD", "lenh " + e.GlobalCommandName + " bi huy");
                doc.CommandFailed += (s, e) => BugLog.Write("CAD", "lenh " + e.GlobalCommandName + " LOI");
                doc.LispWillStart += (s, e) =>
                {
                    BugLog.Write("CAD", "lisp " + e.FirstLine + "  [" + ten + "]");
                    if ((e.FirstLine ?? "").IndexOf("GROCHAY", StringComparison.OrdinalIgnoreCase) >= 0)
                        BugLog.Write("GRO", "cai dat " + RegistryDump(@"Software\OFT_Lisp\GRO"));
                };
                doc.BeginDocumentClose += (s, e) => Hooked.Remove(doc);
            }
            catch (Exception ex)
            {
                BugLog.Write("LOG", ex);
            }
        }
    }
}
