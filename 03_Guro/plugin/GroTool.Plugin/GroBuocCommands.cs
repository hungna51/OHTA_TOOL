using System;
using System.Collections.Generic;
#if ZWCAD
using ZwSoft.ZwCAD.ApplicationServices;
using ZwSoft.ZwCAD.DatabaseServices;
using ZwSoft.ZwCAD.EditorInput;
using ZwSoft.ZwCAD.Runtime;
#else
using Autodesk.AutoCAD.ApplicationServices;
using Autodesk.AutoCAD.DatabaseServices;
using Autodesk.AutoCAD.EditorInput;
using Autodesk.AutoCAD.Runtime;
#endif
using ZwCadPlugin.Core;
using WinReg = Microsoft.Win32;

[assembly: CommandClass(typeof(ZwCadPlugin.GroBuocCommands))]

namespace ZwCadPlugin
{
    public class GroBuocCommands
    {
        private const string KhoaReg = @"Software\OFT_Lisp\GRO";

        public static CheDoBuoc DocCheDo(string buoc)
        {
            try
            {
                using (WinReg.RegistryKey k = WinReg.Registry.CurrentUser.OpenSubKey(KhoaReg))
                    return GroCongTac.DocCheDo(buoc, k?.GetValue(GroCongTac.TenKhoa(buoc)) as string);
            }
            catch { return CheDoBuoc.Lisp; }
        }

        public static void GhiCheDo(string buoc, CheDoBuoc c)
        {
            using (WinReg.RegistryKey k = WinReg.Registry.CurrentUser.CreateSubKey(KhoaReg))
                k.SetValue(GroCongTac.TenKhoa(buoc), GroCongTac.TenCheDo(c));
        }

        public static GroPhien PhienHienTai()
        {
            Document doc = Application.DocumentManager.MdiActiveDocument;
            return GroPhien.Lay(doc?.Name ?? "");
        }

        private static List<string> ChuoiTuRb(ResultBuffer rb)
        {
            var ds = new List<string>();
            if (rb != null) foreach (TypedValue tv in rb) if (tv.Value is string s) ds.Add(s);
            return ds;
        }

        [LispFunction("GRO_NET_CONG_TAC")]
        public static object LispCongTac(ResultBuffer rb)
        {
            List<string> a = ChuoiTuRb(rb);
            if (a.Count == 0 || !GroCongTac.LaBuoc(a[0])) return "lisp";
            return GroCongTac.TenCheDo(DocCheDo(a[0]));
        }

        [LispFunction("GRO_NET_GHI_CSV")]
        public static object LispGhiCsv(ResultBuffer rb)
        {
            List<string> a = ChuoiTuRb(rb);
            if (a.Count < 2) return "thieu tham so (path noi-dung)";
            return (object)CsvGro.GhiDe(a[0], a[1]) ?? true;
        }

        [LispFunction("GRO_NET_PHIEN_MOI")]
        public static object LispPhienMoi(ResultBuffer rb)
        {
            Document doc = Application.DocumentManager.MdiActiveDocument;
            GroPhien.Moi(doc?.Name ?? "");
            return true;
        }

        [LispFunction("GRO_NET_AB")]
        public static object LispAB(ResultBuffer rb)
        {
            Editor ed = Application.DocumentManager.MdiActiveDocument?.Editor;
            try
            {
                List<string> a = ChuoiTuRb(rb);
                if (a.Count == 0) return null;
                string buoc = GroCongTac.ChuanMa(a[0]);
                GroPhien p = PhienHienTai();
                var cs = p.Doc<List<SoSanh.BanGhi>>("ab_" + buoc);
                if (cs == null)
                {
                    ed?.WriteMessage("\n[AB " + buoc + "] C# chua tinh buoc nay trong phien - bo qua so sanh.");
                    return null;
                }
                var sai = p.Doc<object>("absai_" + buoc);
                double dungSai = sai is double d ? d : 0.01;
                SoSanh.KetQua kq = SoSanh.So(buoc, SoSanh.DocChuoi(a.GetRange(1, a.Count - 1)), cs, dungSai);
                string dong = kq.InRa();
                p.NhatKyAB.Add(dong);
                ed?.WriteMessage("\n" + dong);
                ZwCadPlugin.OhtaBugBridge.Info("GRO", dong);
                return kq.KhopHet ? (object)true : null;
            }
            catch (System.Exception ex)
            {
                ZwCadPlugin.OhtaBugBridge.Log("GRO/GroBuocCommands", ex);
                ed?.WriteMessage("\n[AB] Loi so sanh: " + ex.Message);
                return null;
            }
        }

        [LispFunction("GRO_NET_QUET_HINH")]
        public static object LispQuetHinh(ResultBuffer rb)
        {
            Document doc = Application.DocumentManager.MdiActiveDocument;
            if (doc == null) return null;
            try
            {
                List<string> a = ChuoiTuRb(rb);
                string cheDo = a.Count > 0 ? GroCongTac.TenCheDo(GroCongTac.DocCheDo(a[0])) : "cs";
                return CadServices.QuetHinhCad.Chay(doc, cheDo, a.Count > 1 ? a.GetRange(1, a.Count - 1) : new List<string>());
            }
            catch (System.Exception ex)
            {
                ZwCadPlugin.OhtaBugBridge.Log("GRO/GroBuocCommands", ex);
                doc.Editor?.WriteMessage("\n[GRO .NET] Loi quet hinh: " + ex.Message + " -> dung ban lisp.");
                return null;
            }
        }

        [LispFunction("GRO_NET_PHAN_LOAI_NET")]
        public static object LispPhanLoaiNet(ResultBuffer rb)
        {
            Document doc = Application.DocumentManager.MdiActiveDocument;
            if (doc == null || rb == null) return null;
            try
            {
                TypedValue[] tv = rb.AsArray();
                if (tv.Length < 5 || !(tv[0].Value is string che) || !(tv[1].Value is string lay)) return null;
                var bo = new List<IList<ObjectId>>();
                for (int i = 2; i < 5; i++)
                {
                    if (tv[i].Value is SelectionSet s) bo.Add(s.GetObjectIds());
                    else if (tv[i].TypeCode == (short)LispDataType.Nil || tv[i].Value == null) bo.Add(new ObjectId[0]);
                    else
                    {
                        doc.Editor?.WriteMessage("\n[GRO .NET] phan loai net: tham so " + (i + 1) + " khong phai selection set (ma "
                                                 + tv[i].TypeCode + ") -> dung ban lisp.");
                        return null;
                    }
                }
                return CadServices.NhanNetCad.Chay(doc, GroCongTac.TenCheDo(GroCongTac.DocCheDo(che)), lay, bo[0], bo[1], bo[2]);
            }
            catch (System.Exception ex)
            {
                ZwCadPlugin.OhtaBugBridge.Log("GRO/GroBuocCommands", ex);
                doc.Editor?.WriteMessage("\n[GRO .NET] Loi phan loai net: " + ex.Message + " -> dung ban lisp.");
                return null;
            }
        }

        [LispFunction("GRO_NET_DIM_DAI")]
        public static object LispDimDai(ResultBuffer rb)
        {
            Document doc = Application.DocumentManager.MdiActiveDocument;
            if (doc == null || rb == null) return null;
            try
            {
                List<object> a = CadServices.LispCay.Doc(rb);
                if (a.Count < 3 || !(a[0] is string che)) return null;
                return CadServices.DimDaiCad.Chay(doc, GroCongTac.TenCheDo(GroCongTac.DocCheDo(che)),
                                                  CadServices.LispCay.Ds(a[1]), CadServices.LispCay.Ds(a[2]));
            }
            catch (System.Exception ex)
            {
                ZwCadPlugin.OhtaBugBridge.Log("GRO/GroBuocCommands", ex);
                doc.Editor?.WriteMessage("\n[GRO .NET] Loi khop Dim dai: " + ex.Message + " -> dung ban lisp.");
                return null;
            }
        }

        [LispFunction("GRO_NET_DIM_DAI_3B")]
        public static object LispDimDai3b(ResultBuffer rb)
        {
            Document doc = Application.DocumentManager.MdiActiveDocument;
            if (doc == null || rb == null) return null;
            try
            {
                List<object> a = CadServices.LispCay.Doc(rb);
                if (a.Count < 3 || !(a[0] is string che)) return null;
                return CadServices.DimDai3bCad.Chay(doc, GroCongTac.TenCheDo(GroCongTac.DocCheDo(che)),
                                                    CadServices.LispCay.Ds(a[1]), CadServices.LispCay.Ds(a[2]));
            }
            catch (System.Exception ex)
            {
                ZwCadPlugin.OhtaBugBridge.Log("GRO/GroBuocCommands", ex);
                doc.Editor?.WriteMessage("\n[GRO .NET] Loi khop Dim dai 3b: " + ex.Message + " -> dung ban lisp.");
                return null;
            }
        }

        [LispFunction("GRO_NET_LOC_DIM_NET")]
        public static object LispLocDimNet(ResultBuffer rb)
        {
            Document doc = Application.DocumentManager.MdiActiveDocument;
            if (doc == null || rb == null) return null;
            try
            {
                List<object> a = CadServices.LispCay.Doc(rb);
                if (a.Count < 4 || !(a[0] is string che) || !(a[1] is SelectionSet ss)) return null;
                return CadServices.LocDimNetCad.Chay(doc, GroCongTac.TenCheDo(GroCongTac.DocCheDo(che)), ss.GetObjectIds(),
                                                     CadServices.LispCay.Ds(a[2]), CadServices.LispCay.Ds(a[3]));
            }
            catch (System.Exception ex)
            {
                ZwCadPlugin.OhtaBugBridge.Log("GRO/GroBuocCommands", ex);
                doc.Editor?.WriteMessage("\n[GRO .NET] Loi loc net Dim: " + ex.Message + " -> dung ban lisp.");
                return null;
            }
        }

        [LispFunction("GRO_NET_VONG_KIN")]
        public static object LispVongKin(ResultBuffer rb)
        {
            Document doc = Application.DocumentManager.MdiActiveDocument;
            if (doc == null || rb == null) return null;
            try
            {
                List<object> a = CadServices.LispCay.Doc(rb);
                if (a.Count < 5 || !(a[0] is string che) || !(a[1] is string lay) || !(a[2] is SelectionSet ss)) return null;
                return CadServices.VongKinCad.Chay(doc, GroCongTac.TenCheDo(GroCongTac.DocCheDo(che)), lay, ss.GetObjectIds(),
                                                   CadServices.LispCay.Ds(a[3]), CadServices.LispCay.Ds(a[4]));
            }
            catch (System.Exception ex)
            {
                ZwCadPlugin.OhtaBugBridge.Log("GRO/GroBuocCommands", ex);
                doc.Editor?.WriteMessage("\n[GRO .NET] Loi do vong kin: " + ex.Message + " -> dung ban lisp.");
                return null;
            }
        }

        [LispFunction("GRO_NET_XEP_CUM")]
        public static object LispXepCum(ResultBuffer rb)
        {
            Document doc = Application.DocumentManager.MdiActiveDocument;
            if (doc == null || rb == null) return null;
            try
            {
                List<object> a = CadServices.LispCay.Doc(rb);
                if (a.Count < 9 || !(a[0] is string che) || !(a[1] is SelectionSet ss)) return null;
                double? mk = CadServices.LispCay.So(a[7]), ml = CadServices.LispCay.So(a[8]);
                if (mk == null || ml == null) return null;
                return CadServices.XepCumCad.Chay(doc, GroCongTac.TenCheDo(GroCongTac.DocCheDo(che)), ss.GetObjectIds(),
                    CadServices.LispCay.Ds(a[2]), a[3], CadServices.LispCay.Ds(a[4]), CadServices.LispCay.Ds(a[5]),
                    CadServices.LispCay.Ds(a[6]), mk.Value, ml.Value);
            }
            catch (System.Exception ex)
            {
                ZwCadPlugin.OhtaBugBridge.Log("GRO/GroBuocCommands", ex);
                doc.Editor?.WriteMessage("\n[GRO .NET] Loi xep cum: " + ex.Message + " -> dung ban lisp.");
                return null;
            }
        }

        [LispFunction("GRO_NET_TACH_GIAN")]
        public static object LispTachGian(ResultBuffer rb)
        {
            Document doc = Application.DocumentManager.MdiActiveDocument;
            if (doc == null || rb == null) return null;
            try
            {
                List<object> a = CadServices.LispCay.Doc(rb);
                if (a.Count < 5 || !(a[0] is string che)) return null;
                double? gap = CadServices.LispCay.So(a[3]), mi = CadServices.LispCay.So(a[4]);
                return CadServices.TachVaChamCad.Chay(doc, GroCongTac.TenCheDo(GroCongTac.DocCheDo(che)),
                    CadServices.LispCay.Ds(a[1]), CadServices.LispCay.Ds(a[2]), gap ?? 0.0, (int)(mi ?? 0));
            }
            catch (System.Exception ex)
            {
                ZwCadPlugin.OhtaBugBridge.Log("GRO/GroBuocCommands", ex);
                doc.Editor?.WriteMessage("\n[GRO .NET] Loi tach va cham khung in: " + ex.Message + " -> dung ban lisp.");
                return null;
            }
        }

        [LispFunction("GRO_NET_CUNG_BO_GOC")]
        public static object LispCungBoGoc(ResultBuffer rb)
        {
            Document doc = Application.DocumentManager.MdiActiveDocument;
            if (doc == null || rb == null) return null;
            try
            {
                List<object> a = CadServices.LispCay.Doc(rb);
                if (a.Count < 4 || !(a[0] is string che)) return null;
                return CadServices.CungBoGocCad.Chay(doc, GroCongTac.TenCheDo(GroCongTac.DocCheDo(che)), a[1],
                    CadServices.LispCay.Ds(a[2]), CadServices.LispCay.Ds(a[3]));
            }
            catch (System.Exception ex)
            {
                ZwCadPlugin.OhtaBugBridge.Log("GRO/GroBuocCommands", ex);
                doc.Editor?.WriteMessage("\n[GRO .NET] Loi cung bo goc: " + ex.Message);
                return null;
            }
        }

        private static IList<ObjectId> IdsCua(object o) => o is SelectionSet s ? s.GetObjectIds() : new ObjectId[0];

        [LispFunction("GRO_NET_DOC_TEXT_3B")]
        public static object LispDocText3b(ResultBuffer rb) => Goi3b(rb, "doc text so", (doc, che, a) =>
            a.Count < 3 ? null : CadServices.Dim3bCad.DocText(doc, che, IdsCua(a[1]), IdsCua(a[2])));

        [LispFunction("GRO_NET_DIM_KHOP_3B")]
        public static object LispDimKhop3b(ResultBuffer rb) => Goi3b(rb, "khop dim", (doc, che, a) =>
            a.Count < 7 ? null : CadServices.Dim3bCad.DimKhop(doc, che, CadServices.LispCay.Ds(a[1]), CadServices.LispCay.Ds(a[2]),
                CadServices.LispCay.Ds(a[3]), CadServices.LispCay.Ds(a[4]), CadServices.LispCay.Ds(a[5]), CadServices.LispCay.Ds(a[6])));

        [LispFunction("GRO_NET_CHUYEN_LAYER_3B")]
        public static object LispChuyenLayer3b(ResultBuffer rb) => Goi3b(rb, "chuyen layer", (doc, che, a) =>
            a.Count < 4 || !(a[1] is string lay) ? null : CadServices.Dim3bCad.ChuyenLayer(doc, che, lay, IdsCua(a[2]), CadServices.LispCay.Ds(a[3])));

        private static object Goi3b(ResultBuffer rb, string ten, Func<Document, string, List<object>, object> f)
        {
            Document doc = Application.DocumentManager.MdiActiveDocument;
            if (doc == null || rb == null) return null;
            try
            {
                List<object> a = CadServices.LispCay.Doc(rb);
                if (a.Count == 0 || !(a[0] is string che)) return null;
                return f(doc, GroCongTac.TenCheDo(GroCongTac.DocCheDo(che)), a);
            }
            catch (System.Exception ex)
            {
                ZwCadPlugin.OhtaBugBridge.Log("GRO/GroBuocCommands", ex);
                doc.Editor?.WriteMessage("\n[GRO .NET] Loi " + ten + ": " + ex.Message);
                return null;
            }
        }

        [LispFunction("GRO_NET_TIEN_DO")]
        public static object LispTienDo(ResultBuffer rb)
        {
            try
            {
                List<string> a = ChuoiTuRb(rb);
                ViewModels.GuroTabViewModel.BaoTienDo(a.Count > 0 ? a[0] : "");
            }
            catch { }
            return true;
        }

        [LispFunction("GRO_NET_GHEP_HC")]
        public static object LispGhepHc(ResultBuffer rb)
        {
            Document doc = Application.DocumentManager.MdiActiveDocument;
            if (doc == null || rb == null) return null;
            try
            {
                List<object> a = CadServices.LispCay.Doc(rb);
                if (a.Count >= 2 && a[0] is string cheS && a[1] is string)
                    return CadServices.GhepHinhChieuCad.Chay(doc, GroCongTac.TenCheDo(GroCongTac.DocCheDo(cheS)), CadServices.GhepHinhChieuCad.TuChuoi(a.GetRange(1, a.Count - 1)));
                if (a.Count < 8 || !(a[0] is string che)) return null;
                return CadServices.GhepHinhChieuCad.Chay(doc, GroCongTac.TenCheDo(GroCongTac.DocCheDo(che)), a.GetRange(1, 7));
            }
            catch (System.Exception ex)
            {
                ZwCadPlugin.OhtaBugBridge.Log("GRO/GroBuocCommands", ex);
                doc.Editor?.WriteMessage("\n[GRO .NET] Loi ghep hinh chieu: " + ex.Message);
                return null;
            }
        }

        [LispFunction("GRO_NET_DS_CHI_TIET")]
        public static object LispDsChiTiet(ResultBuffer rb)
        {
            Document doc = Application.DocumentManager.MdiActiveDocument;
            if (doc == null || rb == null) return null;
            try
            {
                List<object> a = CadServices.LispCay.Doc(rb);
                if (a.Count < 3 || !(a[0] is string che)) return null;
                IList<ObjectId> ids = a[1] is SelectionSet ss ? (IList<ObjectId>)ss.GetObjectIds() : new ObjectId[0];
                return CadServices.ChiaNetCatCad.Chay(doc, GroCongTac.TenCheDo(GroCongTac.DocCheDo(che)), ids, CadServices.LispCay.Ds(a[2]));
            }
            catch (System.Exception ex)
            {
                ZwCadPlugin.OhtaBugBridge.Log("GRO/GroBuocCommands", ex);
                doc.Editor?.WriteMessage("\n[GRO .NET] Loi danh sach chi tiet: " + ex.Message + " -> dung ban lisp.");
                return null;
            }
        }

        [LispFunction("GRO_NET_DONG_KHUNG")]
        public static object LispDongKhung(ResultBuffer rb)
        {
            Document doc = Application.DocumentManager.MdiActiveDocument;
            if (doc == null || rb == null) return null;
            try
            {
                List<object> a = CadServices.LispCay.Doc(rb);
                if (a.Count < 2 || !(a[0] is string che)) return null;
                return CadServices.DongKhungCad.Chay(doc, GroCongTac.TenCheDo(GroCongTac.DocCheDo(che)), CadServices.LispCay.Ds(a[1]));
            }
            catch (System.Exception ex)
            {
                ZwCadPlugin.OhtaBugBridge.Log("GRO/GroBuocCommands", ex);
                doc.Editor?.WriteMessage("\n[GRO .NET] Loi dong khung: " + ex.Message + " -> dung ban lisp.");
                return null;
            }
        }

        [CommandMethod("GROCS")]
        public static void LenhGroCs()
        {
            OhtaBugBridge.Run("GROCS", () =>
            {
                Document doc = Application.DocumentManager.MdiActiveDocument;
                if (doc == null) return;
                Editor ed = doc.Editor;
                while (true)
                {
                    ed.WriteMessage("\n=== Che do tung buoc GRO (lisp / ab = so A/B / cs = chay C#) ===");
                    foreach (var b in GroCongTac.Buoc)
                        ed.WriteMessage("\n  " + b.Key.PadRight(10) + GroCongTac.TenCheDo(DocCheDo(b.Key)).PadRight(6) + b.Value);
                    var po = new PromptStringOptions("\nTen buoc can doi (Enter = thoat, TAT = tat het ve lisp): ") { AllowSpaces = false };
                    PromptResult r = ed.GetString(po);
                    if (r.Status != PromptStatus.OK || string.IsNullOrWhiteSpace(r.StringResult)) return;
                    string ma = GroCongTac.ChuanMa(r.StringResult);
                    if (ma == "tat")
                    {
                        foreach (var b in GroCongTac.Buoc) GhiCheDo(b.Key, CheDoBuoc.Lisp);
                        ed.WriteMessage("\nDa dua MOI buoc ve lisp.");
                        continue;
                    }
                    if (!GroCongTac.LaBuoc(ma)) { ed.WriteMessage("\nKhong co buoc \"" + ma + "\"."); continue; }
                    var pk = new PromptKeywordOptions("\nChe do cho " + ma + " [Lisp/Ab/Cs]: ");
                    pk.Keywords.Add("Lisp");
                    pk.Keywords.Add("Ab");
                    pk.Keywords.Add("Cs");
                    pk.Keywords.Default = GroCongTac.TenCheDo(DocCheDo(ma)) == "ab" ? "Ab" :
                                          GroCongTac.TenCheDo(DocCheDo(ma)) == "cs" ? "Cs" : "Lisp";
                    PromptResult k = ed.GetKeywords(pk);
                    if (k.Status != PromptStatus.OK) return;
                    GhiCheDo(ma, GroCongTac.DocCheDo(k.StringResult));
                    ed.WriteMessage("\nDa dat " + ma + " = " + GroCongTac.TenCheDo(DocCheDo(ma)) + ".");
                }
            });
        }
    }
}
