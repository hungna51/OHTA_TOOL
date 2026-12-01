using System;
using System.Globalization;
using System.Linq;
using System.Text;

namespace ZwCadPlugin.Core
{
    public static class DocText3b
    {
        public const int KhongPhai = 0, Dai = 1, Lo = 2, Goc = 3;

        public sealed class KetQua
        {
            public int Loai;
            public double V;
            public string Txt;
            public bool LaPhi;
        }

        private static readonly int[] MaDo = { 176, 65439, 223, 12444, 186, 730 };
        private static readonly int[] MaPhiRaw = { 966, 934, 981, 8709, 8960, 248, 216, 1060, 1092 };
        private static readonly int[] MaPhiTxt = { 966, 934, 981, 8709, 8960, 248, 216 };
        private static readonly string[] KyHieuPhi =
        {
            "%%C", "φ", "ϕ", "Φ", "ø", "Ø", "⌀", "∅", "DIA.", "DIA", "R",
        };

        public static KetQua PhanLoai(string raw)
        {
            if (raw == null) return null;
            string rawU = GiaiEscape(raw);
            string txt = BoMaMtext(rawU);
            string up = txt.ToUpperInvariant(), rawUp = rawU.ToUpperInvariant();
            if (txt.Length == 0 || txt.Length > 35 || !txt.Any(c => c >= '0' && c <= '9')) return null;
            foreach (string k in new[] { "T=", "T =", "JASM", "SCALE", "DWG", "REV", "KOKUIN", "DATE" })
                if (up.Contains(k)) return null;
            if (SauLaKyTuDac(up, "NO")) return null;
            if (txt.IndexOf('枚') >= 0 || txt.IndexOf('本') >= 0) return null;

            if (up.Contains("%%D") || up.Contains("DEG") || txt.Any(c => MaDo.Contains(c)))
            {
                string s = txt;
                foreach (int c in new[] { 176, 65439, 12444, 186, 730 }) s = s.Replace(((char)c).ToString(), "");
                foreach (string k in new[] { "%%d", "%%D", "DEG", "deg", " " }) s = s.Replace(k, "");
                double? v = SoDo(s);
                if (v != null && v > 0.0 && v < 360.0) return new KetQua { Loai = Goc, V = v.Value, Txt = txt };
            }

            bool laQ = CoQ(txt);
            bool laPhi = laQ || rawUp.Contains("%%C") || rawUp.Contains("DIA") || up.Contains("%%C") || up.Contains("DIA")
                         || rawU.Any(c => MaPhiRaw.Contains(c)) || txt.Any(c => MaPhiTxt.Contains(c));
            if (laPhi || rawUp.Contains("TAP") || rawUp.Contains("DRILL") || up.Contains("TAP") || up.Contains("DRILL")
                || (CoR(up) && !up.Contains("REV")) || (CoR(rawUp) && !rawUp.Contains("REV")))
            {
                double? v = SoSauKyHieu(txt) ?? SoSauKyHieu(rawU) ?? SoDo(txt);
                if (v != null && v > 0.0) return new KetQua { Loai = Lo, V = v.Value, Txt = txt, LaPhi = laPhi };
            }

            double? vd = SoDo(txt) ?? SoDo(rawU);
            if (vd != null && vd > 0.0) return new KetQua { Loai = Dai, V = vd.Value, Txt = txt };
            return null;
        }

        private static bool CoQ(string s)
        {
            for (int i = 0; i + 1 < s.Length; i++)
                if (s[i] == '?' && (char.IsDigit(s[i + 1]) && s[i + 1] < 128 || (s[i + 1] == ' ' && i + 2 < s.Length && s[i + 2] >= '0' && s[i + 2] <= '9')))
                    return true;
            return false;
        }

        private static bool CoR(string up)
        {
            for (int i = 0; i + 1 < up.Length; i++)
                if (up[i] == 'R' && (up[i + 1] >= '0' && up[i + 1] <= '9' || !LaChuSoAscii(up[i + 1]))) return true;
            return false;
        }

        private static bool SauLaKyTuDac(string up, string tien)
        {
            for (int i = up.IndexOf(tien, StringComparison.Ordinal); i >= 0; i = up.IndexOf(tien, i + 1, StringComparison.Ordinal))
                if (i + tien.Length < up.Length && !LaChuSoAscii(up[i + tien.Length])) return true;
            return false;
        }

        private static bool LaChuSoAscii(char c) => (c >= '0' && c <= '9') || (c >= 'A' && c <= 'Z') || (c >= 'a' && c <= 'z');

        public static double? SoSauKyHieu(string txt)
        {
            string up = txt.ToUpperInvariant();
            foreach (string k in KyHieuPhi)
            {
                int pos = up.IndexOf(k.ToUpperInvariant(), StringComparison.Ordinal);
                if (pos >= 0 && (k != "R" || !up.Contains("REV"))) return SoDo(txt.Substring(pos + k.Length));
            }
            return SoDo(txt);
        }

        public static double? SoDo(string txt)
        {
            txt = txt.Replace(",", "").Replace(" ", "");
            int g = txt.IndexOf('-');
            if (g >= 0) txt = txt.Substring(g + 1);
            var sb = new StringBuilder();
            foreach (char c in txt)
            {
                if ((c >= '0' && c <= '9') || c == '.') sb.Append(c);
                else if (sb.Length > 0) break;
            }
            string s = sb.ToString();
            if (s.Length == 0 || s == ".") return null;
            return double.TryParse(s, NumberStyles.AllowDecimalPoint, CultureInfo.InvariantCulture, out double v) ? v : (double?)null;
        }

        public static string GiaiEscape(string s)
        {
            var sb = new StringBuilder();
            for (int i = 0; i < s.Length; i++)
            {
                if (s[i] == '\\' && i + 6 < s.Length && s[i + 1] == 'U' && s[i + 2] == '+'
                    && int.TryParse(s.Substring(i + 3, 4), NumberStyles.HexNumber, CultureInfo.InvariantCulture, out int u))
                {
                    sb.Append((char)u);
                    i += 6;
                }
                else sb.Append(s[i]);
            }
            return sb.ToString();
        }

        public static string BoMaMtext(string s)
        {
            var sb = new StringBuilder();
            int i = 0;
            while (i < s.Length)
            {
                char c = s[i++];
                if (c == '\\')
                {
                    if (i >= s.Length) break;
                    char n = s[i];
                    if (n == 'P' || n == '~') { sb.Append(' '); i++; }
                    else if (n == '\\' || n == '{' || n == '}') { sb.Append(n); i++; }
                    else if ("LlOoKkX".IndexOf(n) >= 0) i++;
                    else if ("ACFfHQTWpS".IndexOf(n) >= 0)
                    {
                        i++;
                        while (i < s.Length && s[i] != ';')
                        {
                            char c2 = s[i++];
                            if (n == 'S' && c2 != '^' && c2 != '#' && c2 != '/') sb.Append(c2);
                        }
                        if (i < s.Length) i++;
                    }
                    else sb.Append('\\');
                }
                else if (c == '{' || c == '}') { }
                else sb.Append(c);
            }
            return sb.ToString();
        }
    }
}
