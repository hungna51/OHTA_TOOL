using System;
using System.Collections.Generic;

namespace ZwCadPlugin.Core
{
    public sealed class DimNetVao
    {
        public string Handle;
        public string Loai;
        public string Layer;
        public bool Giay;
        public bool LaKhoi;
        public Hop Bb;
    }

    public static class LocDimNet
    {
        public sealed class KetQua
        {
            public List<DimNetVao> Lines = new List<DimNetVao>();
            public List<DimNetVao> Arcs = new List<DimNetVao>();
            public List<DimNetVao> Natives = new List<DimNetVao>();
        }

        private static readonly string[] LayerDauRa =
            { "2-F-NAME", "3-KEGAKI", "CANH_BAO_CO_DON", "CANH_BAO_LECH", "CANH_BAO_SO_LUONG", "CANH_BAO_KHUNG_CAT", "KHUNG_IN" };

        private static readonly string[] LayerBo = { "KHUNG_IN", "CANH_BAO", "0-KAKOU", "2-F-NAME", "3-KEGAKI" };

        public static string LayerKhungTam { get; set; } = "Khung_IN";

        public static bool TrongGhiChu(Hop bb, IList<Hop> noteBbs)
        {
            if (bb == null || noteBbs == null) return false;
            double cx = (bb.X1 + bb.X2) / 2.0, cy = (bb.Y1 + bb.Y2) / 2.0;
            foreach (Hop nb in noteBbs)
                if (nb != null && cx >= nb.X1 - 1.0 && cx <= nb.X2 + 1.0 && cy >= nb.Y1 - 1.0 && cy <= nb.Y2 + 1.0)
                    return true;
            return false;
        }

        public static bool QuaLoc(DimNetVao n, IList<Hop> noteBbs)
        {
            if (n.Giay || n.LaKhoi || n.Bb == null) return false;
            string lay = PhanLoaiNet.HoaAscii(n.Layer ?? "");
            if (Array.IndexOf(LayerDauRa, lay) >= 0) return false;
            if (!string.IsNullOrEmpty(LayerKhungTam) && lay == PhanLoaiNet.HoaAscii(LayerKhungTam)) return false;
            foreach (string s in LayerBo) if (lay.Contains(s)) return false;
            if (TrongGhiChu(n.Bb, noteBbs)) return false;
            return n.Bb.W < 2000.0 && n.Bb.H < 2000.0;
        }

        public static KetQua Chay(IList<DimNetVao> ss, IList<Hop> noteBbs)
        {
            var kq = new KetQua();
            foreach (DimNetVao n in ss)
            {
                List<DimNetVao> dich = n.Loai == "LINE" ? kq.Lines : n.Loai == "ARC" ? kq.Arcs : n.Loai == "DIMENSION" ? kq.Natives : null;
                if (dich != null && QuaLoc(n, noteBbs)) dich.Add(n);
            }
            kq.Lines.Reverse(); kq.Arcs.Reverse(); kq.Natives.Reverse();
            return kq;
        }
    }
}
