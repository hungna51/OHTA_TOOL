using System.Collections.Generic;
using System.Globalization;
#if ZWCAD
using ZwSoft.ZwCAD.ApplicationServices;
using ZwSoft.ZwCAD.DatabaseServices;
using ZwSoft.ZwCAD.Runtime;
#else
using Autodesk.AutoCAD.ApplicationServices;
using Autodesk.AutoCAD.DatabaseServices;
using Autodesk.AutoCAD.Runtime;
#endif
using ZwCadPlugin.Core;

namespace ZwCadPlugin.CadServices
{
    public static class GhepHinhChieuCad
    {
        private static readonly CultureInfo Inv = CultureInfo.InvariantCulture;

        private static int? Vung(object o) => LispCay.So(o) is double d && d >= 0 ? (int)d : (int?)null;

        public static List<object> TuChuoi(List<object> dong)
        {
            var hinh = new List<object>(); var cho = new List<object>(); var cum = new List<object>();
            var cat = new List<object>(); double ray = 0, vung = 0, nKhung = 0;
            foreach (object o in dong)
            {
                string[] p = (o as string ?? "").Split('|');
                double D(int i) => i < p.Length && double.TryParse(p[i], NumberStyles.Float, Inv, out double d) ? d : 0;
                switch (p[0])
                {
                    case "S": hinh.Add(new List<object> { D(1), D(2), D(3), D(4), D(5), D(6) }); break;
                    case "P": cho.Add(D(1)); break;
                    case "B":
                        var ids = new List<object>();
                        foreach (string t in (p.Length > 3 ? p[3] : "").Split(new[] { ',' }, System.StringSplitOptions.RemoveEmptyEntries))
                            if (double.TryParse(t, NumberStyles.Float, Inv, out double h)) ids.Add(h);
                        cum.Add(new List<object> { D(1), D(2), ids });
                        break;
                    case "C": cat.Add(new List<object> { D(1), D(2), D(3), D(4), D(5), D(6) }); break;
                    case "M": ray = D(1); vung = D(2); nKhung = D(3); break;
                }
            }
            return new List<object> { hinh, cho, cum, ray, vung, nKhung, cat };
        }

        public static object Chay(Document doc, string cheDo, List<object> a)
        {
            var sw = System.Diagnostics.Stopwatch.StartNew();
            var tatCa = new List<GhepHinhChieu.Hinh>();
            foreach (object o in LispCay.Ds(a[0]) ?? new List<object>())
            {
                List<object> s = LispCay.Ds(o);
                if (s == null || s.Count < 6) return Sai(doc, "hinh");
                tatCa.Add(new GhepHinhChieu.Hinh
                {
                    Id = (int)(LispCay.So(s[0]) ?? 0), X1 = LispCay.So(s[1]) ?? 0, Y1 = LispCay.So(s[2]) ?? 0,
                    X2 = LispCay.So(s[3]) ?? 0, Y2 = LispCay.So(s[4]) ?? 0, Vung = Vung(s[5]),
                });
            }
            var cho = new List<int>();
            foreach (object o in LispCay.Ds(a[1]) ?? new List<object>()) cho.Add((int)(LispCay.So(o) ?? 0));
            var cum = new List<GhepHinhChieu.Cum>();
            foreach (object o in LispCay.Ds(a[2]) ?? new List<object>())
            {
                List<object> c = LispCay.Ds(o);
                if (c == null || c.Count < 3) return Sai(doc, "cum");
                var cu = new GhepHinhChieu.Cum { Tid = (int)(LispCay.So(c[0]) ?? 0), Vung = Vung(c[1]) };
                foreach (object h in LispCay.Ds(c[2]) ?? new List<object>()) cu.HinhIds.Add((int)(LispCay.So(h) ?? 0));
                cum.Add(cu);
            }
            var dsCat = new List<GhepHinhChieu.VetCat>();
            foreach (object o in LispCay.Ds(a[6]) ?? new List<object>())
            {
                List<object> v = LispCay.Ds(o);
                if (v == null || v.Count < 6) return Sai(doc, "net cat");
                dsCat.Add(new GhepHinhChieu.VetCat
                {
                    XDiv = LispCay.So(v[0]) ?? 0, Gap = LispCay.So(v[1]) ?? 0, X1 = LispCay.So(v[2]) ?? 0,
                    Y1 = LispCay.So(v[3]) ?? 0, X2 = LispCay.So(v[4]) ?? 0, Y2 = LispCay.So(v[5]) ?? 0,
                });
            }

            List<GhepHinhChieu.LanGhep> kq;
            try
            {
                kq = GhepHinhChieu.Chay(tatCa, cho, cum, LispCay.So(a[3]) ?? 0, (LispCay.So(a[4]) ?? 0) != 0,
                                        (int)(LispCay.So(a[5]) ?? 0), dsCat);
            }
            catch (KeyNotFoundException) { return Sai(doc, "id hinh"); }
            sw.Stop();

            var dump = new DumpBuoc("ghephc");
            foreach (GhepHinhChieu.LanGhep g in kq)
                dump.Dong("G", g.Hinh.ToString(Inv), g.Tam.ToString(Inv), g.D.ToString("0.###", Inv), g.Loai.ToString(Inv));
            dump.Ghi();

            if (cheDo == "ab")
            {
                var r = new List<SoSanh.BanGhi>();
                foreach (GhepHinhChieu.LanGhep g in kq)
                    r.Add(new SoSanh.BanGhi("H" + g.Hinh.ToString(Inv)).Dat("tam", g.Tam.ToString(Inv)));
                GroBuocCommands.PhienHienTai().Dat("ab_ghephc", r);
            }

            var rb = new ResultBuffer();
            rb.Add(new TypedValue((int)LispDataType.ListBegin));
            rb.Add(new TypedValue((int)LispDataType.Int32, kq.Count));
            rb.Add(new TypedValue((int)LispDataType.ListBegin));
            foreach (GhepHinhChieu.LanGhep g in kq)
            {
                rb.Add(new TypedValue((int)LispDataType.ListBegin));
                rb.Add(new TypedValue((int)LispDataType.Int32, g.Hinh));
                rb.Add(new TypedValue((int)LispDataType.Int32, g.Tam));
                rb.Add(new TypedValue((int)LispDataType.Double, g.D));
                rb.Add(new TypedValue((int)LispDataType.Int32, g.Loai));
                rb.Add(new TypedValue((int)LispDataType.ListEnd));
            }
            rb.Add(new TypedValue((int)LispDataType.ListEnd));
            rb.Add(new TypedValue((int)LispDataType.ListEnd));
            doc.Editor?.WriteMessage(string.Format(Inv, "\n[GRO] Ghep hinh chieu (.NET): {0} hinh cho, {1} cum, {2} lan ghep, {3} ms{4}.",
                cho.Count, cum.Count, kq.Count, sw.ElapsedMilliseconds, cheDo == "cs" ? "" : " (chi tinh de so A/B)"));
            return rb;
        }

        private static object Sai(Document doc, string gi)
        {
            doc.Editor?.WriteMessage("\n[GRO .NET] ghep hinh chieu: du lieu " + gi + " sai dang.");
            return null;
        }
    }
}
