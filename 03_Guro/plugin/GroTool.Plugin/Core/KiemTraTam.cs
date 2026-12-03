using System;
using System.Collections.Generic;
using System.Globalization;
using System.Linq;

namespace ZwCadPlugin.Core
{
    public static class KiemTraTam
    {
        public static readonly double[] DoDayChuan =
            { 0.6, 0.8, 1.0, 1.2, 1.6, 2.3, 3.2, 4.5, 6.0, 9.0, 12.0, 16.0, 19.0 };

        public const string SS400 = "SS400";
        public const string SPHC = "SPHC";

        public static bool LaDoDayChuan(double t) => DoDayChuan.Any(x => Math.Abs(x - t) < 1e-6);

        public static string MTheoT(double t) => t + 1e-6 >= 4.5 ? SS400 : SPHC;

        public static bool TryDocSo(string s, out double v)
        {
            return double.TryParse((s ?? string.Empty).Trim().Replace(',', '.'),
                                   NumberStyles.Float, CultureInfo.InvariantCulture, out v);
        }

        public static List<string> Loi(string q, string t, string m, string csvQ, string csvT)
        {
            var loi = new List<string>();
            string qq = (q ?? string.Empty).Trim();
            string tt = (t ?? string.Empty).Trim();
            string mm = (m ?? string.Empty).Trim();

            if (qq.Length == 0) loi.Add("Thiếu Q");
            else if (!GroText.LaBangoHopLe(qq)) loi.Add("Q sai \"" + qq + "\"");

            bool coT = TryDocSo(tt, out double vT);
            if (tt.Length == 0) loi.Add("Thiếu T");
            else if (!coT) loi.Add("T sai \"" + tt + "\"");
            else if (!LaDoDayChuan(vT)) loi.Add("T=" + tt + " không chuẩn");

            if (mm.Length == 0) loi.Add("Thiếu M");
            else if (coT && (string.Equals(mm, SS400, StringComparison.OrdinalIgnoreCase) ||
                             string.Equals(mm, SPHC, StringComparison.OrdinalIgnoreCase)))
            {
                string dung = MTheoT(vT);
                if (!string.Equals(mm, dung, StringComparison.OrdinalIgnoreCase))
                    loi.Add("M không khớp T (T=" + tt + " phải " + dung + ")");
            }

            if (csvQ != null && csvQ.Trim() != qq)
                loi.Add("Q lệch CSV (" + csvQ.Trim() + ")");
            if (csvT != null && coT && TryDocSo(csvT, out double vCsv) && Math.Abs(vCsv - vT) > 1e-6)
                loi.Add("T lệch CSV (" + csvT.Trim() + ")");
            return loi;
        }
    }
}
