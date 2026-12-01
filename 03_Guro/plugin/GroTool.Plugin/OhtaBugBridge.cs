using System;
using System.Linq;
using System.Reflection;
#if ZWCAD
using ZwSoft.ZwCAD.ApplicationServices;
#else
using Autodesk.AutoCAD.ApplicationServices;
#endif

namespace ZwCadPlugin
{
    internal static class OhtaBugBridge
    {
        private static MethodInfo _report;
        private static MethodInfo _log;
        private static MethodInfo _moTab;

        public static bool MoTabGuro()
        {
            try
            {
                if (_moTab == null)
                {
                    Assembly ohta = AppDomain.CurrentDomain.GetAssemblies()
                        .FirstOrDefault(a => string.Equals(a.GetName().Name, "OHTATOOL", StringComparison.OrdinalIgnoreCase));
                    _moTab = ohta?.GetType("OhtaTool.Plugin.OhtaPaletteCommands")
                        ?.GetMethod("ActivateModuleTab", BindingFlags.Public | BindingFlags.Static, null, new[] { typeof(string) }, null);
                }
                if (_moTab == null) return false;
                return _moTab.Invoke(null, new object[] { "guro" }) is bool b && b;
            }
            catch
            {
                return false;
            }
        }

        public static void Log(string nguon, System.Exception ex)
        {
            try
            {
                if (_log == null)
                {
                    Assembly ohta = AppDomain.CurrentDomain.GetAssemblies()
                        .FirstOrDefault(a => string.Equals(a.GetName().Name, "OHTATOOL", StringComparison.OrdinalIgnoreCase));
                    _log = ohta?.GetType("OhtaTool.Plugin.Core.BugLog")
                        ?.GetMethod("Write", BindingFlags.Public | BindingFlags.Static, null, new[] { typeof(string), typeof(System.Exception) }, null);
                }
                _log?.Invoke(null, new object[] { nguon, ex });
            }
            catch
            {
            }
        }

        private static MethodInfo _info;

        public static void Info(string nguon, string dong)
        {
            try
            {
                if (_info == null)
                {
                    Assembly ohta = AppDomain.CurrentDomain.GetAssemblies()
                        .FirstOrDefault(a => string.Equals(a.GetName().Name, "OHTATOOL", StringComparison.OrdinalIgnoreCase));
                    _info = ohta?.GetType("OhtaTool.Plugin.Core.BugLog")
                        ?.GetMethod("Write", BindingFlags.Public | BindingFlags.Static, null, new[] { typeof(string), typeof(string) }, null);
                }
                _info?.Invoke(null, new object[] { nguon, dong });
            }
            catch
            {
            }
        }

        public static void Run(string lenh, Action body)
        {
            try
            {
                body();
            }
            catch (System.Exception ex)
            {
                if (!TryReport(lenh, ex))
                {
                    try
                    {
                        Application.DocumentManager.MdiActiveDocument?.Editor.WriteMessage("\n[GRO] Loi lenh " + lenh + ": " + ex.Message + "\n");
                    }
                    catch
                    {
                    }
                }
            }
        }

        private static bool TryReport(string lenh, System.Exception ex)
        {
            try
            {
                if (_report == null)
                {
                    Assembly ohta = AppDomain.CurrentDomain.GetAssemblies()
                        .FirstOrDefault(a => string.Equals(a.GetName().Name, "OHTATOOL", StringComparison.OrdinalIgnoreCase));
                    _report = ohta?.GetType("OhtaTool.Plugin.Core.BugGuard")
                        ?.GetMethod("ReportException", BindingFlags.Public | BindingFlags.Static, null, new[] { typeof(string), typeof(System.Exception) }, null);
                }
                if (_report == null)
                    return false;
                _report.Invoke(null, new object[] { lenh, ex });
                return true;
            }
            catch
            {
                return false;
            }
        }
    }
}
