using System;
using System.Collections.Generic;
using System.IO;
using GiaCongTool.Core;
using GiaCongTool.Services;
using GiaCongTool.Views;
#if ZWCAD
using ZwSoft.ZwCAD.ApplicationServices;
using ZwSoft.ZwCAD.DatabaseServices;
using ZwSoft.ZwCAD.EditorInput;
using ZwSoft.ZwCAD.Geometry;
using ZwSoft.ZwCAD.GraphicsInterface;
using ZwSoft.ZwCAD.Runtime;
using CadApplication = ZwSoft.ZwCAD.ApplicationServices.Application;
using CadColor = ZwSoft.ZwCAD.Colors.Color;
using CadColorMethod = ZwSoft.ZwCAD.Colors.ColorMethod;
using CadPolyline = ZwSoft.ZwCAD.DatabaseServices.Polyline;
#else
using Autodesk.AutoCAD.ApplicationServices;
using Autodesk.AutoCAD.DatabaseServices;
using Autodesk.AutoCAD.EditorInput;
using Autodesk.AutoCAD.Geometry;
using Autodesk.AutoCAD.GraphicsInterface;
using Autodesk.AutoCAD.Runtime;
using CadApplication = Autodesk.AutoCAD.ApplicationServices.Application;
using CadColor = Autodesk.AutoCAD.Colors.Color;
using CadColorMethod = Autodesk.AutoCAD.Colors.ColorMethod;
using CadPolyline = Autodesk.AutoCAD.DatabaseServices.Polyline;
#endif

[assembly: CommandClass(typeof(GiaCongTool.GiaCongCommands))]

namespace GiaCongTool
{
    public class GiaCongCommands
    {
        public static string DxfCho { get; set; }
        public static CuonThongSo Cuon3DCho { get; set; }
        public static Action<string, bool> BaoKetQua { get; set; }

        public static void GuiChen(string dxf)
        {
            Document doc = CadApplication.DocumentManager.MdiActiveDocument;
            if (doc == null)
            {
                BaoKetQua?.Invoke("Chưa mở bản vẽ nào.", true);
                return;
            }
            DxfCho = dxf;
            doc.SendStringToExecute("\x03\x03OHTAGCCHEN ", true, false, false);
        }

        public static void GuiChen3D(CuonThongSo cuon)
        {
            Document doc = CadApplication.DocumentManager.MdiActiveDocument;
            if (doc == null)
            {
                BaoKetQua?.Invoke("Chưa mở bản vẽ nào.", true);
                return;
            }
            Cuon3DCho = cuon;
            doc.SendStringToExecute("\x03\x03OHTAGC3D ", true, false, false);
        }

        public static void GuiMoVat()
        {
            Document doc = CadApplication.DocumentManager.MdiActiveDocument;
            if (doc == null)
            {
                BaoKetQua?.Invoke("Chưa mở bản vẽ nào.", true);
                return;
            }
            doc.SendStringToExecute("\x03\x03VAT ", true, false, false);
        }

        public static string TenBanVeMacDinh()
        {
            Document doc = CadApplication.DocumentManager.MdiActiveDocument;
            string ten = doc != null ? Path.GetFileNameWithoutExtension(doc.Name) : "";
            return (string.IsNullOrWhiteSpace(ten) ? "Drawing1" : ten.Trim()) + "-1";
        }

        public static bool? MoHopThoai(System.Windows.Window hop) => CadApplication.ShowModalWindow(hop);

        [CommandMethod("CN")]
        public void MoTamCuon()
        {
            string thuMuc = Path.GetFullPath(Path.Combine(Path.GetDirectoryName(typeof(GiaCongCommands).Assembly.Location), "..", ".."));
            var ve = new ChayVePy(thuMuc);
            string loi = ve.Kiem();
            if (loi != null)
            {
                BaoKetQua?.Invoke(loi, true);
                CadApplication.DocumentManager.MdiActiveDocument?.Editor.WriteMessage("\n[CN] " + loi);
                return;
            }
            var hopCuon = new TamCuonWindow(ve);
            if (MoHopThoai(hopCuon) == true)
            {
                if (hopCuon.Xuat3D != null)
                    GuiChen3D(hopCuon.Xuat3D);
                else
                    GuiChen(hopCuon.Dxf);
            }
        }

        [CommandMethod("VAT")]
        public void MoTamVat()
        {
            Document doc = CadApplication.DocumentManager.MdiActiveDocument;
            if (doc == null) return;
            string thuMuc = Path.GetFullPath(Path.Combine(Path.GetDirectoryName(typeof(GiaCongCommands).Assembly.Location), "..", ".."));
            var ve = new ChayVePy(thuMuc);
            string loi = ve.Kiem();
            if (loi != null)
            {
                BaoKetQua?.Invoke(loi, true);
                doc.Editor.WriteMessage("\n[VAT] " + loi);
                return;
            }
            VungBanVeVat vung = null;
            while (true)
            {
                var hopVat = new TamVatWindow(ve, vung);
                bool? kq = MoHopThoai(hopVat);
                if (hopVat.ChonVung)
                {
                    vung = ChonVungBanVe(doc) ?? vung;
                    continue;
                }
                if (kq == true)
                {
                    if (hopVat.TrinhBayVung && hopVat.VungDaChon != null)
                        TrinhBayVatVaoVung(doc, hopVat.VungDaChon, hopVat.ThongSoKetQua, hopVat.FnameKetQua, hopVat.ChiHinhKetQua);
                    else if (!string.IsNullOrEmpty(hopVat.Dxf))
                    {
                        BaoKetQua?.Invoke(hopVat.KetQua, hopVat.CoCanhBao);
                        GuiChen(hopVat.Dxf);
                    }
                }
                break;
            }
        }

        private static VungBanVeVat ChonVungBanVe(Document doc)
        {
            Editor ed = doc.Editor;
            PromptPointResult p1 = ed.GetPoint("\n[Gia cong vat] Chon goc thu nhat cua vung tam: ");
            if (p1.Status != PromptStatus.OK) return null;
            PromptPointResult p2 = ed.GetCorner("\n[Gia cong vat] Chon goc doi dien: ", p1.Value);
            if (p2.Status != PromptStatus.OK) return null;

            PromptSelectionResult sel = ed.SelectCrossingWindow(p1.Value, p2.Value);
            if (sel.Status != PromptStatus.OK || sel.Value.Count == 0)
            {
                ed.WriteMessage("\n[VAT] Khong co doi tuong nao trong vung chon.");
                return null;
            }

            double minX = double.MaxValue, minY = double.MaxValue, maxX = double.MinValue, maxY = double.MinValue;
            bool coHinh = false;
            var vung = new VungBanVeVat();
            double maxArea = -1;
            List<Diem2D> dinhChinh = null;

            using (Transaction tr = doc.Database.TransactionManager.StartTransaction())
            {
                foreach (SelectedObject so in sel.Value)
                {
                    if (so == null) continue;
                    Entity ent = tr.GetObject(so.ObjectId, OpenMode.ForRead) as Entity;
                    if (ent == null) continue;

                    if (ent is DBText txt)
                        PhanTichTextVung(txt.TextString, vung);
                    else if (ent is MText mt)
                        PhanTichTextVung(mt.Text, vung);
                    else if (ent is Curve)
                    {
                        try
                        {
                            Extents3d ext = ent.GeometricExtents;
                            minX = Math.Min(minX, ext.MinPoint.X);
                            minY = Math.Min(minY, ext.MinPoint.Y);
                            maxX = Math.Max(maxX, ext.MaxPoint.X);
                            maxY = Math.Max(maxY, ext.MaxPoint.Y);
                            coHinh = true;
                            if (ent is CadPolyline pl && pl.NumberOfVertices >= 3)
                            {
                                double area = Math.Abs(pl.Area);
                                if (area > maxArea)
                                {
                                    maxArea = area;
                                    dinhChinh = new List<Diem2D>();
                                    for (int i = 0; i < pl.NumberOfVertices; i++)
                                    {
                                        Point2d p = pl.GetPoint2dAt(i);
                                        dinhChinh.Add(new Diem2D(p.X, p.Y));
                                    }
                                }
                            }
                        }
                        catch (System.Exception) { }
                    }
                }
                tr.Commit();
            }

            if (!coHinh)
            {
                vung.MinX = Math.Min(p1.Value.X, p2.Value.X);
                vung.MinY = Math.Min(p1.Value.Y, p2.Value.Y);
                vung.MaxX = Math.Max(p1.Value.X, p2.Value.X);
                vung.MaxY = Math.Max(p1.Value.Y, p2.Value.Y);
            }
            else
            {
                vung.MinX = minX;
                vung.MinY = minY;
                vung.MaxX = maxX;
                vung.MaxY = maxY;
                if (dinhChinh != null && dinhChinh.Count >= 3)
                    vung.Dinh.AddRange(dinhChinh);
            }
            return vung;
        }

        private static void PhanTichTextVung(string text, VungBanVeVat vung)
        {
            if (string.IsNullOrWhiteSpace(text)) return;
            foreach (string raw in text.Split(new[] { '\r', '\n' }, StringSplitOptions.RemoveEmptyEntries))
            {
                string s = raw.Trim();
                if (s.StartsWith("N=", StringComparison.OrdinalIgnoreCase)) vung.N = s.Substring(2).Trim();
                else if (s.StartsWith("M=", StringComparison.OrdinalIgnoreCase)) vung.M = s.Substring(2).Trim();
                else if (s.StartsWith("T=", StringComparison.OrdinalIgnoreCase)) vung.T = s.Substring(2).Trim();
                else if (s.StartsWith("t=", StringComparison.OrdinalIgnoreCase) && string.IsNullOrEmpty(vung.T))
                    vung.T = s.Substring(2).Trim();
                else if (s.StartsWith("Q=", StringComparison.OrdinalIgnoreCase)) vung.Q = s.Substring(2).Trim();
                else if (s.StartsWith("Z=", StringComparison.OrdinalIgnoreCase)) vung.Z = s.Substring(2).Trim();
            }
        }

        private static void TrinhBayVatVaoVung(Document doc, VungBanVeVat vung, VatThongSo v, List<string> fname, bool chiHinh)
        {
            Editor ed = doc.Editor;
            try
            {
                using (doc.LockDocument())
                using (Transaction tr = doc.Database.TransactionManager.StartTransaction())
                {
                    Database db = doc.Database;
                    DamBaoLayer(tr, db, "0-KAKOU", 7);
                    DamBaoLayer(tr, db, "3-KEGAKI", 2);
                    DamBaoLayer(tr, db, "1-SUNPOU", 3);
                    DamBaoLayer(tr, db, "1-XY", 5);
                    DamBaoLayer(tr, db, "2-F-NAME", 2);
                    DamBaoLayer(tr, db, "KHUNG_IN", 8);

                    BlockTable bt = (BlockTable)tr.GetObject(db.BlockTableId, OpenMode.ForRead);
                    BlockTableRecord ms = (BlockTableRecord)tr.GetObject(bt[BlockTableRecord.ModelSpace], OpenMode.ForWrite);

                    double x0 = vung.MinX, y0 = vung.MinY, x1 = vung.MaxX, y1 = vung.MaxY;
                    double a = x1 - x0, b = y1 - y0;
                    double k = v.TinhK();
                    double hChu = Math.Max(4.5, Math.Min(12.0, Math.Max(a, b) * 0.025));

                    if (v.KhacKegaki && k > 0)
                    {
                        var ptsRaw = v.LayDinhHienTai();
                        double minPx = double.MaxValue, minPy = double.MaxValue;
                        foreach (var p in ptsRaw) { minPx = Math.Min(minPx, p.X); minPy = Math.Min(minPy, p.Y); }
                        var ptsCad = new List<Diem2D>(ptsRaw.Count);
                        foreach (var p in ptsRaw)
                            ptsCad.Add(new Diem2D(x0 + (p.X - minPx), y0 + (p.Y - minPy)));

                        foreach (int idx in v.CanhChon)
                        {
                            if (!VatThongSo.TinhDoanKegaki(ptsCad, idx, k, out Diem2D k1, out Diem2D k2))
                                continue;
                            var kegaki = new Line(new Point3d(k1.X, k1.Y, 0), new Point3d(k2.X, k2.Y, 0))
                            {
                                Layer = "3-KEGAKI"
                            };
                            ms.AppendEntity(kegaki);
                            tr.AddNewlyCreatedDBObject(kegaki, true);
                        }
                    }

                    string matTxt = (v.MatTruoc ? "オモテ面" : "ウラ面") + "  開先 " + v.GocVat.ToString("0.#", System.Globalization.CultureInfo.InvariantCulture) + "°";
                    var txtMat = new DBText
                    {
                        Position = new Point3d(x0 + a * 0.2, y0 + b * 0.5, 0),
                        Height = hChu,
                        TextString = matTxt,
                        Layer = "1-SUNPOU"
                    };
                    ms.AppendEntity(txtMat);
                    tr.AddNewlyCreatedDBObject(txtMat, true);

                    double tThuc = v.TinhTThucHieuDung();
                    double sx = x1 + Math.Max(60.0, a * 0.25);
                    double sy = y0;
                    double wMc = Math.Max(40.0, k + 25.0);
                    var mc = new CadPolyline(4);
                    mc.AddVertexAt(0, new Point2d(sx, sy), 0, 0, 0);
                    mc.AddVertexAt(1, new Point2d(sx + wMc, sy), 0, 0, 0);
                    mc.AddVertexAt(2, new Point2d(sx + wMc, sy + tThuc), 0, 0, 0);
                    mc.AddVertexAt(3, new Point2d(sx + k, sy + tThuc), 0, 0, 0);
                    mc.Closed = true;
                    mc.Layer = "0-KAKOU";
                    ms.AppendEntity(mc);
                    tr.AddNewlyCreatedDBObject(mc, true);

                    var txtMc = new DBText
                    {
                        Position = new Point3d(sx, sy - hChu * 1.8, 0),
                        Height = hChu * 0.9,
                        TextString = string.Format(System.Globalization.CultureInfo.InvariantCulture, "断面 {0:0.#}° (k={1:0.##}, t={2:0.##})", v.GocVat, k, tThuc),
                        Layer = "1-SUNPOU"
                    };
                    ms.AppendEntity(txtMc);
                    tr.AddNewlyCreatedDBObject(txtMc, true);

                    var dimX = new RotatedDimension(0, new Point3d(x0, y0, 0), new Point3d(x1, y0, 0), new Point3d((x0 + x1) * 0.5, y0 - 30, 0), "", db.Dimstyle);
                    dimX.Layer = "1-XY";
                    ms.AppendEntity(dimX);
                    tr.AddNewlyCreatedDBObject(dimX, true);

                    var dimY = new RotatedDimension(Math.PI * 0.5, new Point3d(x1, y0, 0), new Point3d(x1, y1, 0), new Point3d(x1 + 30, (y0 + y1) * 0.5, 0), "", db.Dimstyle);
                    dimY.Layer = "1-XY";
                    ms.AppendEntity(dimY);
                    tr.AddNewlyCreatedDBObject(dimY, true);

                    if (!chiHinh)
                    {
                        double fy = y0 - 55;
                        foreach (string d in fname)
                        {
                            var ft = new DBText { Position = new Point3d(x0, fy, 0), Height = hChu, TextString = d, Layer = "2-F-NAME" };
                            ms.AppendEntity(ft);
                            tr.AddNewlyCreatedDBObject(ft, true);
                            fy -= hChu * 1.5;
                        }

                        double le = 35;
                        double kx0 = x0 - le, ky0 = Math.Min(fy, y0 - 55) - le;
                        double kx1 = sx + wMc + le, ky1 = y1 + le;
                        var khung = new CadPolyline(4);
                        khung.AddVertexAt(0, new Point2d(kx0, ky0), 0, 0, 0);
                        khung.AddVertexAt(1, new Point2d(kx1, ky0), 0, 0, 0);
                        khung.AddVertexAt(2, new Point2d(kx1, ky1), 0, 0, 0);
                        khung.AddVertexAt(3, new Point2d(kx0, ky1), 0, 0, 0);
                        khung.Closed = true;
                        khung.Layer = "KHUNG_IN";
                        ms.AppendEntity(khung);
                        tr.AddNewlyCreatedDBObject(khung, true);
                    }

                    tr.Commit();
                }
                ed.Regen();
                BaoKetQua?.Invoke("Đã trình bày tấm gia công vát vào vùng chọn.", false);
            }
            catch (System.Exception ex)
            {
                ed.WriteMessage("\n[VAT] Loi trinh bay: " + ex.Message);
                BaoKetQua?.Invoke("Lỗi trình bày vát: " + ex.Message, true);
            }
        }

        private static void DamBaoLayer(Transaction tr, Database db, string ten, short colorIndex)
        {
            LayerTable lt = (LayerTable)tr.GetObject(db.LayerTableId, OpenMode.ForRead);
            if (lt.Has(ten)) return;
            lt.UpgradeOpen();
            var rec = new LayerTableRecord
            {
                Name = ten,
                Color = CadColor.FromColorIndex(CadColorMethod.ByAci, colorIndex)
            };
            lt.Add(rec);
            tr.AddNewlyCreatedDBObject(rec, true);
        }

        [CommandMethod("OHTAGCCHEN")]
        public void Chen()
        {
            Document doc = CadApplication.DocumentManager.MdiActiveDocument;
            string dxf = DxfCho;
            DxfCho = null;
            if (doc == null || dxf == null || !File.Exists(dxf))
                return;
            Editor ed = doc.Editor;
            try
            {
                using (doc.LockDocument())
                using (var nguon = new Database(false, true))
                {
                    nguon.DxfIn(dxf, null);
                    Extents3d bao = LayKhungBao(nguon);
                    if (!ChonDiemVoiKhungBao(ed, bao, "\n[Gia cong] Diem dat goc duoi trai hinh: ", out Point3d diem))
                    {
                        BaoKetQua?.Invoke("Đã huỷ chèn.", true);
                        return;
                    }
                    doc.Database.Insert(Matrix3d.Displacement(diem - Point3d.Origin), nguon, false);
                }
                ed.Regen();
                BaoKetQua?.Invoke("Đã chèn " + Path.GetFileNameWithoutExtension(dxf) + ".", false);
            }
            catch (System.Exception ex)
            {
                ed.WriteMessage("\n[Gia cong] Khong chen duoc: " + ex.Message);
                BaoKetQua?.Invoke("Không chèn được: " + ex.Message, true);
            }
            finally
            {
                try { Directory.Delete(Path.GetDirectoryName(dxf), true); } catch (IOException) { } catch (UnauthorizedAccessException) { }
            }
        }

        [CommandMethod("OHTAGC3D")]
        public void Chen3D()
        {
            Document doc = CadApplication.DocumentManager.MdiActiveDocument;
            CuonThongSo c = Cuon3DCho;
            Cuon3DCho = null;
            if (doc == null || c == null)
                return;
            Editor ed = doc.Editor;
            try
            {
                using (doc.LockDocument())
                using (Transaction tr = doc.Database.TransactionManager.StartTransaction())
                {
                    Solid3d sol = TaoKhoiCuon3D(c);
                    sol.TransformBy(Matrix3d.Rotation(-Math.PI / 2.0, Vector3d.XAxis, Point3d.Origin));
                    Extents3d bao = sol.GeometricExtents;
                    if (!ChonDiemVoiKhungBao(ed, bao, "\n[Gia cong 3D] Diem dat khoi 3D: ", out Point3d diem))
                    {
                        sol.Dispose();
                        BaoKetQua?.Invoke("Đã huỷ chèn 3D.", true);
                        return;
                    }
                    BlockTable bt = (BlockTable)tr.GetObject(doc.Database.BlockTableId, OpenMode.ForRead);
                    BlockTableRecord ms = (BlockTableRecord)tr.GetObject(bt[BlockTableRecord.ModelSpace], OpenMode.ForWrite);
                    sol.TransformBy(Matrix3d.Displacement(diem - Point3d.Origin));
                    ms.AppendEntity(sol);
                    tr.AddNewlyCreatedDBObject(sol, true);
                    tr.Commit();
                }
                ed.Regen();
                BaoKetQua?.Invoke("Đã tạo khối 3D tấm cuốn.", false);
            }
            catch (System.Exception ex)
            {
                ed.WriteMessage("\n[Gia cong 3D] Loi: " + ex.Message);
                BaoKetQua?.Invoke("Không tạo được khối 3D: " + ex.Message, true);
            }
        }

        private static Solid3d TaoKhoiCuon3D(CuonThongSo c)
        {
            double rTb = MauVe.TinhRTb(c);
            double halfT = Math.Max(c.T, 0.2) / 2.0;
            if (c.ToanPhan && c.Goc >= 359.5)
            {
                var cOut = new Circle(new Point3d(0, rTb, 0), Vector3d.ZAxis, rTb + halfT);
                var cIn = new Circle(new Point3d(0, rTb, 0), Vector3d.ZAxis, Math.Max(rTb - halfT, 0.1));
                var rOut = RegionFromCurve(cOut);
                var rIn = RegionFromCurve(cIn);
                var solOut = new Solid3d();
                solOut.Extrude(rOut, c.Y, 0.0);
                var solIn = new Solid3d();
                solIn.Extrude(rIn, c.Y, 0.0);
                solOut.BooleanOperation(BooleanOperationType.BoolSubtract, solIn);
                solIn.Dispose();
                rOut.Dispose();
                rIn.Dispose();
                cOut.Dispose();
                cIn.Dispose();
                return solOut;
            }

            List<Tuple<double, double>> mid = MauVe.TaoDuongTrungHoaCuon(c, 48);
            var ngoai = new List<Point2d>();
            var trong = new List<Point2d>();
            for (int i = 0; i < mid.Count; i++)
            {
                double dx = i < mid.Count - 1 ? mid[i + 1].Item1 - mid[i].Item1 : mid[i].Item1 - mid[i - 1].Item1;
                double dz = i < mid.Count - 1 ? mid[i + 1].Item2 - mid[i].Item2 : mid[i].Item2 - mid[i - 1].Item2;
                double len = Math.Sqrt(dx * dx + dz * dz);
                if (len < 1e-9) continue;
                double nx = -dz / len, nz = dx / len;
                ngoai.Add(new Point2d(mid[i].Item1 + nx * halfT, mid[i].Item2 + nz * halfT));
                trong.Add(new Point2d(mid[i].Item1 - nx * halfT, mid[i].Item2 - nz * halfT));
            }
            var pl = new CadPolyline();
            int idx = 0;
            foreach (Point2d pt in ngoai) pl.AddVertexAt(idx++, pt, 0, 0, 0);
            for (int i = trong.Count - 1; i >= 0; i--) pl.AddVertexAt(idx++, trong[i], 0, 0, 0);
            pl.Closed = true;
            Region reg = RegionFromCurve(pl);
            var sol = new Solid3d();
            sol.Extrude(reg, c.Y, 0.0);
            reg.Dispose();
            pl.Dispose();
            return sol;
        }

        private static Region RegionFromCurve(Entity curve)
        {
            var col = new DBObjectCollection { curve };
            DBObjectCollection regs = Region.CreateFromCurves(col);
            return (Region)regs[0];
        }

        private static Extents3d LayKhungBao(Database db)
        {
            var bao = new Extents3d();
            bool co = false;
            using (Transaction tr = db.TransactionManager.StartTransaction())
            {
                var bt = (BlockTable)tr.GetObject(db.BlockTableId, OpenMode.ForRead);
                var ms = (BlockTableRecord)tr.GetObject(bt[BlockTableRecord.ModelSpace], OpenMode.ForRead);
                foreach (ObjectId id in ms)
                {
                    if (!(tr.GetObject(id, OpenMode.ForRead) is Entity ent)) continue;
                    try
                    {
                        Extents3d e = ent.GeometricExtents;
                        if (!co) { bao = e; co = true; }
                        else bao.AddExtents(e);
                    }
                    catch (System.Exception) { }
                }
                tr.Commit();
            }
            return co ? bao : new Extents3d(Point3d.Origin, new Point3d(100, 100, 0));
        }

        private static bool ChonDiemVoiKhungBao(Editor ed, Extents3d bao, string nhac, out Point3d diem)
        {
            var jig = new KhungBaoJig(bao, nhac);
            if (ed.Drag(jig).Status == PromptStatus.OK)
            {
                diem = jig.Diem;
                return true;
            }
            diem = Point3d.Origin;
            return false;
        }

        private sealed class KhungBaoJig : DrawJig
        {
            private readonly Extents3d _bao;
            private readonly string _nhac;
            public Point3d Diem { get; private set; }

            public KhungBaoJig(Extents3d bao, string nhac)
            {
                _bao = bao;
                _nhac = nhac;
            }

            protected override SamplerStatus Sampler(JigPrompts prompts)
            {
                var opts = new JigPromptPointOptions(_nhac);
                PromptPointResult res = prompts.AcquirePoint(opts);
                if (res.Status != PromptStatus.OK) return SamplerStatus.Cancel;
                if (res.Value.DistanceTo(Diem) < 1e-6) return SamplerStatus.NoChange;
                Diem = res.Value;
                return SamplerStatus.OK;
            }

            protected override bool WorldDraw(WorldDraw draw)
            {
                Vector3d d = Diem - Point3d.Origin;
                var p1 = new Point3d(_bao.MinPoint.X, _bao.MinPoint.Y, 0) + d;
                var p2 = new Point3d(_bao.MaxPoint.X, _bao.MinPoint.Y, 0) + d;
                var p3 = new Point3d(_bao.MaxPoint.X, _bao.MaxPoint.Y, 0) + d;
                var p4 = new Point3d(_bao.MinPoint.X, _bao.MaxPoint.Y, 0) + d;
                draw.SubEntityTraits.Color = 2;
                draw.Geometry.WorldLine(p1, p2);
                draw.Geometry.WorldLine(p2, p3);
                draw.Geometry.WorldLine(p3, p4);
                draw.Geometry.WorldLine(p4, p1);
                return true;
            }
        }
    }
}
