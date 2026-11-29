using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Text;
using OhtaTool.Plugin.Core;

namespace AiTool.Core
{
    public enum LoaiDong { TienDo, ThuMuc, KetQua, Loi, Khac }

    /// <summary>
    /// Một dòng OhtaTeams.exe --thu-nhanh-* in ra (giao thức ở _apps\OhtaTeams\Services\ThuNhanhCli.cs):
    /// "@ chữ" tiến độ · "#TM thư mục" · "#KQ json" · "#LOI chữ"; dòng khác (python in ra…) là Khac.
    /// </summary>
    public static class DongExe
    {
        public static (LoaiDong Loai, string Chu) Doc(string dong)
        {
            dong = dong ?? "";
            if (dong.StartsWith("@ ", StringComparison.Ordinal)) return (LoaiDong.TienDo, dong.Substring(2));
            if (dong.StartsWith("#TM ", StringComparison.Ordinal)) return (LoaiDong.ThuMuc, dong.Substring(4).Trim());
            if (dong.StartsWith("#KQ ", StringComparison.Ordinal)) return (LoaiDong.KetQua, dong.Substring(4));
            if (dong.StartsWith("#LOI ", StringComparison.Ordinal)) return (LoaiDong.Loi, dong.Substring(5));
            return (LoaiDong.Khac, dong);
        }
    }

    /// <summary>Một lần thử (thư mục trong %LOCALAPPDATA%\OHTA_TOOL\thu_nhanh, dùng chung với cửa sổ Thử nhanh của OhtaTeams).</summary>
    public sealed class LanThu
    {
        public string ThuMuc, Gio = "", MoTa = "", ChiTiet = "", Anh, Xem, Dxf, ChiTietJson, Loi;
        public string MaPy, NhatKyTinhChinh = "";
        public bool CoHoanTac;
        public List<string> CanhBao = new List<string>();
        /// <summary>Hình chưa có mẫu biên dạng (chua_co / mẫu không có trong thư viện) → hiện nút AI viết mẫu.</summary>
        public bool CanMau;
        /// <summary>Giá trị AI tự suy vì khách không ghi số — phần vẽ từ đó tô vàng trong DXF, người dùng xác nhận.</summary>
        public List<string> CanXacNhan = new List<string>();
        /// <summary>Thông tin bổ sung người dùng gửi kèm ảnh (thắng hình) và chỗ AI thấy ghi chú khác hình.</summary>
        public string GhiChuNguoi = "";
        public List<string> MauThuan = new List<string>();

        public bool CoDxf => Dxf != null && File.Exists(Dxf);
        public bool CoMaPy => MaPy != null && File.Exists(MaPy);

        /// <summary>JSON sau "#KQ": một lần thử hoặc mảng (--thu-nhanh-ds). Hỏng → danh sách rỗng.</summary>
        public static List<LanThu> TuJson(string json)
        {
            object goc;
            try { goc = JsonLite.Parse(json); }
            catch (Exception) { return new List<LanThu>(); }
            IEnumerable<object> ds = goc is List<object> mang ? mang : new[] { goc };
            return ds.OfType<JsonObject>().Select(o => new LanThu
            {
                ThuMuc = o.GetString("thu_muc"),
                Gio = o.GetString("gio") ?? "",
                MoTa = o.GetString("mo_ta") ?? "",
                ChiTiet = o.GetString("chi_tiet") ?? "",
                Anh = o.GetString("anh"),
                Xem = o.GetString("xem"),
                Dxf = o.GetString("dxf"),
                ChiTietJson = o.GetString("chi_tiet_json"),
                MaPy = o.GetString("ma_py"),
                CoHoanTac = o.Get("co_hoan_tac") is bool ht && ht,
                NhatKyTinhChinh = o.GetString("nhat_ky_tinh_chinh") ?? "",
                Loi = o.GetString("loi"),
                CanhBao = (o.Get("canh_bao") as List<object>)?.OfType<string>().ToList() ?? new List<string>(),
                CanMau = o.Get("can_mau") is bool b && b,
                CanXacNhan = (o.Get("can_xac_nhan") as List<object>)?.OfType<string>().ToList() ?? new List<string>(),
                GhiChuNguoi = o.GetString("ghi_chu_nguoi") ?? "",
                MauThuan = (o.Get("mau_thuan") as List<object>)?.OfType<string>().ToList() ?? new List<string>(),
            }).ToList();
        }
    }

    public enum LoaiViecAi { Moi, DocLai, VietMau, TinhChinh }

    public enum TrangThaiViec { DangCho, DangChay }

    /// <summary>Một mục trong hàng chờ AI (logic thuần, dùng chung cho ViewModel và Unit Tests).</summary>
    public sealed class MucHangChoCore
    {
        public string Id { get; set; } = Guid.NewGuid().ToString("N");
        public LoaiViecAi Loai { get; set; }
        public string TepNguon { get; set; }
        public string ThuMucLanThu { get; set; }
        public string Nhan { get; set; } = "";
        public string GhiChu { get; set; } = "";
        public bool TuKiem { get; set; }
        public bool LaAnhTam { get; set; }
        public TrangThaiViec TrangThai { get; set; } = TrangThaiViec.DangCho;
    }

    /// <summary>Quản lý hàng chờ tuần tự 1 việc chạy tại một thời điểm (thêm / huỷ / đổi thứ tự mục đang chờ).</summary>
    public sealed class HangChoCore
    {
        private readonly List<MucHangChoCore> _ds = new List<MucHangChoCore>();

        public IReadOnlyList<MucHangChoCore> DanhSach => _ds;
        public MucHangChoCore DangChay => _ds.FirstOrDefault(x => x.TrangThai == TrangThaiViec.DangChay);
        public int TongSo => _ds.Count;
        public int DemCho => _ds.Count(x => x.TrangThai == TrangThaiViec.DangCho);

        public MucHangChoCore Them(MucHangChoCore m)
        {
            if (m == null) throw new ArgumentNullException(nameof(m));
            m.TrangThai = TrangThaiViec.DangCho;
            _ds.Add(m);
            return m;
        }

        /// <summary>Chuyển mục DangCho đầu tiên sang DangChay nếu hiện chưa có mục nào đang chạy.</summary>
        public MucHangChoCore LayKeTiep()
        {
            if (DangChay != null) return null;
            MucHangChoCore ke = _ds.FirstOrDefault(x => x.TrangThai == TrangThaiViec.DangCho);
            if (ke != null) ke.TrangThai = TrangThaiViec.DangChay;
            return ke;
        }

        public bool HoanThanh(string id) => _ds.RemoveAll(x => x.Id == id) > 0;

        public bool XoaCho(string id) => _ds.RemoveAll(x => x.Id == id && x.TrangThai == TrangThaiViec.DangCho) > 0;

        public int XoaTatCaCho() => _ds.RemoveAll(x => x.TrangThai == TrangThaiViec.DangCho);

        /// <summary>Đổi vị trí mục đang chờ (-1 = lên, +1 = xuống); không bao giờ vượt qua mục đang chạy.</summary>
        public bool DoiViTri(string id, int buoc)
        {
            int idx = _ds.FindIndex(x => x.Id == id);
            if (idx < 0 || _ds[idx].TrangThai != TrangThaiViec.DangCho || buoc == 0) return false;
            int dich = idx + buoc;
            if (dich < 0 || dich >= _ds.Count) return false;
            if (_ds[dich].TrangThai != TrangThaiViec.DangCho) return false;
            MucHangChoCore tmp = _ds[idx];
            _ds[idx] = _ds[dich];
            _ds[dich] = tmp;
            return true;
        }
    }

    public static class DuongDan
    {
        /// <summary>
        /// Ứng dụng OHTA chính: &lt;OHTA_TOOL&gt;\_apps\OhtaTeams_Rust\bin\OhtaTeams_Rust.exe (ADR 0011, cùng các cờ --thu-nhanh-*);
        /// máy chưa có bản Rust thì dùng OhtaTeams.exe C# cũ ở _apps\OhtaTeams\bin.
        /// </summary>
        public static string Exe(string thuMucModuleAi)
        {
            string goc = Directory.GetParent(thuMucModuleAi.TrimEnd('\\', '/')).FullName;
            string rust = Path.Combine(goc, "_apps", "OhtaTeams_Rust", "bin", "OhtaTeams_Rust.exe");
            return File.Exists(rust) ? rust : Path.Combine(goc, "_apps", "OhtaTeams", "bin", "OhtaTeams.exe");
        }

        /// <summary>Ghép tham số dòng lệnh Windows: có khoảng trắng / ngoặc kép thì bọc "…", \ cuối nhân đôi để không nuốt ngoặc kép.</summary>
        public static string ThamSo(params string[] ts) => string.Join(" ", ts.Select(Boc));

        private static string Boc(string s)
        {
            if (s.Length > 0 && s.IndexOfAny(new[] { ' ', '\t', '"' }) < 0) return s;
            var sb = new StringBuilder("\"");
            int gach = 0;
            foreach (char c in s)
            {
                if (c == '\\') { gach++; continue; }
                sb.Append('\\', c == '"' ? gach * 2 + 1 : gach).Append(c);
                gach = 0;
            }
            return sb.Append('\\', gach * 2).Append('"').ToString();
        }
    }
}
