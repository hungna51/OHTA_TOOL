using System;
using System.Collections.Generic;
using System.Globalization;
using System.Linq;
using System.Text;
using System.Text.RegularExpressions;

namespace CsvTool.Core
{
    public sealed class ThongTinTam
    {
        public int LoNho, LoLon, Tappu, Sara, PitchiSoLan, PitchiDai, Vat;
        public List<(int Dai, int SoLuong)> DuongBe = new List<(int, int)>();
        public string LoaiGiaCong = "", CheDoTinh = "", GiaBaoGia = "", TienVatLieu = "";
        public bool GiaTay;
    }

    public static class ThongTinTamParser
    {
        private static readonly Regex EscapeU = new Regex(@"\\U\+([0-9A-Fa-f]{4})");

        public static List<string> TachDong(string noiDung, bool laMtext)
        {
            var kq = new List<string>();
            if (noiDung == null) return kq;
            string txt = laMtext ? BoBocMtext(MtextPhang(noiDung)) : noiDung;
            foreach (string p in txt.Replace("\\P", "\n").Split('\n'))
                kq.Add(p.Trim(' ', '\r'));
            return kq;
        }

        public static string MtextPhang(string noiDung)
        {
            string s = noiDung ?? "", font = null;
            var sb = new StringBuilder();
            for (int i = 0; i < s.Length; i++)
            {
                char c = s[i];
                if (c == '{' || c == '}') continue;
                if (c != '\\' || i + 1 >= s.Length) { sb.Append(c); continue; }
                char n = s[i + 1];
                if (n == 'P') { sb.Append("\\P"); i++; }
                else if (n == '\\' || n == '{' || n == '}') { sb.Append('\\').Append(n); i++; }
                else if (n == '~') { sb.Append(' '); i++; }
                else if (n == 'U' || n == 'u') sb.Append(c);
                else if ("LlOoKkNn".IndexOf(n) >= 0) i++;
                else
                {
                    int ket = s.IndexOf(';', i);
                    if (ket < 0) { i++; continue; }
                    string ma = s.Substring(i, ket - i + 1);
                    if (n == 'S') sb.Append(ma.Substring(2, ma.Length - 3).Replace('^', '/').Replace('#', '/'));
                    else if ((n == 'f' || n == 'F') && font == null) font = ma;
                    i = ket;
                }
            }
            return font == null ? sb.ToString() : "{" + font + sb + "}";
        }

        public static string BoBocMtext(string txt)
        {
            txt = txt.Replace("\\P", "\n");
            if (txt.Length > 2 && txt.StartsWith("{\\"))
            {
                int c = txt.IndexOf(';');
                if (c >= 0) txt = txt.Substring(c + 1);
                if (txt.EndsWith("}")) txt = txt.Substring(0, txt.Length - 1);
            }
            return txt;
        }

        public static string ChuanHoa(string s)
        {
            s = EscapeU.Replace(s ?? "", m => ((char)int.Parse(m.Groups[1].Value, NumberStyles.HexNumber)).ToString());
            var sb = new StringBuilder();
            foreach (char ch in s.Normalize(NormalizationForm.FormD))
            {
                if (CharUnicodeInfo.GetUnicodeCategory(ch) == UnicodeCategory.NonSpacingMark) continue;
                sb.Append(ch == 'đ' ? 'd' : ch == 'Đ' ? 'D' : ch);
            }
            return sb.ToString().Normalize(NormalizationForm.FormC).ToUpperInvariant();
        }

        public static int Atoi(string s)
        {
            if (string.IsNullOrEmpty(s)) return 0;
            Match m = Regex.Match(s, @"^\s*[+-]?\d+");
            return m.Success && int.TryParse(m.Value.Trim(), out int n) ? n : 0;
        }

    }
}
