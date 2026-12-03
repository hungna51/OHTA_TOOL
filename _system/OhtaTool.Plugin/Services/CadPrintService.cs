#if ZWCAD
using ZwSoft.ZwCAD.DatabaseServices;
using ZwSoft.ZwCAD.EditorInput;
using ZwSoft.ZwCAD.Geometry;
using ZwSoft.ZwCAD.PlottingServices;
using PlotType = ZwSoft.ZwCAD.DatabaseServices.PlotType;
#elif AUTOCAD
using Autodesk.AutoCAD.DatabaseServices;
using Autodesk.AutoCAD.EditorInput;
using Autodesk.AutoCAD.Geometry;
using Autodesk.AutoCAD.PlottingServices;
using PlotType = Autodesk.AutoCAD.DatabaseServices.PlotType;
#endif

using System;
using System.Collections.Generic;
using System.Linq;
using OhtaTool.Plugin.Core;

namespace OhtaTool.Plugin.Services
{
    public sealed class PlotPage
    {
        public Point2d LowerLeft, UpperRight;
        public bool Portrait;
        public bool Extents;
        public double FrameWidthCad;
        public double FrameHeightCad;
    }

    public sealed class CadPlotCatalog : IPlotCatalog
    {
        private readonly Dictionary<string, IList<string>> _mediaCache =
            new Dictionary<string, IList<string>>(StringComparer.OrdinalIgnoreCase);

        public IList<string> Devices { get; }
        public IList<string> StyleSheets { get; }

        private static bool SanSang
        {
            get
            {
                try { return CadCompat.ActiveDocument != null && HostApplicationServices.WorkingDatabase != null; }
                catch { return false; }
            }
        }

        public CadPlotCatalog()
        {
            Devices = new List<string>();
            StyleSheets = new List<string>();
            if (!SanSang)
                return;
            try
            {
                PlotSettingsValidator psv = PlotSettingsValidator.Current;
                using (var ps = new PlotSettings(true))
                {
                    psv.RefreshLists(ps);
                    foreach (string d in psv.GetPlotDeviceList())
                        if (!string.IsNullOrWhiteSpace(d) && !string.Equals(d, "None", StringComparison.OrdinalIgnoreCase))
                            Devices.Add(d);
                }
                foreach (string s in psv.GetPlotStyleSheetList())
                    if (!string.IsNullOrWhiteSpace(s))
                        StyleSheets.Add(s);
            }
            catch (Exception ex)
            {
                OhtaTool.Plugin.Core.BugLog.Write("OHTA/CadPrintService", ex);
                CadCompat.WriteMessage("\n[OI] Không đọc được danh sách máy in: " + ex.Message + "\n");
            }
        }

        public IList<string> MediaFor(string device)
        {
            if (string.IsNullOrWhiteSpace(device) || !SanSang)
                return new List<string>();
            if (_mediaCache.TryGetValue(device, out var cached))
                return cached;

            var list = new List<string>();
            try
            {
                PlotSettingsValidator psv = PlotSettingsValidator.Current;
                using (var ps = new PlotSettings(true))
                {
                    psv.SetPlotConfigurationName(ps, device, null);
                    psv.RefreshLists(ps);
                    foreach (string m in psv.GetCanonicalMediaNameList(ps))
                        if (!string.IsNullOrWhiteSpace(m))
                            list.Add(m);
                }
            }
            catch (Exception)
            {
            }
            _mediaCache[device] = list;
            return list;
        }
    }

    public static class CadPrintService
    {
        public static PrintParams ReadDrawingParams(CadDocument doc)
        {
            var p = new PrintParams();
            if (doc == null)
                return p;
            try
            {
                Database db = doc.Database;
                using (Transaction tr = db.TransactionManager.StartTransaction())
                {
                    var ms = (BlockTableRecord)tr.GetObject(SymbolUtilityServices.GetBlockModelSpaceId(db), OpenMode.ForRead);
                    var lo = (Layout)tr.GetObject(ms.LayoutId, OpenMode.ForRead);
                    string device = lo.PlotConfigurationName;
                    if (!string.IsNullOrWhiteSpace(device) && !string.Equals(device, "None", StringComparison.OrdinalIgnoreCase))
                    {
                        p.Device = device;
                        p.Media = string.IsNullOrWhiteSpace(lo.CanonicalMediaName) ? null : lo.CanonicalMediaName;
                    }
                    p.StyleSheet = string.IsNullOrWhiteSpace(lo.CurrentStyleSheet) ? null : lo.CurrentStyleSheet;
                    p.Lineweights = lo.PrintLineweights;
                    tr.Commit();
                }
            }
            catch (Exception)
            {
            }
            return p;
        }

        public static IList<string> ListLayers(CadDocument doc)
        {
            var names = new List<string>();
            if (doc == null)
                return names;
            try
            {
                Database db = doc.Database;
                using (Transaction tr = db.TransactionManager.StartTransaction())
                {
                    var lt = (LayerTable)tr.GetObject(db.LayerTableId, OpenMode.ForRead);
                    foreach (ObjectId id in lt)
                        names.Add(((LayerTableRecord)tr.GetObject(id, OpenMode.ForRead)).Name);
                    tr.Commit();
                }
            }
            catch (Exception)
            {
            }
            names.Sort(StringComparer.OrdinalIgnoreCase);
            return names;
        }

        public static List<FrameRect> CollectFrames(CadDocument doc, string layer, bool pickByUser)
        {
            Editor ed = doc.Editor;
            var filter = new SelectionFilter(new[]
            {
                new TypedValue((int)DxfCode.Start, "LWPOLYLINE"),
                new TypedValue((int)DxfCode.LayerName, EscapeWildcards(layer)),
                new TypedValue(90, 4),
                new TypedValue(410, "Model")
            });

            PromptSelectionResult res;
            if (pickByUser)
            {
                var opts = new PromptSelectionOptions { MessageForAdding = "\nChọn khung in: " };
                res = ed.GetSelection(opts, filter);
                if (res.Status == PromptStatus.Cancel)
                    return null;
            }
            else
            {
                res = ed.SelectAll(filter);
            }

            var frames = new List<FrameRect>();
            if (res.Status != PromptStatus.OK || res.Value == null)
                return frames;

            using (Transaction tr = doc.Database.TransactionManager.StartTransaction())
            {
                foreach (ObjectId id in res.Value.GetObjectIds())
                {
                    if (!(tr.GetObject(id, OpenMode.ForRead) is Polyline pl) || !pl.Closed || pl.NumberOfVertices != 4)
                        continue;
                    var r = new FrameRect { Handle = pl.Handle.ToString(), Xmin = double.MaxValue, Ymin = double.MaxValue, Xmax = double.MinValue, Ymax = double.MinValue };
                    for (int i = 0; i < 4; i++)
                    {
                        Point3d pt = pl.GetPoint3dAt(i);
                        r.Xmin = Math.Min(r.Xmin, pt.X);
                        r.Ymin = Math.Min(r.Ymin, pt.Y);
                        r.Xmax = Math.Max(r.Xmax, pt.X);
                        r.Ymax = Math.Max(r.Ymax, pt.Y);
                    }
                    frames.Add(r);
                }
                tr.Commit();
            }
            return frames;
        }

        public static void DisablePlotOnWarningLayers(CadDocument doc)
        {
            Database db = doc.Database;
            using (Transaction tr = db.TransactionManager.StartTransaction())
            {
                var lt = (LayerTable)tr.GetObject(db.LayerTableId, OpenMode.ForRead);
                foreach (ObjectId id in lt)
                {
                    var ltr = (LayerTableRecord)tr.GetObject(id, OpenMode.ForRead);
                    if (PrintCore.IsWarningLayer(ltr.Name) && ltr.IsPlottable)
                    {
                        ltr.UpgradeOpen();
                        ltr.IsPlottable = false;
                    }
                }
                tr.Commit();
            }
        }

        public static void PlotPagesToPdfFiles(CadDocument doc, PrintParams p, IList<PlotPage> pages, IList<string> pdfPaths,
            Func<int, bool> afterPage = null)
        {
            if (pages == null || pages.Count == 0)
                return;
            if (pdfPaths == null || pdfPaths.Count != pages.Count)
                throw new ArgumentException("Số file PDF phải bằng số trang.", nameof(pdfPaths));
            if (PlotFactory.ProcessPlotState != ProcessPlotState.NotPlotting)
                throw new InvalidOperationException("CAD đang in bản khác, hãy thử lại sau.");

            Database db = doc.Database;
            Matrix3d wcsToDcs = WcsToDcs(doc);
            var settings = new List<PlotSettings>();
            string oldCwd = null;
            try
            {
                var infos = new List<PlotInfo>();
                using (Transaction tr = db.TransactionManager.StartTransaction())
                {
                    var ms = (BlockTableRecord)tr.GetObject(SymbolUtilityServices.GetBlockModelSpaceId(db), OpenMode.ForRead);
                    var lo = (Layout)tr.GetObject(ms.LayoutId, OpenMode.ForRead);
                    PlotSettingsValidator psv = PlotSettingsValidator.Current;

                    var template = new PlotSettings(lo.ModelType);
                    settings.Add(template);
                    template.CopyFrom(lo);
                    psv.SetPlotConfigurationName(template, p.Device, p.Media);
                    psv.SetUseStandardScale(template, true);
                    psv.SetStdScaleType(template, StdScaleType.ScaleToFit);
                    psv.SetPlotCentered(template, true);
                    if (!string.IsNullOrWhiteSpace(p.StyleSheet))
                    {
                        if (PrintCore.StyleSheetMatchesMode(p.StyleSheet, db.PlotStyleMode))
                            psv.SetCurrentStyleSheet(template, p.StyleSheet);
                        else
                            CadCompat.WriteMessage($"\n[OI] Bản vẽ dùng kiểu in {(db.PlotStyleMode ? ".ctb" : ".stb")}, không áp được {p.StyleSheet} → giữ bảng của bản vẽ.\n");
                    }
                    template.PlotPlotStyles = true;
                    template.ShowPlotStyles = false;
                    template.PrintLineweights = p.Lineweights ?? true;
                    bool paperIsLandscape = template.PlotPaperSize.X > template.PlotPaperSize.Y;

                    var piv = new PlotInfoValidator { MediaMatchingPolicy = MatchingPolicy.MatchEnabled };
                    foreach (PlotPage page in pages)
                    {
                        var ps = new PlotSettings(lo.ModelType);
                        settings.Add(ps);
                        ps.CopyFrom(template);
                        if (page.Extents)
                        {
                            psv.SetPlotType(ps, PlotType.Extents);
                        }
                        else
                        {
                            Point3d a = new Point3d(page.LowerLeft.X, page.LowerLeft.Y, 0).TransformBy(wcsToDcs);
                            Point3d b = new Point3d(page.UpperRight.X, page.UpperRight.Y, 0).TransformBy(wcsToDcs);
                            psv.SetPlotWindowArea(ps, new Extents2d(Math.Min(a.X, b.X), Math.Min(a.Y, b.Y), Math.Max(a.X, b.X), Math.Max(a.Y, b.Y)));
                            psv.SetPlotType(ps, PlotType.Window);
                        }
                        psv.SetPlotRotation(ps, paperIsLandscape == page.Portrait ? PlotRotation.Degrees090 : PlotRotation.Degrees000);

                        var pi = new PlotInfo { Layout = ms.LayoutId, OverrideSettings = ps };
                        piv.Validate(pi);
                        infos.Add(pi);
                    }
                    tr.Commit();
                }

                try
                {
                    string tempOutDir = System.IO.Path.GetDirectoryName(pdfPaths[0]);
                    if (!string.IsNullOrEmpty(tempOutDir) && System.IO.Directory.Exists(tempOutDir))
                    {
                        oldCwd = System.IO.Directory.GetCurrentDirectory();
                        System.IO.Directory.SetCurrentDirectory(tempOutDir);
                    }
                }
                catch (Exception) { oldCwd = null; }

                for (int i = 0; i < infos.Count; i++)
                {
                    using (PlotEngine pe = PlotFactory.CreatePublishEngine())
                    {
                        pe.BeginPlot(null, null);
                        pe.BeginDocument(infos[i], doc.Name, null, 1, true, pdfPaths[i]);
                        var ppi = new PlotPageInfo();
                        pe.BeginPage(ppi, infos[i], true, null);
                        pe.BeginGenerateGraphics(null);
                        pe.EndGenerateGraphics(null);
                        pe.EndPage(null);
                        pe.EndDocument(null);
                        pe.EndPlot(null);
                    }
                    EnsurePdf(pdfPaths[i], i + 1);
                    if (afterPage != null && !afterPage(i + 1))
                        throw new OperationCanceledException();
                }
            }
            finally
            {
                if (oldCwd != null)
                    try { System.IO.Directory.SetCurrentDirectory(oldCwd); } catch (Exception) { }
                foreach (PlotSettings ps in settings)
                    ps.Dispose();
            }
        }

        private static void EnsurePdf(string path, int pageNo)
        {
            if (!System.IO.File.Exists(path))
                throw new System.IO.IOException($"Không tạo được PDF cho trang {pageNo}.");
            var head = new byte[4];
            int n;
            using (var fs = System.IO.File.OpenRead(path))
                n = fs.Read(head, 0, 4);
            if (n < 4 || !PrintCore.IsPdfHeader(head))
                throw new System.IO.IOException($"Trang {pageNo} in ra không phải PDF — kiểm tra máy in đã chọn có phải máy in PDF.");
        }

        private static Matrix3d WcsToDcs(CadDocument doc)
        {
            using (ViewTableRecord vtr = doc.Editor.GetCurrentView())
            {
                Matrix3d dcsToWcs =
                    Matrix3d.Rotation(-vtr.ViewTwist, vtr.ViewDirection, vtr.Target) *
                    Matrix3d.Displacement(vtr.Target - Point3d.Origin) *
                    Matrix3d.PlaneToWorld(vtr.ViewDirection);
                return dcsToWcs.Inverse();
            }
        }

        private static string EscapeWildcards(string layer)
        {
            const string special = "#@.*?~[]-,`";
            var sb = new System.Text.StringBuilder();
            foreach (char c in layer ?? string.Empty)
            {
                if (special.IndexOf(c) >= 0)
                    sb.Append('`');
                sb.Append(c);
            }
            return sb.ToString();
        }
    }
}
