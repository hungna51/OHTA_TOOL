using System;
using System.Collections.Generic;
using System.Linq;
using System.Threading;
using System.Threading.Tasks;
using TeamsTool.Core;

namespace TeamsTool.Services
{
    /// <summary>
    /// Ghi các cột đơn theo mốc làm đơn (MocDon) lên danh sách đơn: dùng chung cho app (phòng 1 ▶ Bắt đầu)
    /// và dòng lệnh (--nhan-don, --gui-chuoi-don). Tự tải cột + bản mới nhất của đơn (eTag mới).
    /// </summary>
    public static class CapNhatDon
    {
        /// <summary>
        /// tab = CaiDatTeams.TabChon() ([5] siteId, [6] listId, [7] listUrl). tenNguoi null = người đang đăng nhập; "" = không đổi cột người.
        /// thu = chỉ tính và trả dòng báo, không ghi. Trả các dòng báo (cũ → mới).
        /// </summary>
        public static async Task<List<string>> Chay(string[] tab, string itemId, string moc, string tenNguoi, bool thu, CancellationToken ct)
        {
            string siteId = tab[5], listId = tab[6], listUrl = tab[7];
            var (congTy, site, _) = await GraphTeams.NguoiCongTyVaSite(listUrl, ct);
            // LookupId → tên (để báo tên người cũ)
            var tenTheoEmail = new Dictionary<string, string>(StringComparer.OrdinalIgnoreCase);
            foreach (var kv in congTy) tenTheoEmail[kv.Value] = kv.Key;
            var tenTheoMa = site.Where(kv => tenTheoEmail.ContainsKey(kv.Value)).ToDictionary(kv => kv.Key, kv => tenTheoEmail[kv.Value]);

            string ma = null, ten = null;
            if (tenNguoi != "")
            {
                ten = tenNguoi ?? (await GraphTeams.Toi(ct)).Ten;
                var ds = congTy.Where(kv => PhanTichTeams.BoDau(kv.Key) == PhanTichTeams.BoDau(ten)).ToList();
                if (ds.Count != 1) throw new InvalidOperationException("Tên \"" + ten + "\" khớp " + ds.Count + " người trong công ty (cần đúng 1).");
                ten = ds[0].Key;
                string email = ds[0].Value;
                ma = site.FirstOrDefault(kv => string.Equals(kv.Value, email, StringComparison.OrdinalIgnoreCase)).Key
                     ?? (thu ? SuaDon.ChuaCoMa + email : await GraphTeams.MaNguoi(listUrl, email, ct));
            }

            // cột lấy từ bộ nhớ tạm của lần tải danh sách gần nhất (cột ít khi đổi); chưa có thì tải cả danh sách
            string cotJson = GraphTeams.DocTam(listId)?.Tho.Cot;
            if (string.IsNullOrEmpty(cotJson)) cotJson = (await GraphTeams.TaiList(siteId, listId, ct)).Cot;
            List<CotList> cots = PhanTichTeams.DocCot(cotJson);
            async Task<DonTeams> Tai() =>
                PhanTichTeams.DocDon(await GraphTeams.TaiMotDon(siteId, listId, itemId, ct), cots, PhanTichTeams.KhopCot(cots),
                                     id => id != null && tenTheoMa.TryGetValue(id, out string t) ? t : "#" + id).FirstOrDefault()
                ?? throw new InvalidOperationException("Không tải được đơn " + itemId + ".");

            for (int lan = 0; ; lan++)
            {
                DonTeams d = await Tai();
                var (doi, bao) = MocDon.Tinh(cots, d, moc, ma, ten);
                if (thu || doi.Count == 0) return bao;
                try { await GraphTeams.SuaDon(siteId, listId, d.Id, d.ETag, SuaDon.Body(doi), ct); return bao; }
                catch (DonDaDoiException) when (lan == 0) { } // người khác vừa sửa: tải lại, tính lại, thử thêm 1 lần
            }
        }
    }
}
