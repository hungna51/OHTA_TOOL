using System;
using System.Collections.Generic;
using System.Globalization;
using System.IO;
using System.Linq;
using System.Text;
using System.Threading;
using System.Threading.Tasks;
using OhtaTool.Plugin.Core;
using TeamsTool.Core;
using TeamsTool.Views;

namespace TeamsTool.Services
{
    /// <summary>
    /// 🧪 Thử nhanh chạy ẩn cho tab AI / Photo to DXF trên CAD (05_AI): cùng luồng với ThuNhanhWindow
    /// (AiDon.TaoThuNhanh → DocThuNhanh → VeThuNhanh, cùng thư mục lần thử). Giao thức stdout UTF-8, mỗi dòng:
    ///   "@ chữ"   tiến độ · "#TM thư mục" lần thử vừa tạo · "#KQ json" kết quả · "#LOI chữ" lỗi (mã thoát 1).
    /// Lệnh: --thu-nhanh-moi TEP [--ghi-chu-tep F] [--tu-kiem] · --thu-nhanh-doc-lai TM [--ghi-chu-tep F] ·
    ///       --thu-nhanh-ve TM · --thu-nhanh-dung-lai TM · --thu-nhanh-viet-mau TM ·
    ///       --thu-nhanh-tinh-chinh TM [--ghi-chu-tep F] · --thu-nhanh-hoan-tac TM · --thu-nhanh-ds.
    /// </summary>
    public static class ThuNhanhCli
    {
        private static StreamWriter _ra;
        private static string _ghiChu; // null = giữ ghi chú đã lưu
        private static bool _tuKiem;

        public static int Chay(string[] args)
        {
            _ra = new StreamWriter(Console.OpenStandardOutput(), new UTF8Encoding(false)) { AutoFlush = true };
            try
            {
                string lenh = args[0], ts = args.Length > 1 ? args[1] : null;
                int iGc = Array.IndexOf(args, "--ghi-chu-tep");
                _ghiChu = iGc > 0 && iGc + 1 < args.Length ? File.ReadAllText(args[iGc + 1], Encoding.UTF8) : null;
                _tuKiem = Array.IndexOf(args, "--tu-kiem") > 0;
                switch (lenh)
                {
                    case "--thu-nhanh-ds":
                        In("#KQ " + JsonLite.Serialize(AiDon.CacLanThu().Select(tm => (object)MoTa(tm, null)).ToList()).Replace("\n", " "));
                        return 0;
                    case "--thu-nhanh-moi":
                        return KetQua(Moi(CanTs(ts)).GetAwaiter().GetResult());
                    case "--thu-nhanh-doc-lai":
                        return KetQua(DocLaiVaVe(CanTs(ts)).GetAwaiter().GetResult());
                    case "--thu-nhanh-ve":
                        return KetQua(Ve(CanTs(ts), dungLaiMa: false).GetAwaiter().GetResult());
                    case "--thu-nhanh-dung-lai":
                        return KetQua(Ve(CanTs(ts), dungLaiMa: true).GetAwaiter().GetResult());
                    case "--thu-nhanh-viet-mau":
                        return KetQua(VietMau(CanTs(ts)).GetAwaiter().GetResult());
                    case "--thu-nhanh-tinh-chinh":
                        return KetQua(TinhChinh(CanTs(ts)).GetAwaiter().GetResult());
                    case "--thu-nhanh-hoan-tac":
                        return KetQua(HoanTac(CanTs(ts)).GetAwaiter().GetResult());
                    case "--ve-lai":
                        return VeLai(CanTs(ts));
                    case "--nhan-don":
                        return NhanDon(args).GetAwaiter().GetResult();
                    case "--gui-chuoi-don":
                        return GuiChuoiDon(args).GetAwaiter().GetResult();
                    case "--xuat-don":
                        return XuatDon(CanTs(ts), args.Length > 2 ? args[2] : "");
                    default:
                        In("#LOI Lệnh không hiểu: " + lenh);
                        return 1;
                }
            }
            catch (Exception ex)
            {
                In("#LOI " + (ex is AggregateException ag ? ag.GetBaseException() : ex).Message.Replace("\r", "").Replace("\n", " — "));
                return 1;
            }
        }

        /// <summary>
        /// --xuat-don &lt;thư mục đơn&gt; [công ty]: gom ai\ban_ve → &lt;đơn&gt;-s.dxf (nếu có DXF) rồi CAD ẩn xuất CSV có giá + file A + PDF.
        /// Mã đơn = tên tệp *-s.dxf có sẵn, không có thì tên thư mục. "#KQ" = nội dung ai\xuat_don.json; mã thoát 0 khi thành công.
        /// </summary>
        /// <summary>Mã đơn = tên tệp *-s.dxf có sẵn, không có thì tên thư mục.</summary>
        private static string MaDonCua(string tm)
        {
            string[] s = Directory.GetFiles(tm, "*-s.dxf");
            return s.Length == 1 ? Path.GetFileName(s[0]).Substring(0, Path.GetFileName(s[0]).Length - 6) : Path.GetFileName(tm);
        }

        /// <summary>
        /// --ve-lai &lt;thư mục đơn&gt;: như phòng 3 bấm 📐 Vẽ DXF trên đơn đã đọc (chi_tiet.json): chạy lại luật (chuẩn hoá M / Z theo bảng Fname),
        /// tính trải phẳng, vẽ ai\ban_ve, gom &lt;đơn&gt;-s.dxf (bản sửa tay → "(2)"). Không gọi AI, không xuất CAD.
        /// </summary>
        private static int VeLai(string tm)
        {
            tm = Path.GetFullPath(tm);
            string title = MaDonCua(tm);
            ChiTiet ct = AiDon.DocChiTiet(tm) ?? throw new InvalidOperationException("Chưa có ai\\chi_tiet.json (đơn chưa đọc).");
            KiemTra kt = AiDon.KiemLuat(ct, tm, title);
            In("@ Luật: " + kt.VanDe.Count + " vấn đề (" + kt.DoConMo + " đỏ).");
            ct = AiDon.DocChiTiet(tm);
            var kq = AiDon.VeBanVe(AiDon.TinhLai(ct, AiDon.TaoTrienKhai(ct, tm), title, tm), title, tm, x => In("@ " + x), CancellationToken.None).GetAwaiter().GetResult();
            foreach (var k in kq) In("@ " + k.Bango + ": " + (k.Loi ?? k.Tep));
            In("@ Gom: " + AiDon.GomS(tm, title, CancellationToken.None).GetAwaiter().GetResult());
            return kq.All(k => k.Loi == null) ? 0 : 1;
        }

        private static string ThamSo(string[] args, string ten) { int i = Array.IndexOf(args, ten); return i > 0 && i + 1 < args.Length ? args[i + 1] : null; }

        /// <summary>
        /// --gui-chuoi-don &lt;mã đơn&gt; [--chu-tep &lt;tệp UTF-8 nội dung&gt; | --ai "&lt;model&gt;(&lt;mức&gt;)" [--tm &lt;thư mục đơn&gt;]] [--tag &lt;tên&gt;]… [--tep &lt;tệp đính kèm&gt;]… [--thu]
        /// Không --chu-tep: tự soạn theo _apps\OhtaTeams\data\mau_tin_don.txt (TinChuoiDon) + không --tep thì tự đóng gói &lt;mã&gt;.zip.
        /// Trả lời vào chuỗi trao đổi đã có của đơn trên kênh / danh sách đang chọn trong app (đăng nhập Teams của app), tag người theo tên
        /// (khớp bỏ dấu, phải ra đúng 1 người). --thu: chỉ in chuỗi, người tag, nội dung — không gửi.
        /// shortcut: đơn chưa có chuỗi trao đổi thì báo lỗi (tạo chuỗi phải ghi cột chat ẩn của đơn — làm trên app).
        /// </summary>
        private static async Task<int> GuiChuoiDon(string[] args)
        {
            string ma = CanTs(args.Length > 1 ? args[1] : null), fChu = ThamSo(args, "--chu-tep"), tmDon = ThamSo(args, "--tm");
            if (fChu != null && !File.Exists(fChu)) throw new FileNotFoundException("Không thấy tệp nội dung " + fChu);
            var tep = new List<string>();
            var tenTag = new List<string>();
            for (int i = 2; i + 1 < args.Length; i++)
            {
                if (args[i] == "--tep") { if (!File.Exists(args[i + 1])) throw new FileNotFoundException("Không thấy tệp " + args[i + 1]); tep.Add(Path.GetFullPath(args[i + 1])); }
                if (args[i] == "--tag") tenTag.Add(args[i + 1]);
            }
            bool thu = args.Contains("--thu");
            string chu;
            if (fChu != null) chu = File.ReadAllText(fChu, Encoding.UTF8).Replace("\r", "").Trim();
            else
            {
                // tự soạn theo mẫu từ thư mục đơn; không --tep thì tự đóng gói <mã>.zip
                tmDon = tmDon ?? PhongTiepNhan.ThuMucDon(CaiDatTeams.ThuMucGoc, ma);
                if (tmDon == null || !Directory.Exists(tmDon)) throw new DirectoryNotFoundException("Không thấy thư mục đơn " + ma + " (⚙ Thư mục đơn của app) — truyền --tm <thư mục đơn>.");
                tmDon = Path.GetFullPath(tmDon);
                string fMau = Path.Combine(AiDon.Goc, "_apps", "OhtaTeams", "data", "mau_tin_don.txt");
                string mau = File.Exists(fMau) ? File.ReadAllText(fMau, Encoding.UTF8) : TinChuoiDon.MauMacDinh;
                bool suaTay = TinChuoiDon.SDaSuaTay(AiDon.FileS(tmDon, ma), Path.Combine(tmDon, "ai", "gom_s.moc"));
                chu = TinChuoiDon.Ghep(mau, ma, ThamSo(args, "--ai"), suaTay, AiDon.DocChiTiet(tmDon));
                if (tep.Count == 0)
                {
                    string zip = TinChuoiDon.DongGoi(tmDon, ma);
                    In("@ Đã đóng gói " + Path.GetFileName(zip) + " (" + TinChuoiDon.TepDongGoi(tmDon).Count + " tệp, " + new FileInfo(zip).Length / 1024 + " KB).");
                    tep.Add(zip);
                }
            }
            var (tab, d) = await TimDon(ma);
            // chỉ chuỗi ở kênh đơn (kênh có tab danh sách, tab[2]) — không lấy chuỗi ở kênh nhận đơn (đã gửi nhầm OHTA-受注 28/11)
            HoiThoai chuoi = TraoDoi.DocHoiThoai(d.HoiThoaiMeta).FirstOrDefault(h => h.ChannelId == tab[2]);
            var nhom = (chuoi != null && !string.IsNullOrEmpty(chuoi.TeamInternalId) ? await GraphTeams.NhomCuaInternal(chuoi.TeamInternalId, CancellationToken.None) : null) ?? (tab[0], tab[1]);
            var tags = new List<NguoiTag>();
            if (tenTag.Count > 0)
            {
                List<NguoiTag> danhBa = (await GraphTeams.NguoiCongTyVaSite(tab[7], CancellationToken.None)).Tag;
                foreach (string t in tenTag)
                {
                    string q = PhanTichTeams.BoDau(t);
                    var khop = danhBa.Where(n => PhanTichTeams.BoDau(n.Ten).Split(' ').Contains(q) || PhanTichTeams.BoDau(n.Ten) == q).GroupBy(n => n.Id).Select(g => g.First()).ToList();
                    if (khop.Count != 1) throw new InvalidOperationException("Tag \"" + t + "\" khớp " + khop.Count + " người" + (khop.Count > 0 ? ": " + string.Join(", ", khop.Select(n => n.Ten)) : "") + " — ghi tên đầy đủ hơn.");
                    tags.Add(khop[0]);
                }
            }
            string noiDung = (tags.Count > 0 ? string.Join(" ", tags.Select(n => "@" + n.Ten)) + "\n" : "") + chu;
            In("@ Đơn " + d.Title + " · nhóm " + nhom.Item2 + " · " + (chuoi != null ? "chuỗi " + chuoi.ConvId : "chưa có chuỗi ở kênh đơn → tạo trao đổi mới") + " · tag " + (tags.Count == 0 ? "(không)" : string.Join(", ", tags.Select(n => n.Ten)))
               + " · tệp " + (tep.Count == 0 ? "(không)" : string.Join(", ", tep.Select(Path.GetFileName))));
            if (thu) { In("@ [THỬ — chưa gửi]\n" + noiDung); await CotDon(tab, d, MocDon.GuiCheck, tags.Count > 0 ? tags[0].Ten : "", true); return 0; }
            if (chuoi != null)
            {
                await GraphTeams.TraLoi(nhom.Item1, chuoi, noiDung, CancellationToken.None, tags, null, tep, d.Title, x => In("@ " + x));
                In("@ Đã gửi lên chuỗi đơn " + d.Title + ".");
            }
            else await TaoChuoi(tab, d, nhom.Item1, nhom.Item2, noiDung, tags, tep);
            await CotDon(tab, d, MocDon.GuiCheck, tags.Count > 0 ? tags[0].Ten : "", false);   // Người check = người tag đầu, Trạng thái → Đang check
            return 0;
        }

        /// <summary>Đơn tên đúng mã trong danh sách đang chọn trên app (cần đúng 1).</summary>
        private static async Task<(string[] Tab, DonTeams D)> TimDon(string ma)
        {
            string[] tab = CaiDatTeams.TabChon() ?? throw new InvalidOperationException("App chưa chọn kênh / danh sách đơn (mở OhtaTeams chọn tab trước).");
            In("@ Đang tải danh sách đơn…");
            List<DonTeams> ds = PhanTichTeams.DocToanBo(await GraphTeams.TaiList(tab[5], tab[6], CancellationToken.None));
            var dsDon = ds.Where(x => string.Equals((x.Title ?? "").Trim(), ma, StringComparison.OrdinalIgnoreCase)).ToList();
            if (dsDon.Count != 1) throw new InvalidOperationException("Tìm thấy " + dsDon.Count + " đơn tên " + ma + " trong danh sách " + tab[4] + " (cần đúng 1).");
            _cotMeta = ds.Select(x => x.HoiThoaiCot).FirstOrDefault(x => x.Length > 0);
            return (tab, dsDon[0]);
        }

        private static string _cotMeta; // tên cột chat ẩn của danh sách (đơn chưa có chuỗi thì lấy từ đơn khác)

        /// <summary>
        /// Kênh đơn chưa có chuỗi của đơn: mở trao đổi mới (tin đầu kèm thẻ "Về: đơn", tag, tệp) rồi gắn vào cột chat ẩn của đơn
        /// — như nút Tạo trao đổi (TeamsTabControl.TaoChuoiChoDon; chép ở đây vì dòng lệnh không có màn hình).
        /// </summary>
        private static async Task TaoChuoi(string[] tab, DonTeams d, string nhomId, string nhomTen, string noiDung, List<NguoiTag> tags, List<string> tep)
        {
            TabTeams tabDon = null;
            try { tabDon = await GraphTeams.TabDon(tab[0], tab[2], tab[4], tab[7], CancellationToken.None); }
            catch (InvalidOperationException) { } // không đọc được tab: dùng link SharePoint
            string urlMo = PhanTichTeams.UrlTeamsMoDon(tabDon, tab[2], d.Id, d.WebUrl, d.Title);
            var (conv, kieu, loiThe) = await GraphTeams.TaoHoiThoai(nhomId, tab[2], noiDung, d.Title, urlMo, tabDon?.Id, CancellationToken.None, tags, null, tep, x => In("@ " + x));
            In("@ Đã tạo trao đổi về đơn " + d.Title + " trong nhóm " + nhomTen + (loiThe.Length > 0 ? " (Teams không nhận thẻ: " + loiThe + ")" : "") + ".");
            var chuoi = new HoiThoai { ConvId = conv, ChannelId = tab[2], TeamInternalId = await GraphTeams.InternalCuaNhom(nhomId, CancellationToken.None) ?? "" };
            string cot = d.HoiThoaiCot.Length > 0 ? d.HoiThoaiCot : _cotMeta;
            if (cot == null) { In("@ Chưa gắn được chuỗi vào đơn (danh sách chưa có cột chat ẩn) — xem trong kênh."); return; }
            DonTeams moi = d;
            for (int lan = 0; lan < 2; lan++)
            {
                var body = new JsonObject();
                body.Set(cot, TraoDoi.ThemHoiThoai(moi.HoiThoaiMeta, chuoi));
                try { await GraphTeams.SuaDon(tab[5], tab[6], d.Id, moi.ETag, JsonLite.Serialize(body), CancellationToken.None); In("@ Đã gắn chuỗi vào đơn."); return; }
                catch (DonDaDoiException) when (lan == 0)
                {
                    // người khác vừa sửa đơn: đọc lại chuỗi đang gắn + eTag mới rồi ghi lại
                    string json = await GraphTeams.TaiMotDon(tab[5], tab[6], d.Id, CancellationToken.None);
                    List<CotList> cots = PhanTichTeams.DocCot(GraphTeams.DocTam(tab[6])?.Tho.Cot ?? "");
                    moi = PhanTichTeams.DocDon(json, cots, PhanTichTeams.KhopCot(cots), id => "#" + id).FirstOrDefault() ?? moi;
                }
            }
        }

        /// <summary>Cập nhật cột đơn theo mốc (CapNhatDon), in từng dòng cũ → mới. Lỗi chỉ báo (tin đã gửi thì không tính là hỏng).</summary>
        private static async Task<bool> CotDon(string[] tab, DonTeams d, string moc, string tenNguoi, bool thu)
        {
            try
            {
                List<string> bao = await CapNhatDon.Chay(tab, d.Id, moc, tenNguoi, thu, CancellationToken.None);
                foreach (string b in bao) In("@ " + (thu ? "[THỬ] " : "") + "Cột đơn — " + b);
                if (bao.Count == 0) In("@ Cột đơn đã đúng, không đổi.");
                return true;
            }
            catch (Exception ex) when (!(ex is OperationCanceledException))
            {
                In("@ Không cập nhật được cột đơn: " + ex.Message.Replace("\r", "").Replace("\n", " — "));
                return false;
            }
        }

        /// <summary>
        /// --nhan-don &lt;mã đơn&gt; [--nguoi &lt;tên&gt;] [--thu]: mốc bắt đầu làm đơn — Người triển khai = người đăng nhập (hoặc --nguoi),
        /// Trạng thái thêm "Đang triển khai". --thu: chỉ in cột sẽ đổi.
        /// </summary>
        private static async Task<int> NhanDon(string[] args)
        {
            var (tab, d) = await TimDon(CanTs(args.Length > 1 ? args[1] : null));
            string chuY = PhongTiepNhan.CotChuY(d.TatCa);
            Bao("注意 (Chú ý) của đơn: " + (chuY.Length > 0 ? chuY : "(trống)"));
            return await CotDon(tab, d, MocDon.BatDau, ThamSo(args, "--nguoi"), args.Contains("--thu")) ? 0 : 1;
        }

        private static int XuatDon(string tm, string congTy)
        {
            tm = Path.GetFullPath(tm);
            string title = MaDonCua(tm);
            bool gom = Directory.Exists(AiDon.ThuMucBanVe(tm)) && Directory.GetFiles(AiDon.ThuMucBanVe(tm), "*.dxf").Length > 0;
            if (string.IsNullOrWhiteSpace(congTy)) congTy = AiDon.DocTiepNhan(tm)?.CongTyGia ?? "";   // công ty người đã xác nhận ở phòng 1
            var (kq, ghiChu) = AiDon.XuatDon(tm, title, congTy, gom, x => In("@ " + x), CancellationToken.None).GetAwaiter().GetResult();
            if (ghiChu != null) In("@ " + ghiChu);
            In("#KQ " + File.ReadAllText(Path.Combine(tm, "ai", "xuat_don.json"), Encoding.UTF8).Replace("\n", " "));
            return kq.ThanhCong ? 0 : 1;
        }

        private static string CanTs(string ts) => string.IsNullOrWhiteSpace(ts) ? throw new ArgumentException("Thiếu tham số (tệp / thư mục lần thử).") : ts;

        private static void In(string dong) => _ra.WriteLine(dong);

        private static void Bao(string s) => In("@ " + (s ?? "").Replace("\r", "").Replace("\n", " — "));

        private static int KetQua(JsonObject kq)
        {
            In("#KQ " + JsonLite.Serialize(kq).Replace("\n", " "));
            return 0;
        }

        private static async Task<JsonObject> Moi(string tep)
        {
            Bao("Đang chuẩn bị " + Path.GetFileName(tep) + "…");
            string tm = await AiDon.TaoThuNhanh(ThuNhanhWindow.VePng(tep), CancellationToken.None);
            In("#TM " + tm);
            AiDon.DatGhiChuThuNhanh(tm, _ghiChu);
            await AiDon.DocThuNhanh(tm, Bao, CancellationToken.None);
            Bao("AI đã đọc hình — đang vẽ & sinh code .py…");
            JsonObject kq = await Ve(tm, dungLaiMa: true);
            if (_tuKiem && kq.GetString("dxf") != null)
                kq = await TinhChinh(tm);
            return kq;
        }

        private static async Task<JsonObject> DocLaiVaVe(string tm)
        {
            AiDon.DatGhiChuThuNhanh(tm, _ghiChu);
            await AiDon.DocLaiThuNhanh(tm, Bao, CancellationToken.None);
            return await Ve(tm, dungLaiMa: true);
        }

        private static async Task<JsonObject> Ve(string tm, bool dungLaiMa = false)
        {
            var (_, _, ds, ve) = await AiDon.VeThuNhanh(tm, Bao, CancellationToken.None, dungLaiMa: dungLaiMa);
            return TaoKetQuaVe(tm, ds, ve);
        }

        private static async Task<JsonObject> TinhChinh(string tm)
        {
            var (_, _, ds, ve) = await AiDon.TinhChinhThuNhanh(tm, _ghiChu, Bao, CancellationToken.None);
            return TaoKetQuaVe(tm, ds, ve);
        }

        private static async Task<JsonObject> HoanTac(string tm)
        {
            var (_, _, ds, ve) = await AiDon.HoanTacThuNhanh(tm, Bao, CancellationToken.None);
            return TaoKetQuaVe(tm, ds, ve);
        }

        private static JsonObject TaoKetQuaVe(string tm, List<(TamAi Tam, TamTrienKhai Tk)> ds, List<AiDon.KetQuaVe> ve)
        {
            AiDon.KetQuaVe kv = ve.FirstOrDefault(v => v.Bango == Bango);
            JsonObject kq = MoTa(tm, kv);
            if (ds.Count == 0) kq.Set("loi", "Không có tấm nào để vẽ — Sửa thông số.");
            else if (kv == null && kq.Get("loi") == null)
                kq.Set("loi", ds[0].Tk.LamTay ? "Hình làm tay (lam_tay) — không có mẫu vẽ."
                    : "Chưa có kích thước trải phẳng (kich_thuoc / td_x, td_y trống) — Sửa thông số rồi Vẽ lại.");
            return kq;
        }

        /// <summary>✨ AI viết mẫu Python cho hình chưa có mẫu (lưu là mẫu thử của lần thử này, như nút trong ThuNhanhWindow) rồi vẽ lại.</summary>
        private static async Task<JsonObject> VietMau(string tm)
        {
            var (ct, kq, ds, _) = await AiDon.VeThuNhanh(tm, Bao, CancellationToken.None);
            if (ds.Count == 0) throw new InvalidOperationException("Không có tấm nào để viết mẫu — Sửa thông số.");
            Bao("AI đang viết mẫu vẽ cho hình này…");
            PhongTrienKhai.MauMoi m = await AiDon.DeXuatMau(ct, ds[0].Tam, ds[0].Tk, kq, tm, AiDon.TenThuNhanh, Bao, CancellationToken.None);
            if (m.Loi != null) throw new InvalidOperationException("AI chưa viết được mẫu: " + m.Loi);
            Bao("AI đã viết mẫu '" + m.Ten + "' — đang vẽ & sinh code .py…");
            return await Ve(tm, dungLaiMa: true);
        }

        private static string Bango => PhongTrienKhai.Bango(AiDon.TenThuNhanh, 1);

        /// <summary>Biên dạng của tấm chưa có mẫu vẽ: chua_co, trống, hoặc tên không có trong thư viện chung lẫn mẫu thử của lần thử.</summary>
        private static bool CanMau(string tm, TamAi t)
        {
            if (t == null || !t.DaPhongTo) return false;
            string bd = t.BienDang ?? "";
            return bd.Length == 0 || bd == PhongTrienKhai.ChuaCoMau
                || (AiDon.TepMauChung(bd) == null && !File.Exists(Path.Combine(AiDon.ThuVienThu(tm), bd + ".py")));
        }

        /// <summary>Một lần thử dạng JSON cho CAD: thư mục, giờ, mô tả, ảnh gửi vào, ảnh hình vẽ, DXF, file .py riêng, lỗi / cảnh báo.</summary>
        public static JsonObject MoTa(string tm, AiDon.KetQuaVe kv)
        {
            TamAi t = null;
            try { t = AiDon.DocChiTiet(tm)?.Tam.FirstOrDefault(); } catch (Exception) { } // tệp hỏng: vẫn liệt kê để xoá được
            string ten = Path.GetFileName(tm);
            string gio = DateTime.TryParseExact(ten, "yyMMdd-HHmmss", CultureInfo.InvariantCulture, DateTimeStyles.None, out DateTime luc)
                ? luc.ToString("dd/MM HH:mm", CultureInfo.InvariantCulture) : ten;
            string anh = AiDon.TepHoSo(tm, Bango, ".png");
            if (!File.Exists(anh)) anh = Path.Combine(AiDon.ThuMucHoSo(tm), Bango + ".png"); // lần thử trước 18/11
            string dxf = kv?.Tep;
            if (dxf == null && Directory.Exists(AiDon.ThuMucBanVe(tm)))
                dxf = Directory.GetFiles(AiDon.ThuMucBanVe(tm), Bango + "*.dxf").OrderByDescending(File.GetLastWriteTimeUtc).FirstOrDefault();
            string xem = kv?.Anh ?? (dxf != null ? Path.ChangeExtension(dxf, ".png") : null);
            string maPy = AiDon.TepMaTam(tm, Bango);
            string bakPy = AiDon.TepMaTamBackup(tm, Bango);

            var o = new JsonObject();
            o.Set("thu_muc", tm);
            o.Set("gio", gio);
            o.Set("mo_ta", t == null ? "(chưa đọc)" : !t.DaPhongTo ? "AI chưa đọc được"
                : (t.BienDang.Length > 0 ? t.BienDang : "chưa có mẫu") + (t.KichThuoc.Length > 0 ? " · " + t.KichThuoc : ""));
            o.Set("chi_tiet", t == null ? "" : (t.M + " t" + t.T + (t.MoTa.Length > 0 ? " · " + t.MoTa : "")).Trim());
            o.Set("anh", File.Exists(anh) ? anh : null);
            o.Set("xem", xem != null && File.Exists(xem) ? xem : null);
            o.Set("dxf", dxf != null && File.Exists(dxf) ? dxf : null);
            o.Set("chi_tiet_json", AiDon.FileChiTiet(tm));
            o.Set("ma_py", File.Exists(maPy) ? maPy : null);
            o.Set("co_hoan_tac", File.Exists(bakPy));
            o.Set("nhat_ky_tinh_chinh", t?.NhatKyTinhChinh ?? "");
            o.Set("ghi_chu_nguoi", t?.GhiChuNguoi ?? "");
            o.Set("mau_thuan", t == null ? new List<object>() : PhongPhongTo.MauThuan(t).Cast<object>().ToList());
            o.Set("can_xac_nhan", t == null ? new List<object>() : PhongPhongTo.CanXacNhan(t).Cast<object>().ToList()); // phần vẽ vàng (25/11)
            bool canMau = CanMau(tm, t);
            o.Set("can_mau", canMau);
            if (kv?.Loi != null) o.Set("loi", kv.Loi);
            // danh sách (chưa vẽ lần này) vẫn phải nói vì sao không có hình
            else if (o.Get("dxf") == null && canMau) o.Set("loi", "Chưa có mẫu biên dạng cho hình này — bấm AI viết mẫu (hoặc Sửa thông số: bien_dang).");
            var cb = new List<object>();
            foreach (string s in kv?.ThieuDim ?? new List<string>()) cb.Add("Thiếu dim khách: " + s);
            foreach (string s in kv?.CanhBao ?? new List<string>()) cb.Add(s);
            o.Set("canh_bao", cb);
            return o;
        }
    }
}
