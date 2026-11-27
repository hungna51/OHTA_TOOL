using System;
using System.Linq;

namespace CsvTool.Core
{
    /// <summary>Chữ ケガキ / スリット trước khi TXTEXP vào file A: chữ viết bằng kiểu mặc định thì đổi sang font viền TXT (txt.shx).</summary>
    public static class ChuFileA
    {
        public const string KieuTxt = "OHTA_TXT";

        /// <summary>
        /// Đổi khi chữ dùng kiểu mặc định (Standard / Text, hoặc font Gothic như MS PGothic của bản vẽ AI) và chỉ có ký tự ASCII
        /// (txt.shx không có chữ Nhật). Chữ cố ý đặt font khác, hoặc MTEXT có mã \f đổi font trong chữ, giữ nguyên.
        /// </summary>
        public static bool DoiSangTxt(string tenKieu, string fileFont, string noiDung)
        {
            if (string.IsNullOrEmpty(noiDung) || noiDung.Any(c => c > 0x7E) || noiDung.IndexOf("\\f", StringComparison.OrdinalIgnoreCase) >= 0) return false;
            bool macDinh = string.Equals(tenKieu, "Standard", StringComparison.OrdinalIgnoreCase) || string.Equals(tenKieu, "Text", StringComparison.OrdinalIgnoreCase);
            return macDinh || (fileFont ?? "").IndexOf("gothic", StringComparison.OrdinalIgnoreCase) >= 0;
        }
    }
}
