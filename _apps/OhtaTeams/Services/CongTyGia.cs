using System;
using System.Collections.Generic;
using System.IO;
using System.Security.Cryptography;
using CsvTool.Core;

namespace TeamsTool.Services
{
    /// <summary>
    /// Danh sách công ty của bảng giá cho ô "Công ty (tính giá)" ở phòng 1: đọc bản sao bảng giá tab CSV đã lưu trên máy
    /// (%LOCALAPPDATA%\OHTA_TOOL\csv_bang_gia.bin, DPAPI theo tài khoản Windows) — không cần mạng, không cần mật khẩu database.
    /// Máy chưa mở tab CSV lần nào → danh sách rỗng (ô vẫn gõ tay được).
    /// </summary>
    public static class CongTyGia
    {
        // shortcut: muối + đường dẫn chép từ CsvTool NguonGiaCoDem (2 bên không tham chiếu nhau); đổi ở đó thì đổi cả đây
        private static readonly byte[] Muoi = System.Text.Encoding.ASCII.GetBytes("OHTA-CSV-BANGGIA");
        private static string FileDem => Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData), "OHTA_TOOL", "csv_bang_gia.bin");

        private static List<MucCongTy> _ds;
        private static DateTime _luc;

        public static List<MucCongTy> Ds()
        {
            try
            {
                if (!File.Exists(FileDem)) return new List<MucCongTy>();
                DateTime luc = File.GetLastWriteTimeUtc(FileDem);
                if (_ds == null || luc != _luc)
                {
                    _ds = CongTyTim.Ds(BangGia.TuByte(ProtectedData.Unprotect(File.ReadAllBytes(FileDem), Muoi, DataProtectionScope.CurrentUser)));
                    _luc = luc;
                }
                return _ds;
            }
            catch (Exception) { return new List<MucCongTy>(); }
        }

        /// <summary>Các tên chuẩn khớp chữ đã gõ / chữ ở cột Teams, khớp đúng đứng đầu.</summary>
        public static List<MucCongTy> GoiY(string tim) => string.IsNullOrWhiteSpace(tim) ? Ds() : CongTyTim.Loc(Ds(), tim);
    }
}
