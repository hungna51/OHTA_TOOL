using System;
using System.Collections.Generic;

namespace ZwCadPlugin.Core
{
    public sealed class DimDk
    {
        public Hop Bb;
        public bool ChacChan;
    }

    public sealed class TamDk
    {
        public int Tid;
        public Hop TBb;
        public List<Hop> HinhBb = new List<Hop>();
        public List<DimDk> Dims = new List<DimDk>();
        public bool CoKhoi;
        public Hop KhoiBb;
    }

    public static class DongKhung
    {
        public sealed class KetQua
        {
            public Hop BbFinal;
            public List<bool> GiuDim = new List<bool>();
        }

        public static Hop Gop(Hop a, Hop b)
        {
            if (a == null) return b;
            if (b == null) return a;
            return new Hop(Math.Min(a.X1, b.X1), Math.Min(a.Y1, b.Y1), Math.Max(a.X2, b.X2), Math.Max(a.Y2, b.Y2));
        }

        public static bool Chong(Hop a, Hop b) => a.X1 <= b.X2 && a.X2 >= b.X1 && a.Y1 <= b.Y2 && a.Y2 >= b.Y1;

        public static List<KetQua> Chay(IList<TamDk> tams)
        {
            Hop HopTamKhac(TamDk o) => o.CoKhoi ? Gop(o.TBb, o.KhoiBb) : o.TBb;

            var ds = new List<KetQua>();
            foreach (TamDk t in tams)
            {
                var kq = new KetQua();
                Hop cbbDims = null;
                foreach (DimDk d in t.Dims)
                {
                    bool bo = false;
                    if (!d.ChacChan)
                        foreach (TamDk ot in tams)
                        {
                            if (ot.Tid == t.Tid) continue;
                            Hop ob = HopTamKhac(ot);
                            if (ob != null && Chong(d.Bb, ob)) { bo = true; break; }
                        }
                    kq.GiuDim.Add(!bo);
                    if (!bo) cbbDims = Gop(cbbDims, d.Bb);
                }
                Hop cbbShapes = null;
                foreach (Hop h in t.HinhBb) cbbShapes = Gop(cbbShapes, h);
                Hop bbGeom = cbbShapes != null && cbbDims != null ? Gop(cbbShapes, cbbDims) : cbbShapes ?? cbbDims;
                Hop tot = bbGeom != null ? Gop(bbGeom, t.TBb) : t.TBb;
                if (t.CoKhoi && t.KhoiBb != null) tot = Gop(tot, t.KhoiBb);

                double padX = 15.0, padY = 15.0;
                foreach (TamDk ot in tams)
                {
                    if (ot.Tid == t.Tid) continue;
                    Hop ob = HopTamKhac(ot);
                    double gx = Math.Max(0.0, Math.Max(ob.X1 - tot.X2, tot.X1 - ob.X2));
                    if (gx > 0.0 && gx < 35.0) padX = Math.Min(padX, Math.Max(2.0, gx / 2.0 - 2.0));
                    double gy = Math.Max(0.0, Math.Max(ob.Y1 - tot.Y2, tot.Y1 - ob.Y2));
                    if (gy > 0.0 && gy < 35.0) padY = Math.Min(padY, Math.Max(2.0, gy / 2.0 - 2.0));
                }
                kq.BbFinal = new Hop(tot.X1 - padX, tot.Y1 - padY, tot.X2 + padX, tot.Y2 + padY);
                ds.Add(kq);
            }
            return ds;
        }
    }
}
