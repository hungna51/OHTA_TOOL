using System;
using System.Collections.Generic;
using System.Linq;
using CsvTool.Core;
#if ZWCAD
using ZwSoft.ZwCAD.ApplicationServices;
using ZwSoft.ZwCAD.DatabaseServices;
using ZwSoft.ZwCAD.EditorInput;
using ZwSoft.ZwCAD.Geometry;
#else
using Autodesk.AutoCAD.ApplicationServices;
using Autodesk.AutoCAD.DatabaseServices;
using Autodesk.AutoCAD.EditorInput;
using Autodesk.AutoCAD.Geometry;
#endif

namespace CsvTool.CadServices
{
    /// <summary>Đọc bản vẽ thành KhungTho cho Core (thay ssget "_WP" của lisp bằng duyệt Database).</summary>
    public static class QuetKhungCad
    {
        private const double Eps = 1e-6;

        /// <summary>
        /// Mọi khung hợp lệ (CSV--valid-frame-p) trên lớp khung trong không gian hiện tại — danh sách tấm
        /// luôn phản ánh cả bản vẽ, kể cả khi lisp chỉ quét một vùng.
        /// </summary>
        public static List<ObjectId> TatCaKhung(Document doc, string lopKhung)
        {
            var ids = new List<ObjectId>();
            using (doc.LockDocument())
            using (Transaction tr = doc.Database.TransactionManager.StartTransaction())
            {
                foreach (ObjectId id in (BlockTableRecord)tr.GetObject(doc.Database.CurrentSpaceId, OpenMode.ForRead))
                    if (id.ObjectClass.DxfName.EndsWith("POLYLINE")) ids.Add(id);
                tr.Commit();
            }
            return HopLe(doc, ids.ToArray(), lopKhung);
        }

        /// <summary>
        /// Quét theo vùng: dùng khung đang chọn sẵn, không có thì kéo vùng trên lớp khung; vẫn không có
        /// khung thì cho chọn trên mọi layer. Esc → null.
        /// </summary>
        public static List<ObjectId> ChonVung(Document doc, string lopKhung)
        {
            Editor ed = doc.Editor;
            bool coLop;
            using (Transaction tr = doc.Database.TransactionManager.StartTransaction())
            {
                coLop = ((LayerTable)tr.GetObject(doc.Database.LayerTableId, OpenMode.ForRead)).Has(lopKhung);
                tr.Commit();
            }
            string lop = coLop ? lopKhung : null;
            PromptSelectionResult r = ed.SelectImplied();
            var kq = r.Status == PromptStatus.OK ? HopLe(doc, r.Value.GetObjectIds(), lop) : new List<ObjectId>();
            if (kq.Count > 0) return kq;

            var locPoly = new TypedValue((int)DxfCode.Start, "*POLYLINE");
            var loc = coLop ? new SelectionFilter(new[] { locPoly, new TypedValue((int)DxfCode.LayerName, lopKhung) })
                            : new SelectionFilter(new[] { locPoly });
            r = ed.GetSelection(new PromptSelectionOptions { MessageForAdding = "\n[CSV] Quet vung - chon khung in (keo vung): " }, loc);
            if (r.Status == PromptStatus.Cancel) return null;
            if (r.Status == PromptStatus.OK && (kq = HopLe(doc, r.Value.GetObjectIds(), lop)).Count > 0) return kq;

            r = ed.GetSelection(new PromptSelectionOptions { MessageForAdding = "\n[CSV] Chua chon duoc khung. Chon lai khung in (moi layer): " },
                                new SelectionFilter(new[] { locPoly }));
            if (r.Status == PromptStatus.Cancel) return null;
            return r.Status == PromptStatus.OK ? HopLe(doc, r.Value.GetObjectIds(), null) : new List<ObjectId>();
        }

        /// <summary>Giữ polyline đúng lớp (nếu có) và hợp lệ: ≥ 4 đỉnh, kín hoặc đỉnh đầu ≈ đỉnh cuối.</summary>
        private static List<ObjectId> HopLe(Document doc, ObjectId[] ids, string lop)
        {
            var kq = new List<ObjectId>();
            using (Transaction tr = doc.Database.TransactionManager.StartTransaction())
            {
                foreach (ObjectId id in ids)
                {
                    var e = tr.GetObject(id, OpenMode.ForRead) as Entity;
                    if (e == null || (lop != null && !string.Equals(e.Layer, lop, StringComparison.OrdinalIgnoreCase))) continue;
                    var dinh = DinhKhung(e, out bool kin);
                    if (dinh.Count >= 4 && (kin || dinh[0].GetDistanceTo(dinh[dinh.Count - 1]) < 0.1)) kq.Add(id);
                }
                tr.Commit();
            }
            return kq;
        }

        private static List<Point2d> DinhKhung(Entity e, out bool kin)
        {
            var kq = new List<Point2d>();
            kin = false;
            if (e is Polyline p)
            {
                kin = p.Closed;
                for (int i = 0; i < p.NumberOfVertices; i++) kq.Add(p.GetPoint2dAt(i));
            }
            else if (e is Polyline2d p2)
            {
                kin = p2.Closed;
                foreach (ObjectId vid in p2)
                    if (vid.GetObject(OpenMode.ForRead) is Vertex2d v) kq.Add(new Point2d(v.Position.X, v.Position.Y));
            }
            return kq;
        }

        /// <summary>Đọc từng khung đã chọn + mọi TEXT/MTEXT/DIMENSION nằm trọn trong hộp khung.</summary>
        public static (List<KhungTho> Khung, int Dimzin) Quet(Document doc, IEnumerable<ObjectId> khung)
        {
            Database db = doc.Database;
            var ketQua = new List<KhungTho>();
            int dimzin;
            using (doc.LockDocument())
            using (Transaction tr = db.TransactionManager.StartTransaction())
            {
                dimzin = db.Dimzin;
                var doiTuong = new List<(Extents3d Hop, object Du)>();
                var space = (BlockTableRecord)tr.GetObject(db.CurrentSpaceId, OpenMode.ForRead);
                foreach (ObjectId id in space)
                {
                    var e = tr.GetObject(id, OpenMode.ForRead) as Entity;
                    object du = null;
                    if (e is MText mt) du = new TextTho { Lop = mt.Layer, NoiDung = mt.Contents, LaMtext = true };
                    else if (e is DBText t) du = new TextTho { Lop = t.Layer, NoiDung = t.TextString, LaMtext = false };
                    else if (e is Dimension d)
                        du = new DimTho { Lop = d.Layer, Co70 = MaDxf70(d), DoDai = DoDaiDim(d), Dimdec = d.Dimdec,
                            DX = d is AlignedDimension ad ? ad.XLine2Point.X - ad.XLine1Point.X : 0,
                            DY = d is AlignedDimension ad2 ? ad2.XLine2Point.Y - ad2.XLine1Point.Y : 0 };
                    if (du == null) continue;
                    Extents3d hop;
                    try { hop = e.GeometricExtents; } catch { continue; }
                    doiTuong.Add((hop, du));
                }

                foreach (ObjectId id in khung)
                {
                    var e = tr.GetObject(id, OpenMode.ForRead) as Entity;
                    var dinh = DinhKhung(e, out _);
                    if (dinh.Count == 0) continue;
                    var k = new KhungTho
                    {
                        MinX = dinh.Min(p => p.X), MaxX = dinh.Max(p => p.X),
                        MinY = dinh.Min(p => p.Y), MaxY = dinh.Max(p => p.Y),
                        Handle = e.Handle.Value,
                    };
                    foreach (var (hop, du) in doiTuong)
                    {
                        if (hop.MinPoint.X < k.MinX - Eps || hop.MaxPoint.X > k.MaxX + Eps ||
                            hop.MinPoint.Y < k.MinY - Eps || hop.MaxPoint.Y > k.MaxY + Eps) continue;
                        if (du is TextTho t) k.Text.Add(t); else k.Dim.Add((DimTho)du);
                    }
                    ketQua.Add(k);
                }
                tr.Commit();
            }
            return (ketQua, dimzin);
        }

        /// <summary>Hộp khung theo handle + chữ (TEXT/MTEXT) nằm trọn trong hộp; chiChu = false thì lấy mọi entity (file A).</summary>
        internal static List<Entity> TrongKhung(Transaction tr, Database db, long handleKhung, bool chiChu = true)
        {
            ObjectId idKhung = db.GetObjectId(false, new Handle(handleKhung), 0);
            if (idKhung.IsNull || idKhung.IsErased) throw new InvalidOperationException("Khung in không còn trong bản vẽ — quét lại.");
            var dinh = DinhKhung((Entity)tr.GetObject(idKhung, OpenMode.ForRead), out _);
            double x0 = dinh.Min(p => p.X), x1 = dinh.Max(p => p.X), y0 = dinh.Min(p => p.Y), y1 = dinh.Max(p => p.Y);
            var kq = new List<Entity>();
            foreach (ObjectId id in (BlockTableRecord)tr.GetObject(db.CurrentSpaceId, OpenMode.ForRead))
            {
                if (id == idKhung || !(tr.GetObject(id, OpenMode.ForRead) is Entity e) || (chiChu && !(e is MText || e is DBText))) continue;
                Extents3d h;
                try { h = e.GeometricExtents; } catch { continue; }
                if (h.MinPoint.X < x0 - Eps || h.MaxPoint.X > x1 + Eps || h.MinPoint.Y < y0 - Eps || h.MaxPoint.Y > y1 + Eps) continue;
                kq.Add(e);
            }
            return kq;
        }

        /// <summary>
        /// Chạy -OVERKILL 1 lượt cho mọi đối tượng nằm trọn trong các khung đã chọn, trước khi quét.
        /// Chạy riêng từng nhóm cùng layer + kiểu nét: thiết lập OVERKILL lưu trên máy có thể bỏ qua layer
        /// (ZWCAD mặc định bỏ qua mọi thuộc tính), khi đó nét 4-SHT / 3-KEGAKI trùng nét 0-KAKOU bị xoá mất.
        /// Sửa bản vẽ S (Undo được). Trả về số đối tượng bị xoá / gộp.
        /// </summary>
        internal static int Overkill(Document doc, IEnumerable<ObjectId> khung)
        {
            Database db = doc.Database;
            var nhom = new Dictionary<string, List<ObjectId>>(StringComparer.OrdinalIgnoreCase);
            using (doc.LockDocument())
            using (Transaction tr = db.TransactionManager.StartTransaction())
            {
                var da = new HashSet<ObjectId>();
                foreach (ObjectId k in khung)
                    foreach (Entity e in TrongKhung(tr, db, k.Handle.Value, false))
                    {
                        if (khung.Contains(e.ObjectId) || !da.Add(e.ObjectId)) continue;
                        string khoa = e.Layer + "|" + e.Linetype;
                        if (!nhom.TryGetValue(khoa, out var ds)) nhom[khoa] = ds = new List<ObjectId>();
                        ds.Add(e.ObjectId);
                    }
                tr.Commit();
            }
            int xoa = 0;
            foreach (List<ObjectId> ids in nhom.Values.Where(x => x.Count > 1))
            {
                // -OVERKILL: chọn đối tượng, Enter kết thúc chọn, Enter = <Done> (ZWCAD 2026 và AutoCAD cùng lời nhắc)
                doc.Editor.Command("_.-OVERKILL", SelectionSet.FromObjectIds(ids.ToArray()), "", "");
                xoa += ids.Count(id => id.IsErased);
            }
            return xoa;
        }

        /// <summary>
        /// Số đo dim. DXF ghi số đo -1 (mã 42) mà CAD chưa tính lại (bản vẽ mở chỉ đọc chưa regen — gặp ở bản S đơn 131464):
        /// dim thẳng tự tính từ 2 điểm gốc, để X / Y không thành -1.
        /// </summary>
        private static double DoDaiDim(Dimension d)
        {
            double m = d.Measurement;
            if (m >= 0) return m;
            if (d is RotatedDimension r)
            {
                var v = r.XLine2Point - r.XLine1Point;
                return Math.Abs(v.X * Math.Cos(r.Rotation) + v.Y * Math.Sin(r.Rotation));
            }
            if (d is AlignedDimension a) return a.XLine1Point.DistanceTo(a.XLine2Point);
            return m;
        }

        /// <summary>Mã DXF 70 lisp lọc: dim thẳng 32, dim phi 3, còn lại mã loại khác (bị bỏ qua).</summary>
        private static int MaDxf70(Dimension d) =>
            d is RotatedDimension ? 32 : d is DiametricDimension ? 3 : d is AlignedDimension ? 33 : 0;
    }
}
