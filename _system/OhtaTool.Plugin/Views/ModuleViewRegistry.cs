using System;
using System.Collections.Generic;
using System.Windows;
using OhtaTool.Plugin.Core;
using OhtaTool.Plugin.Services;
using OhtaTool.Plugin.ViewModels;

namespace OhtaTool.Plugin.Views
{
    public interface IOhtaScrollableTabView
    {
        void ScrollByMouseWheel(int wheelDelta);
    }

    public static class ModuleViewRegistry
    {
        private static readonly Dictionary<string, Func<ModuleManifest, Action, FrameworkElement>> CustomFactories =
            new Dictionary<string, Func<ModuleManifest, Action, FrameworkElement>>(StringComparer.OrdinalIgnoreCase);

        static ModuleViewRegistry()
        {
            Func<ModuleManifest, Action, FrameworkElement> fnameFactory = (manifest, reloadCallback) =>
            {
                var vm = new FnameTabViewModel(manifest, reloadCallback);
                FnameCadCommands.ActiveViewModel = vm;
                return new FnameTabControl(vm);
            };

            Register("fname", fnameFactory);
            Register("01_Fname", fnameFactory);

            Func<ModuleManifest, Action, FrameworkElement> guroFactory = (manifest, reloadCallback) =>
                DllTabLoader.TaoGiaoDien(manifest, "GROTOOL", "ZwCadPlugin.GuroOhtaTab", "Guro") ??
                new ModuleTabControl(new ModuleTabViewModel(manifest, reloadCallback));

            Register("guro", guroFactory);
            Register("03_Guro", guroFactory);

            Func<ModuleManifest, Action, FrameworkElement> printFactory = (manifest, reloadCallback) =>
                new PrintTabControl(new PrintTabViewModel(manifest));

            Register("print", printFactory);
            Register("04_In", printFactory);

            Func<ModuleManifest, Action, FrameworkElement> aiFactory = (manifest, reloadCallback) =>
                DllTabLoader.TaoGiaoDien(manifest, "AITOOL", "AiTool.AiOhtaTab", "AI") ??
                new ModuleTabControl(new ModuleTabViewModel(manifest, reloadCallback));

            Register("ai", aiFactory);
            Register("05_AI", aiFactory);

            Func<ModuleManifest, Action, FrameworkElement> teamsFactory = (manifest, reloadCallback) =>
                DllTabLoader.TaoGiaoDien(manifest, "TEAMSTOOL", "TeamsTool.TeamsOhtaTab", "Teams") ??
                new ModuleTabControl(new ModuleTabViewModel(manifest, reloadCallback));

            Register("teams", teamsFactory);
            Register("06_Teams", teamsFactory);

            Func<ModuleManifest, Action, FrameworkElement> csvFactory = (manifest, reloadCallback) =>
                DllTabLoader.TaoGiaoDien(manifest, "CSVTOOL", "CsvTool.CsvOhtaTab", "CSV") ??
                new ModuleTabControl(new ModuleTabViewModel(manifest, reloadCallback));

            Register("csv", csvFactory);
            Register("07_CSV", csvFactory);

            Func<ModuleManifest, Action, FrameworkElement> giaCongFactory = (manifest, reloadCallback) =>
                DllTabLoader.TaoGiaoDien(manifest, "GIACONGTOOL", "GiaCongTool.GiaCongOhtaTab", "Gia công") ??
                new ModuleTabControl(new ModuleTabViewModel(manifest, reloadCallback));

            Register("giacong", giaCongFactory);
            Register("02_GiaCong", giaCongFactory);
        }

        public static void Register(string moduleIdOrFolder, Func<ModuleManifest, Action, FrameworkElement> viewFactory)
        {
            if (string.IsNullOrWhiteSpace(moduleIdOrFolder) || viewFactory == null)
                return;

            CustomFactories[moduleIdOrFolder.Trim()] = viewFactory;
        }

        public static FrameworkElement CreateView(ModuleManifest manifest, Action reloadCallback)
        {
            if (manifest != null)
            {
                if (!string.IsNullOrWhiteSpace(manifest.Id) &&
                    CustomFactories.TryGetValue(manifest.Id, out var factoryById))
                {
                    return factoryById(manifest, reloadCallback);
                }

                if (!string.IsNullOrWhiteSpace(manifest.FolderName) &&
                    CustomFactories.TryGetValue(manifest.FolderName, out var factoryByFolder))
                {
                    return factoryByFolder(manifest, reloadCallback);
                }
            }

            var vm = new ModuleTabViewModel(manifest, reloadCallback);
            return new ModuleTabControl(vm);
        }
    }
}

