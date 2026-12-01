using System;
using System.Collections.Generic;
using System.Linq;

namespace ZwCadPlugin.Core
{
    public sealed class LayerMuc
    {
        public string Ten { get; }
        public string HienThi { get; }
        public int SoLuong { get; }

        public LayerMuc(string ten, string hienThi, int soLuong)
        {
            Ten = ten;
            HienThi = hienThi;
            SoLuong = soLuong;
        }

        public override string ToString() => HienThi;
    }

    public static class LayerRanking
    {
        public static int SoDinhGon(IList<double[]> dinh, double dungSai = 1e-6)
        {
            if (dinh == null) return 0;
            int n = dinh.Count;
            if (n > 1)
            {
                double[] a = dinh[0], b = dinh[n - 1];
                if (Math.Abs(a[0] - b[0]) <= dungSai && Math.Abs(a[1] - b[1]) <= dungSai) n--;
            }
            return n;
        }

        public static bool LaKhung(int soDinhGon, bool kin, bool phang, bool chi4)
        {
            if (!kin || !phang || soDinhGon < 3) return false;
            return chi4 ? soDinhGon == 4 : soDinhGon >= 3;
        }

        public static List<KeyValuePair<string, int>> SapXep(IEnumerable<KeyValuePair<string, int>> dem)
        {
            return dem.OrderByDescending(kv => kv.Value)
                      .ThenBy(kv => kv.Key, StringComparer.Ordinal)
                      .ToList();
        }

        public static List<LayerMuc> DanhSachKhung(IDictionary<string, int> soKhung,
                                                   IEnumerable<string> tatCaLayer,
                                                   out bool coLoc)
        {
            var co = SapXep(soKhung.Where(kv => kv.Value > 0));
            if (co.Count > 0)
            {
                coLoc = true;
                return co.Select(kv => new LayerMuc(kv.Key, kv.Key + "  (" + kv.Value + " khung)", kv.Value))
                         .ToList();
            }
            coLoc = false;
            var ten = tatCaLayer.OrderBy(t => t, StringComparer.Ordinal).ToList();
            if (ten.Count == 0) ten.Add("0");
            return ten.Select(t => new LayerMuc(t, t, 0)).ToList();
        }

        public static List<LayerMuc> DanhSachXln(IDictionary<string, int> soDoiTuong,
                                                 IEnumerable<string> tatCaLayer)
        {
            var dem = new Dictionary<string, int>(StringComparer.Ordinal);
            foreach (string t in tatCaLayer) dem[t] = 0;
            foreach (var kv in soDoiTuong) dem[kv.Key] = kv.Value;
            if (dem.Count == 0) dem["0"] = 0;
            return SapXep(dem).Select(kv => new LayerMuc(kv.Key, kv.Key + "  (" + kv.Value + " doi tuong)", kv.Value))
                              .ToList();
        }
    }
}
