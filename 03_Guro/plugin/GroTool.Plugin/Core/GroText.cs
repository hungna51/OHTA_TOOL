using System;
using System.Text;
using System.Text.RegularExpressions;

namespace ZwCadPlugin.Core
{
    public static class GroText
    {
        private static readonly Regex DoanCuoi = new Regex(@"-(\s*)(\d+)(\s*)$", RegexOptions.Compiled);

        public static string ThayBangoCuoi(string s, string bangoMoi)
        {
            if (string.IsNullOrEmpty(s) || bangoMoi == null) return s;
            Match m = DoanCuoi.Match(s);
            if (!m.Success) return s;
            Group g = m.Groups[2];
            return s.Substring(0, g.Index) + bangoMoi + s.Substring(g.Index + g.Length);
        }

        public static bool TryDocBangoCuoi(string s, out string bango)
        {
            bango = null;
            if (string.IsNullOrEmpty(s)) return false;
            Match m = DoanCuoi.Match(s);
            if (!m.Success) return false;
            bango = m.Groups[2].Value;
            return true;
        }

        public static bool LaBangoHopLe(string s)
        {
            if (string.IsNullOrWhiteSpace(s)) return false;
            s = s.Trim();
            if (!Regex.IsMatch(s, @"^\d+$")) return false;
            return s[0] != '0';
        }

        public static bool LaDongBe(string dongFname)
        {
            if (dongFname == null) return false;
            return dongFname.Trim().StartsWith("V=", StringComparison.OrdinalIgnoreCase);
        }

        private static Encoding _cp932;

        public static int Cp932SangUnicode(int b1, int b2)
        {
            try
            {
                if (_cp932 == null)
                {
#if !NETFRAMEWORK
                    Encoding.RegisterProvider(CodePagesEncodingProvider.Instance);
#endif
                    _cp932 = Encoding.GetEncoding(932, EncoderFallback.ExceptionFallback, DecoderFallback.ExceptionFallback);
                }
                if (b1 < 0 || b1 > 255 || b2 < 0 || b2 > 255) return -1;
                byte[] by = b2 > 0 ? new[] { (byte)b1, (byte)b2 } : new[] { (byte)b1 };
                string s = _cp932.GetString(by);
                return s.Length == 1 ? s[0] : -1;
            }
            catch
            {
                return -1;
            }
        }

        public static string TenMau(int c)
        {
            if (c <= 0) return "Khong xac dinh";
            switch (c)
            {
                case 1: return "1 - Red (Do)";
                case 2: return "2 - Yellow (Vang)";
                case 3: return "3 - Green (Xanh la)";
                case 4: return "4 - Cyan (Da troi)";
                case 5: return "5 - Blue (Xanh duong)";
                case 6: return "6 - Magenta (Tim)";
                case 7: return "7 - White (Trang)";
                case 8: return "8 - Dark Gray";
                case 9: return "9 - Light Gray";
                default: return c + " (Mau CAD)";
            }
        }
    }
}
