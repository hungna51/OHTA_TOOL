using System;
using System.Collections.Generic;
using System.Linq;

namespace TeamsTool.Core
{
    /// <summary>
    /// Mốc làm đơn → các cột đơn tự đổi (GLOSSARY: Người triển khai, Người check, Trạng thái đơn):
    /// bắt đầu làm = Người triển khai + bỏ "Chưa triển khai", thêm "Đang triển khai"; gửi check = Người check + bỏ "Chưa / Đang triển khai", thêm "Đang check".
    /// Cột người ghi đè (báo cũ → mới); đơn Đã hoàn thành / STOP thì không đổi Trạng thái. Không đụng ステータス.
    /// </summary>
    public static class MocDon
    {
        public const string BatDau = "bat_dau", GuiCheck = "gui_check";
        public const string DangTrienKhai = "Đang triển khai", DangCheck = "Đang check";

        /// <summary>Thay đổi cần ghi (cho SuaDon.Body) + dòng báo. maNguoi null = không đổi cột người.</summary>
        public static (List<KeyValuePair<CotList, object>> Doi, List<string> Bao) Tinh(List<CotList> cots, DonTeams d, string moc, string maNguoi, string tenNguoi)
        {
            var doi = new List<KeyValuePair<CotList, object>>();
            var bao = new List<string>();
            CotChinh chinh = PhanTichTeams.KhopCot(cots);
            CotList Cot(string ten) => ten == null ? null : cots.FirstOrDefault(c => c.Ten == ten);
            object Tho(CotList c) => d.Tho.TryGetValue(c.Ten, out object v) ? v : null;

            if (maNguoi != null)
            {
                CotList cn = Cot(moc == BatDau ? chinh.TrienKhai : chinh.Check);
                if (cn == null) bao.Add("Danh sách đơn không có cột " + (moc == BatDau ? "Người triển khai" : "Người check") + ".");
                else
                {
                    var cu = SuaDon.GiaTriForm(cn, Tho(cn)) as List<string> ?? new List<string>();
                    if (!(cu.Count == 1 && cu[0] == maNguoi))
                    {
                        string tenCu = ((moc == BatDau ? d.TrienKhai : d.Check) ?? "").Trim();
                        doi.Add(new KeyValuePair<CotList, object>(cn, new List<string> { maNguoi }));
                        bao.Add(cn.TieuDe + ": " + (tenCu.Length > 0 ? tenCu : "(trống)") + " → " + tenNguoi);
                    }
                }
            }

            CotList ct = Cot(chinh.TrangThai);
            if (ct == null) { bao.Add("Danh sách đơn không có cột Trạng thái."); return (doi, bao); }
            object thoTt = SuaDon.GiaTriForm(ct, Tho(ct));
            List<string> cuTt = thoTt is List<string> ds ? ds : ((thoTt as string ?? "").Trim().Length > 0 ? new List<string> { ((string)thoTt).Trim() } : new List<string>());
            string dich = moc == BatDau ? DangTrienKhai : DangCheck;
            string chon = ct.LuaChon.Count == 0 ? dich : ct.LuaChon.FirstOrDefault(x => PhanTichTeams.BoDau(x) == PhanTichTeams.BoDau(dich));
            string HienTt(List<string> x) => x.Count == 0 ? "(trống)" : string.Join(", ", x);
            if (chon == null) bao.Add(ct.TieuDe + ": không có lựa chọn \"" + dich + "\" — không đổi.");
            else if (cuTt.Any(x => PhanTichTeams.BoDau(x) == "da hoan thanh" || PhanTichTeams.BoDau(x) == "stop"))
                bao.Add(ct.TieuDe + " đang " + HienTt(cuTt) + " — không đổi.");
            else
            {
                // "Chưa triển khai" hết đúng ở cả 2 mốc; gửi check thì "Đang triển khai" cũng hết
                bool Bo(string x) => PhanTichTeams.BoDau(x) == "chua trien khai" || (moc == GuiCheck && PhanTichTeams.BoDau(x) == PhanTichTeams.BoDau(DangTrienKhai));
                var moi = ct.ChonNhieu ? cuTt.Where(x => !Bo(x)).ToList() : new List<string>();
                if (!moi.Contains(chon)) moi.Add(chon);
                if (!(moi.Count == cuTt.Count && moi.All(cuTt.Contains)))
                {
                    doi.Add(new KeyValuePair<CotList, object>(ct, ct.ChonNhieu ? (object)moi : chon));
                    bao.Add(ct.TieuDe + ": " + HienTt(cuTt) + " → " + HienTt(moi));
                }
            }
            return (doi, bao);
        }
    }
}
