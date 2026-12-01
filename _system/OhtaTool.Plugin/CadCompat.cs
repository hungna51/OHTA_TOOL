#if ZWCAD
global using CadApp = ZwSoft.ZwCAD.ApplicationServices.Application;
global using CadDocument = ZwSoft.ZwCAD.ApplicationServices.Document;
global using CadPreTranslateEventArgs = ZwSoft.ZwCAD.ApplicationServices.PreTranslateMessageEventArgs;
global using ResultBuffer = ZwSoft.ZwCAD.DatabaseServices.ResultBuffer;
global using IExtensionApplication = ZwSoft.ZwCAD.Runtime.IExtensionApplication;
global using ExtensionApplicationAttribute = ZwSoft.ZwCAD.Runtime.ExtensionApplicationAttribute;
global using CommandClassAttribute = ZwSoft.ZwCAD.Runtime.CommandClassAttribute;
global using CommandMethodAttribute = ZwSoft.ZwCAD.Runtime.CommandMethodAttribute;
global using LispFunctionAttribute = ZwSoft.ZwCAD.Runtime.LispFunctionAttribute;
global using PaletteSet = ZwSoft.ZwCAD.Windows.PaletteSet;
global using PaletteSetStyles = ZwSoft.ZwCAD.Windows.PaletteSetStyles;
global using DockSides = ZwSoft.ZwCAD.Windows.DockSides;
#elif AUTOCAD
global using CadApp = Autodesk.AutoCAD.ApplicationServices.Application;
global using CadDocument = Autodesk.AutoCAD.ApplicationServices.Document;
global using CadPreTranslateEventArgs = Autodesk.AutoCAD.ApplicationServices.PreTranslateMessageEventArgs;
global using ResultBuffer = Autodesk.AutoCAD.DatabaseServices.ResultBuffer;
global using IExtensionApplication = Autodesk.AutoCAD.Runtime.IExtensionApplication;
global using ExtensionApplicationAttribute = Autodesk.AutoCAD.Runtime.ExtensionApplicationAttribute;
global using CommandClassAttribute = Autodesk.AutoCAD.Runtime.CommandClassAttribute;
global using CommandMethodAttribute = Autodesk.AutoCAD.Runtime.CommandMethodAttribute;
global using LispFunctionAttribute = Autodesk.AutoCAD.Runtime.LispFunctionAttribute;
global using PaletteSet = Autodesk.AutoCAD.Windows.PaletteSet;
global using PaletteSetStyles = Autodesk.AutoCAD.Windows.PaletteSetStyles;
global using DockSides = Autodesk.AutoCAD.Windows.DockSides;
#endif

using System;
using System.IO;
using System.Reflection;
using Microsoft.Win32;
using OhtaTool.Plugin.Core;

namespace OhtaTool.Plugin
{
    public static class CadCompat
    {
        public const string RegistrySubKey = @"Software\OFT_Lisp\OhtaTool";

        public static string PlatformName =>
#if ZWCAD
            "ZWCAD 2026 (.NET 4.8)";
#elif AUTOCAD
            "AutoCAD (.NET 10.0)";
#else
            "CAD";
#endif

        public static CadDocument ActiveDocument =>
            CadApp.DocumentManager?.MdiActiveDocument;

        public static IDisposable LockActiveDocument()
        {
            return ActiveDocument?.LockDocument();
        }

        public static bool? ShowModalDialog(System.Windows.Window window)
        {
            if (window == null)
                return null;

            try
            {
                return CadApp.ShowModalWindow(window);
            }
            catch
            {
                return window.ShowDialog();
            }
        }

        public static void WriteMessage(string message)
        {
            try
            {
                ActiveDocument?.Editor?.WriteMessage(message);
            }
            catch
            {
            }
        }

        public static void SendCommand(string macro)
        {
            if (string.IsNullOrWhiteSpace(macro))
                return;

            try
            {
                CadDocument doc = ActiveDocument;
                if (doc == null)
                {
                    CadApp.ShowAlertDialog("Vui lòng mở ít nhất một bản vẽ trước khi chạy công cụ.");
                    return;
                }

                doc.SendStringToExecute(macro, true, false, true);
            }
            catch (System.Exception ex)
            {
                OhtaTool.Plugin.Core.BugLog.Write("OHTA/CadCompat", ex);
                WriteMessage("\n[OHTA TOOL] Lỗi gửi lệnh CAD: " + ex.Message + "\n");
            }
        }

        public static string GetRootDirectory()
        {
            string regRoot = null;
            try
            {
                using (RegistryKey key = Registry.CurrentUser.OpenSubKey(RegistrySubKey, writable: false))
                {
                    regRoot = key?.GetValue("RootDir") as string;
                }
            }
            catch
            {
            }

            string asmPath = null;
            try
            {
                asmPath = Assembly.GetExecutingAssembly().Location;
            }
            catch
            {
            }

            string fromAsm = ModuleDiscovery.ResolveRootDirectory(asmPath, null);
            if (!string.IsNullOrEmpty(fromAsm))
                return fromAsm;

            return ModuleDiscovery.ResolveRootDirectory(asmPath, regRoot);
        }
    }
}
