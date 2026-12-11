using System;
using System.Collections.Generic;
using System.Globalization;

namespace ZwCadPlugin.Core
{
    public sealed class NetVk
    {
        public string Handle;
        public string Loai;
        public string Layer;
        public bool Kin;
        public bool CoDau;
        public double X1, Y1, X2, Y2;
    }

    public static class VongKin
    {
        private static readonly CultureInfo Inv = CultureInfo.InvariantCulture;
        private static readonly string[] LoaiNhan = { "LINE", "ARC", "LWPOLYLINE", "POLYLINE", "SPLINE" };

        public static string Khoa(double x, double y) => Tron1(x) + "," + Tron1(y);

        public static string Tron1(double v)
        {
            decimal d;
            if (!decimal.TryParse(v.ToString("G15", Inv), NumberStyles.Float, Inv, out d)) return v.ToString("F1", Inv);
            d = Math.Round(d, 1, MidpointRounding.AwayFromZero);
            if (d == 0m) d = 0m;
            return d.ToString("F1", Inv);
        }

        private sealed class Rec
        {
            public NetVk N;
            public string K1, K2;
        }

        public static List<NetVk> EsVongKin(IList<NetVk> es)
        {
            var recs = new List<Rec>();
            foreach (NetVk n in es)
            {
                if (Array.IndexOf(LoaiNhan, n.Loai) < 0) continue;
                if ((n.Loai == "LWPOLYLINE" || n.Loai == "POLYLINE") && n.Kin) continue;
                if (!n.CoDau) continue;
                recs.Add(new Rec { N = n, K1 = Khoa(n.X1, n.Y1), K2 = Khoa(n.X2, n.Y2) });
            }
            recs.Reverse();
            bool doi = true;
            while (doi && recs.Count > 0)
            {
                doi = false;
                var deg = new Dictionary<string, int>(StringComparer.Ordinal);
                var daDem = new HashSet<string>(StringComparer.Ordinal);
                foreach (Rec r in recs)
                {
                    if (!deg.ContainsKey(r.K1)) deg[r.K1] = 0;
                    if (!deg.ContainsKey(r.K2)) deg[r.K2] = 0;
                    if (r.N.Loai == "LINE" && !daDem.Add(string.CompareOrdinal(r.K1, r.K2) < 0 ? r.K1 + "|" + r.K2 : r.K2 + "|" + r.K1)) continue;
                    deg[r.K1] = deg.TryGetValue(r.K1, out int a) ? a + 1 : 1;
                    deg[r.K2] = deg.TryGetValue(r.K2, out int b) ? b + 1 : 1;
                }
                var outl = new List<Rec>();
                foreach (Rec r in recs)
                {
                    if (deg[r.K1] > 1 && deg[r.K2] > 1) outl.Add(r);
                    else doi = true;
                }
                outl.Reverse();
                recs = outl;
            }
            var kq = new List<NetVk>(recs.Count);
            foreach (Rec r in recs) kq.Add(r.N);
            return kq;
        }

        public static List<NetVk> TrenLayer(string layGoc, IList<NetVk> ss)
        {
            string lh = PhanLoaiNet.HoaAscii(layGoc ?? "");
            var es = new List<NetVk>();
            foreach (NetVk n in ss) if (n.Layer != null && PhanLoaiNet.HoaAscii(n.Layer) == lh) es.Add(n);
            es.Reverse();
            return EsVongKin(es);
        }
    }
}
