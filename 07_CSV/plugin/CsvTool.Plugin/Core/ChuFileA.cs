using System;
using System.Linq;

namespace CsvTool.Core
{
    public static class ChuFileA
    {
        public const string KieuTxt = "OHTA_TXT";

        public static bool DoiSangTxt(string tenKieu, string fileFont, string noiDung)
        {
            if (string.IsNullOrEmpty(noiDung) || noiDung.Any(c => c > 0x7E) || noiDung.IndexOf("\\f", StringComparison.OrdinalIgnoreCase) >= 0) return false;
            bool macDinh = string.Equals(tenKieu, "Standard", StringComparison.OrdinalIgnoreCase) || string.Equals(tenKieu, "Text", StringComparison.OrdinalIgnoreCase);
            return macDinh || (fileFont ?? "").IndexOf("gothic", StringComparison.OrdinalIgnoreCase) >= 0;
        }
    }
}
