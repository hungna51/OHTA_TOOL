using System;
using System.IO;
using System.Linq;
using System.Reflection;
using System.Windows;
using System.Windows.Controls;
using OhtaTool.Plugin.Core;
#if ZWCAD
using CadExtensionLoader = ZwSoft.ZwCAD.Runtime.ExtensionLoader;
#elif AUTOCAD
using CadExtensionLoader = Autodesk.AutoCAD.Runtime.ExtensionLoader;
#endif

namespace OhtaTool.Plugin.Views
{
    internal static class DllTabLoader
    {
        private const string TenHam = "TaoGiaoDien";

        private static string ThuMucNenTang =>
#if ZWCAD
            "ZwCAD";
#else
            "AutoCAD";
#endif

        public static FrameworkElement TaoGiaoDien(ModuleManifest manifest, string tenDll, string tenLop, string tenTab)
        {
            try
            {
                string dll = Path.Combine(manifest.DirectoryPath, "bin", ThuMucNenTang, tenDll + ".dll");
                Assembly asm = TimHoacNap(dll, tenDll, tenTab);
                if (asm == null)
                    return null;

                MethodInfo ham = asm.GetType(tenLop)?.GetMethod(TenHam, BindingFlags.Public | BindingFlags.Static);
                if (ham == null)
                {
                    CadCompat.WriteMessage("\n[OHTA TOOL] " + tenDll + ".dll chua co " + tenLop + "." + TenHam +
                                           " (ban cu?) -> tab " + tenTab + " dung danh sach nut.\n");
                    return null;
                }

                var view = ham.Invoke(null, new object[]
                {
                    manifest.DisplayTitle, manifest.Description, manifest.AccentColor, manifest.DirectoryPath
                }) as FrameworkElement;
                return view == null ? null : new CuonHo(view);
            }
            catch (Exception ex)
            {
                OhtaTool.Plugin.Core.BugLog.Write("OHTA/DllTabLoader", ex);
                Exception goc = ex is TargetInvocationException tie && tie.InnerException != null ? tie.InnerException : ex;
                CadCompat.WriteMessage("\n[OHTA TOOL] Khong dung duoc tab " + tenTab + " tu " + tenDll + ".dll: " + goc.Message +
                                       " -> dung danh sach nut.\n");
                return null;
            }
        }

        private static Assembly TimHoacNap(string dll, string tenDll, string tenTab)
        {
            if (string.Equals(tenDll, "GROTOOL", StringComparison.OrdinalIgnoreCase))
                CanhBaoGuroCu();

            Assembly daNap = AppDomain.CurrentDomain.GetAssemblies()
                .FirstOrDefault(a => string.Equals(a.GetName().Name, tenDll, StringComparison.OrdinalIgnoreCase));
            if (daNap != null)
                return daNap;

            if (!File.Exists(dll))
            {
                CadCompat.WriteMessage("\n[OHTA TOOL] Khong thay " + dll + " -> tab " + tenTab + " dung danh sach nut.\n");
                return null;
            }

            BugLog.Write("DLL", tenDll + " chua NETLOAD -> nap bang ExtensionLoader: " + dll);
            CadExtensionLoader.Load(dll);
            return AppDomain.CurrentDomain.GetAssemblies()
                .FirstOrDefault(a => string.Equals(a.GetName().Name, tenDll, StringComparison.OrdinalIgnoreCase))
                ?? Assembly.LoadFrom(dll);
        }

        private static void CanhBaoGuroCu()
        {
            Assembly cu = AppDomain.CurrentDomain.GetAssemblies().FirstOrDefault(a =>
                string.Equals(a.GetName().Name, "GROZWCAD", StringComparison.OrdinalIgnoreCase) ||
                string.Equals(a.GetName().Name, "ZwCadPlugin", StringComparison.OrdinalIgnoreCase));
            if (cu == null) return;
            string noi;
            try { noi = cu.Location; } catch { noi = cu.GetName().Name; }
            BugLog.Write("DLL", "DLL GURO CU dang nap (trung ham GRO_NET_* voi GROTOOL): " + noi);
            CadCompat.WriteMessage("\n*** [OHTA TOOL] DLL GURO CU dang nap: " + noi +
                                   "\n*** Lenh GRO se loi 'undefined function'. Go APPLOAD -> Startup Suite (Contents...) -> xoa dong" +
                                   " 'Guro ZWCAD(gro).lsp', roi dong va mo lai CAD.\n");
        }

        private sealed class CuonHo : ContentControl, IOhtaScrollableTabView
        {
            private readonly MethodInfo _cuon;
            private readonly object _view;

            public CuonHo(FrameworkElement view)
            {
                _view = view;
                _cuon = view.GetType().GetMethod("ScrollByMouseWheel", new[] { typeof(int) });
                Content = view;
            }

            public void ScrollByMouseWheel(int wheelDelta)
            {
                try { _cuon?.Invoke(_view, new object[] { wheelDelta }); }
                catch { }
            }
        }
    }
}
