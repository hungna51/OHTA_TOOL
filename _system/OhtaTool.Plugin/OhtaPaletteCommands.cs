using System;
using System.Collections.Generic;
using System.Drawing;
using System.IO;
using System.Runtime.InteropServices;
using System.Windows;
using System.Windows.Forms;
using System.Windows.Forms.Integration;
using OhtaTool.Plugin.Core;
using OhtaTool.Plugin.Views;

[assembly: ExtensionApplication(typeof(OhtaTool.Plugin.OhtaPaletteCommands))]
[assembly: CommandClass(typeof(OhtaTool.Plugin.OhtaPaletteCommands))]

namespace OhtaTool.Plugin
{
    public sealed class OhtaPaletteCommands : IExtensionApplication
    {
        private sealed class HostedModuleTab
        {
            public ModuleManifest Manifest { get; set; }
            public ElementHost Host { get; set; }
            public FrameworkElement View { get; set; }
        }

        private static readonly Guid PaletteGuid = new Guid("9B41E7C2-63F0-4D5A-8B1E-2F709A4C8D11");
        private static PaletteSet _paletteSet;
        private static readonly List<HostedModuleTab> _hostedTabs = new List<HostedModuleTab>();
        private static bool _mouseWheelHooked;

        public void Initialize()
        {
            try
            {
                BugCommands.WireGuard();
                OhtaUpdateCommands.OnInitialize();
                HookAutoLoadLisp();
                try { BugLog.Write("PHIEN", "===== Nap OHTATOOL.dll =====" + Environment.NewLine + Services.BugContext.Describe().info.TrimEnd()); }
                catch (Exception ex) { BugLog.Write("PHIEN", ex); }
                CadCompat.WriteMessage(
                    $"\n[OHTA TOOL] Đã nạp OHTATOOL.dll v{OhtaUpdateCommands.LoadedVersion} cho {CadCompat.PlatformName}. Gõ lệnh OHTA để mở Tool Palettes.\n");
            }
            catch
            {
            }
        }

        public void Terminate()
        {
            if (_mouseWheelHooked)
            {
                try { CadApp.PreTranslateMessage -= OnPreTranslateMessage; } catch { }
                _mouseWheelHooked = false;
            }

            ClearHostedTabs();

            if (_paletteSet != null)
            {
                try
                {
                    _paletteSet.Visible = false;
                    _paletteSet.Dispose();
                }
                catch { }
                _paletteSet = null;
            }
        }


        [CommandMethod("OHTA")]
        [CommandMethod("OHTA_OPEN")]
        [CommandMethod("OHTAPALETTE")]
        public static void CmdOpenOhtaPalette()
        {
            BugGuard.Run("OHTA", () =>
            {
                ShowOrBuildPalette(forceRebuild: false);
            });
        }

        [LispFunction("OHTA_NET_OPEN")]
        public static object LispOpenOhtaPalette(ResultBuffer rb)
        {
            return ShowOrBuildPalette(forceRebuild: false) ? (object)true : null;
        }

        [CommandMethod("FN")]
        public static void CmdOpenFnameTab()
        {
            BugGuard.Run("FN", () =>
            {
                ActivateModuleTab("fname");
            });
        }

        [CommandMethod("OI")]
        public static void CmdOpenPrintTab()
        {
            BugGuard.Run("OI", () =>
            {
                ActivateModuleTab("print");
            });
        }

        [CommandMethod("CSV")]
        public static void CmdOpenCsvTab()
        {
            BugGuard.Run("CSV", () =>
            {
                if (ActivateModuleTab("csv"))
                    CadCompat.ActiveDocument?.SendStringToExecute("CSVTHIETLAP\n", true, false, false);
            });
        }

        [LispFunction("OHTA_NET_TAB")]
        public static object LispActivateModuleTab(ResultBuffer rb)
        {
            string id = null;
            if (rb != null)
                foreach (var tv in rb.AsArray())
                {
                    id = tv.Value as string;
                    break;
                }
            return !string.IsNullOrWhiteSpace(id) && ActivateModuleTab(id.Trim()) ? (object)true : null;
        }

        public static string CurrentTabTitle()
        {
            try
            {
                if (_paletteSet == null || !_paletteSet.Visible)
                    return null;
                HostedModuleTab tab = _hostedTabs.Find(t => t.Host != null && t.Host.Visible);
                return tab == null ? null : tab.Manifest?.TabTitle ?? ToolInfoCore.InfoTabTitle;
            }
            catch
            {
                return null;
            }
        }

        public static bool ActivateModuleTab(string moduleId)
        {
            if (!ShowOrBuildPalette(forceRebuild: false))
                return false;

            int index = _hostedTabs.FindIndex(t => string.Equals(t.Manifest?.Id, moduleId, StringComparison.OrdinalIgnoreCase));
            if (index < 0)
            {
                CadCompat.WriteMessage($"\n[OHTA TOOL] Không tìm thấy tab '{moduleId}' — gõ OHTARELOAD để nạp lại danh sách tab.\n");
                return false;
            }

            try { _paletteSet.Activate(index); } catch { }
            return true;
        }

        [CommandMethod("OHTARELOAD")]
        [CommandMethod("OHTA_RELOAD")]
        public static void CmdReloadOhtaPalette()
        {
            BugGuard.Run("OHTARELOAD", () =>
            {
                ShowOrBuildPalette(forceRebuild: true);
            });
        }

        [LispFunction("OHTA_NET_RELOAD")]
        public static object LispReloadOhtaPalette(ResultBuffer rb)
        {
            return ShowOrBuildPalette(forceRebuild: true) ? (object)true : null;
        }

        [CommandMethod("OHTACLOSE")]
        [CommandMethod("OHTA_CLOSE")]
        public static void CmdToggleClosePalette()
        {
            BugGuard.Run("OHTACLOSE", () =>
            {
                if (_paletteSet == null)
                {
                    ShowOrBuildPalette(forceRebuild: false);
                    return;
                }

                _paletteSet.Visible = !_paletteSet.Visible;
                if (_paletteSet.Visible)
                    UnrollIfAutoHidden();
            });
        }

        [LispFunction("OHTA_NET_CLOSE")]
        public static object LispClosePalette(ResultBuffer rb)
        {
            CmdToggleClosePalette();
            return true;
        }

        [CommandMethod("OHTAINFO")]
        [CommandMethod("OHTA_INFO")]
        public static void CmdShowInfo()
        {
            BugGuard.Run("OHTAINFO", () =>
            {
                string root = CadCompat.GetRootDirectory() ?? "(Không tìm thấy)";
                bool isAdmin = Services.FnameSheetWriter.IsAdminMachine();
                List<ModuleManifest> modules = Directory.Exists(root)
                    ? ModuleDiscovery.DiscoverModules(root, includeAdminOnly: isAdmin)
                    : new List<ModuleManifest>();

                CadCompat.WriteMessage("\n================ OHTA TOOL INFO ================\n");
                CadCompat.WriteMessage($"  Nhà phát triển: {ToolInfoCore.Developer}\n");
                CadCompat.WriteMessage($"  Phiên bản    : v{OhtaUpdateCommands.LoadedVersion} (OHTAUPDATE: kiểm tra bản mới)\n");
                CadCompat.WriteMessage($"  Nền tảng CAD : {CadCompat.PlatformName}\n");
                CadCompat.WriteMessage($"  Thư mục gốc  : {root}\n");
                CadCompat.WriteMessage($"  Số Tab nhóm  : {modules.Count}\n");
                for (int i = 0; i < modules.Count; i++)
                {
                    ModuleManifest m = modules[i];
                    string version = m.VersionLabel.Length == 0 ? "" : " " + m.VersionLabel;
                    CadCompat.WriteMessage($"    [{i + 1}] {m.TabTitle}{version} ({m.FolderName}) -> {ToolInfoCore.DescribeContents(m)}\n");
                }
                CadCompat.WriteMessage("================================================\n");
            });
        }

        [LispFunction("OHTA_NET_INFO")]
        public static object LispShowInfo(ResultBuffer rb)
        {
            CmdShowInfo();
            return true;
        }


        private static string PaletteTitle => "OHTA TOOL v" + OhtaUpdateCommands.LoadedVersion;

        public static bool ShowOrBuildPalette(bool forceRebuild)
        {
            try
            {
                string rootDir = CadCompat.GetRootDirectory();
                if (string.IsNullOrWhiteSpace(rootDir) || !Directory.Exists(rootDir))
                {
                    CadApp.ShowAlertDialog(
                        "Không xác định được thư mục gốc OHTA_TOOL!\nHãy nạp từ file OHTA_TOOL\\OHTA_Loader.lsp.");
                    return false;
                }

                bool createdNew = false;
                if (_paletteSet == null)
                {
                    _paletteSet = new PaletteSet(PaletteTitle, "OHTA", PaletteGuid)
                    {
                        Style = PaletteSetStyles.ShowAutoHideButton |
                                PaletteSetStyles.ShowCloseButton |
                                PaletteSetStyles.ShowPropertiesMenu |
                                PaletteSetStyles.Snappable |
                                PaletteSetStyles.ShowTabForSingle |
                                PaletteSetStyles.PauseAutoRollupForChildModalDialog,
                        MinimumSize = new System.Drawing.Size(340, 440),
                        Size = new System.Drawing.Size(380, 660),
                        Dock = DockSides.Right
                    };

                    EnsureMouseWheelHook();
                    createdNew = true;
                }

                if (createdNew || forceRebuild || _hostedTabs.Count == 0)
                {
                    RebuildModuleTabs(rootDir);
                }

                _paletteSet.Visible = true;
                if (_paletteSet.Name != PaletteTitle)
                    _paletteSet.Name = PaletteTitle;
                UnrollIfAutoHidden();
                OhtaTool.Plugin.Services.BugSender.Kick();

                if (forceRebuild)
                {
                    CadCompat.WriteMessage(
                        $"\n[OHTA TOOL] Đã làm mới danh sách Tab ({_hostedTabs.Count} mục con từ '{rootDir}').\n");
                }

                return true;
            }
            catch (System.Exception ex)
            {
                OhtaTool.Plugin.Core.BugLog.Write("OHTA/OhtaPaletteCommands", ex);
                CadCompat.WriteMessage($"\n[OHTA TOOL] Lỗi mở Tool Palettes: {ex.Message}\n{ex.StackTrace}\n");
                CadApp.ShowAlertDialog("Lỗi khi mở OHTA TOOL Palette:\n" + ex.Message);
                return false;
            }
        }

        private static void RebuildModuleTabs(string rootDir)
        {
            if (_paletteSet == null)
                return;

            while (_paletteSet.Count > 0)
            {
                _paletteSet.Remove(_paletteSet.Count - 1);
            }
            ClearHostedTabs();

            bool isAdmin = Services.FnameSheetWriter.IsAdminMachine();
            List<ModuleManifest> modules = ModuleDiscovery.DiscoverModules(rootDir, includeAdminOnly: isAdmin);
            if (modules.Count == 0)
            {
                modules.Add(new ModuleManifest
                {
                    Id = "empty_placeholder",
                    FolderName = "OHTA_TOOL",
                    DirectoryPath = rootDir,
                    ReadmePath = Path.Combine(rootDir, "README.md"),
                    RulesDirectoryPath = Path.Combine(rootDir, "rules"),
                    TabTitle = "Hướng Dẫn",
                    Title = "Chưa Có Thư Mục Mục Con",
                    Description = "Hãy nhân bản thư mục _Template_Module thành 01_Ten_Nhom rồi bấm ⟳ để tạo Tab đầu tiên.",
                    AccentColor = "#455A64",
                    Tools = new List<ToolItem>()
                });
            }

            foreach (ModuleManifest module in modules)
            {
                string moduleId = module.Id;
                FrameworkElement view = ModuleViewRegistry.CreateView(
                    module,
                    () =>
                    {
                        if (ShowOrBuildPalette(forceRebuild: true))
                            ActivateModuleTab(moduleId);
                    });

                var host = new ElementHost
                {
                    Dock = DockStyle.Fill,
                    Child = view
                };

                _paletteSet.Add(module.TabTitle, host);
                _hostedTabs.Add(new HostedModuleTab
                {
                    Manifest = module,
                    Host = host,
                    View = view
                });

                LoadStartupLispFiles(module);
            }

            AddInfoTab(modules, rootDir);

            if (_paletteSet.Count > 0)
            {
                try { _paletteSet.Activate(0); } catch { }
            }
        }

        private static void AddInfoTab(List<ModuleManifest> modules, string rootDir)
        {
            try
            {
                var view = new InfoTabControl(
                    modules,
                    OhtaUpdateCommands.LoadedVersion,
                    UpdateVersion.ReadInstalled(rootDir),
                    CadCompat.PlatformName,
                    rootDir,
                    OhtaUpdateCommands.DescribeStatus,
                    OhtaUpdateCommands.CmdUpdateNow,
                    OhtaUpdateCommands.CmdRollback,
                    () => BugCommands.OpenForm(ToolInfoCore.InfoTabTitle));

                var host = new ElementHost { Dock = DockStyle.Fill, Child = view };
                _paletteSet.Add(ToolInfoCore.InfoTabTitle, host);
                _hostedTabs.Add(new HostedModuleTab
                {
                    Manifest = new ModuleManifest
                    {
                        Id = ToolInfoCore.InfoTabId,
                        TabTitle = ToolInfoCore.InfoTabTitle,
                        Title = "OHTA TOOL",
                        AccentColor = ToolInfoCore.InfoAccentColor,
                        DirectoryPath = rootDir,
                        Tools = new List<ToolItem>()
                    },
                    Host = host,
                    View = view
                });
            }
            catch (System.Exception ex)
            {
                OhtaTool.Plugin.Core.BugLog.Write("OHTA/OhtaPaletteCommands", ex);
                CadCompat.WriteMessage("\n[OHTA TOOL] Khong dung duoc tab Info: " + ex.Message + "\n");
            }
        }

        private static readonly HashSet<CadDocument> _autoLispDocs = new HashSet<CadDocument>();
        private static bool _autoLispHooked;

        private static void HookAutoLoadLisp()
        {
            if (_autoLispHooked || CadApp.DocumentManager == null)
                return;
            _autoLispHooked = true;
            try
            {
                CadApp.DocumentManager.DocumentCreated += (s, e) => AutoLoadLisp(e.Document);
                CadApp.DocumentManager.DocumentToBeDestroyed += (s, e) => _autoLispDocs.Remove(e.Document);

                EventHandler idle = null;
                idle = (s, e) =>
                {
                    CadApp.Idle -= idle;
                    foreach (CadDocument d in CadApp.DocumentManager)
                        AutoLoadLisp(d);
                };
                CadApp.Idle += idle;
            }
            catch (System.Exception ex)
            {
                BugLog.Write("OHTA/AutoLoadLisp", ex);
            }
        }

        private static void AutoLoadLisp(CadDocument doc)
        {
            if (doc == null || !_autoLispDocs.Add(doc))
                return;
            try
            {
                string rootDir = CadCompat.GetRootDirectory();
                if (string.IsNullOrWhiteSpace(rootDir) || !Directory.Exists(rootDir))
                    return;
                foreach (ModuleManifest module in ModuleDiscovery.DiscoverModules(rootDir))
                    LoadStartupLispFiles(module, doc);
            }
            catch (System.Exception ex)
            {
                BugLog.Write("OHTA/AutoLoadLisp", ex);
            }
        }

        private static void LoadStartupLispFiles(ModuleManifest module, CadDocument doc = null)
        {
            if (module?.StartupLisp == null || module.StartupLisp.Count == 0)
                return;

            doc = doc ?? CadCompat.ActiveDocument;
            if (doc == null)
                return;

            foreach (string relPath in module.StartupLisp)
            {
                string expr = MacroBuilder.BuildLoadLispExpression(module.DirectoryPath, relPath);
                if (!string.IsNullOrEmpty(expr))
                {
                    try
                    {
                        doc.SendStringToExecute(expr + " (princ)\n", false, false, false);
                    }
                    catch
                    {
                    }
                }
            }
        }

        private static void ClearHostedTabs()
        {
            foreach (HostedModuleTab tab in _hostedTabs)
            {
                try
                {
                    if (tab.Host != null)
                    {
                        tab.Host.Child = null;
                        tab.Host.Dispose();
                    }
                }
                catch { }
            }
            _hostedTabs.Clear();
        }

        private static void UnrollIfAutoHidden()
        {
            try
            {
                if (_paletteSet != null && _paletteSet.RolledUp)
                    _paletteSet.RolledUp = false;
            }
            catch
            {
            }
        }


        private const int WM_MOUSEWHEEL = 0x020A;

        [StructLayout(LayoutKind.Sequential)]
        private struct Win32Point
        {
            public int X;
            public int Y;
        }

        [DllImport("user32.dll")]
        private static extern IntPtr WindowFromPoint(Win32Point pt);

        [DllImport("user32.dll")]
        private static extern bool IsChild(IntPtr hWndParent, IntPtr hWnd);

        private static void EnsureMouseWheelHook()
        {
            if (_mouseWheelHooked)
                return;

            try
            {
                CadApp.PreTranslateMessage += OnPreTranslateMessage;
                _mouseWheelHooked = true;
            }
            catch
            {
            }
        }

        private static void OnPreTranslateMessage(object sender, CadPreTranslateEventArgs e)
        {
            try
            {
                System.Windows.Interop.MSG m = e.Message;
                if (m.message != WM_MOUSEWHEEL)
                    return;

                if (_paletteSet == null || !_paletteSet.Visible || _hostedTabs.Count == 0)
                    return;

                IntPtr targetHwnd = WindowFromPoint(new Win32Point { X = m.pt_x, Y = m.pt_y });
                if (targetHwnd == IntPtr.Zero)
                    return;

                int delta = (short)(((long)m.wParam >> 16) & 0xFFFF);
                if (delta == 0)
                    return;

                for (int i = 0; i < _hostedTabs.Count; i++)
                {
                    HostedModuleTab tab = _hostedTabs[i];
                    ElementHost host = tab.Host;
                    if (host == null || !host.Visible || !host.IsHandleCreated)
                        continue;

                    if (targetHwnd == host.Handle || IsChild(host.Handle, targetHwnd))
                    {
                        if (tab.View is IOhtaScrollableTabView scrollable)
                        {
                            scrollable.ScrollByMouseWheel(delta);
                            e.Handled = true;
                        }
                        return;
                    }
                }
            }
            catch
            {
            }
        }
    }
}

