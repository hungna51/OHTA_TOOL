using System;
using System.Collections.Generic;
using System.Linq;

namespace ZwCadPlugin.Core
{
    public static class GuroTabLayer
    {
        public static List<LayerMuc> KhungItTruoc(List<LayerMuc> ds, bool coLoc)
        {
            if (ds == null) return new List<LayerMuc>();
            if (!coLoc) return ds;
            return ds.OrderBy(m => m.SoLuong).ThenBy(m => m.Ten, StringComparer.Ordinal).ToList();
        }

        public static LayerMuc Chon(List<LayerMuc> ds, string daChon)
        {
            if (ds == null || ds.Count == 0) return null;
            if (!string.IsNullOrEmpty(daChon))
                foreach (LayerMuc m in ds)
                    if (string.Equals(m.Ten, daChon, StringComparison.Ordinal)) return m;
            return ds[0];
        }
    }

    public static class TenKhungTam
    {
        public const string MacDinh = "Khung_IN";

        private const string KyTuCam = "<>/\\\":;?*|=,`";

        public static string ChuanHoa(string ten)
        {
            string t = (ten ?? "").Trim();
            return t.Length == 0 ? MacDinh : t;
        }

        public static string Loi(string ten)
        {
            string t = ChuanHoa(ten);
            foreach (char c in t)
                if (KyTuCam.IndexOf(c) >= 0)
                    return "Tên layer không được có ký tự  " + c + "  (cấm: < > / \\ \" : ; ? * | = , `).";
            return null;
        }
    }
}
