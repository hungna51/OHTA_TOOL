using System;
using System.Collections.Generic;
using System.Linq;
using System.Text;
using System.Text.RegularExpressions;
using OhtaTool.Plugin.Core;

namespace TeamsTool.Core
{
    /// <summary>
    /// AI kiểm tra đối chiếu Ảnh 1 (bản vẽ gốc) vs Ảnh 2 (hình phần mềm vừa vẽ) và tinh chỉnh trực tiếp file code Python riêng của tấm (&lt;bango&gt;.py).
    /// </summary>
    public static class PhongTinhChinh
    {
        public const int MaxTokens = 16000;

        public const string LoiDan =
@"Bạn là kỹ sư triển khai kim loại tấm của OHTA. Đầu vào gồm:
- Ảnh 1: ảnh bản vẽ gốc của khách.
- Ảnh 2: ảnh hình phần mềm vừa vẽ từ file Python riêng của tấm (<bango>.py).
- Mã Python hiện tại của tấm (<bango>.py) và yêu cầu chỉnh sửa của người dùng (nếu có).

Nhiệm vụ:
1. Đối chiếu thật kỹ Ảnh 1 và Ảnh 2: hình dáng viền ngoài, hướng/bán kính cung lồi lõm, góc vát/bo, số lượng/đường kính/vị trí lỗ, khoét trong, đường bẻ, đường tâm, dấu ケガキ, và kích thước dim.
2. Nếu có ""YÊU CẦU NGƯỜI DÙNG"", ưu tiên làm đúng tuyệt đối theo yêu cầu đó (kể cả khi ảnh gốc mờ hoặc khác).
3. Nếu Ảnh 2 đã khớp hoàn toàn với Ảnh 1 (và không có yêu cầu sửa gì thêm) → trả can_sua = false, tom_tat nêu ngắn gọn đã khớp, ma = """".
4. Nếu có điểm sai/thiếu/lệch hoặc người dùng yêu cầu sửa → trả can_sua = true, tom_tat 1-2 câu tiếng Việt nêu rõ đã sửa những gì, kich_thuoc ""rộng x dài"" mới (nếu đổi, không đổi thì để chuỗi hiện tại), và ma = TOÀN BỘ file Python hoàn chỉnh mới (có def ve_tam(nen):).
5. Quy tắc viết ma:
   - Chỉ được import math và moi_truong (vd: import moi_truong as mt). Tuyệt đối không dùng open, os, sys, subprocess, eval, exec...
   - Đặt gốc (0, 0) ở góc trái dưới khung bao viền cắt 0-KAKOU; mọi nét vẽ đi qua các hàm của nen (moi_truong.NenVe).
   - Viền cắt 0-KAKOU phải kín; giữ đầy đủ dim tổng và dim chi tiết đúng quy chuẩn. Nét nào AI vẫn tự suy mà chưa chắc có thể giữ mau=2 (vàng); nét đã sửa theo người dùng bỏ mau=2.";

        public const string ApiNenVe =
@"nen.dat_ti_le(w, h)                                  # đặt tỉ lệ dim theo cỡ tấm (mm)
nen.vien([(x, y), ...], mau=None)                    # viền cắt kín (0-KAKOU), không lặp đỉnh đầu
nen.chu_nhat(x0, y0, x1, y1, mau=None)               # viền chữ nhật (0-KAKOU)
nen.duong(a, b, mau=None)                            # cạnh viền rời LINE (0-KAKOU)
nen.cung(tam, r, goc_dau, goc_cuoi, dim=False, mau=None)  # cung ARC (0-KAKOU), độ ngược chiều kim đồng hồ
nen.lo_tron(x, y, d, mau=None)                       # lỗ tròn CIRCLE (0-KAKOU)
nen.duong_be(a, b, mau=None)                         # đường bẻ DASHED (0-KAKOU)
nen.slit(a, b, mau=None)                             # nét cắt slit (4-SHT)
nen.duong_tam(a, b)                                  # đường tâm CENTER (1-SUNPOU)
nen.dau_tam(x, y, nua_x, nua_y=None)                 # dấu tâm chữ thập (1-SUNPOU)
nen.ke_gaki(x, y, canh=0, goc=90, cao=0, bo_day=False, mau=None)  # dấu ケガキ (3-KEGAKI)
nen.duong_lop(lop, a, b, net=None, mau=None)         # vẽ đoạn thẳng trên layer chỉ định
nen.cung_lop(lop, tam, r, goc_dau, goc_cuoi, net=None, mau=None)
nen.tron_lop(lop, x, y, d, net=None, mau=None)
nen.leader(diem, noi_dung)                           # leader mũi tên + chữ trên gạch chân
nen.chu(x, y, noi_dung, cao=None, lop=mt.LOP_DIM)    # chữ TEXT
nen.dim_ngang(x0, x1, y, y_dim, lop=mt.LOP_DIM, chu=""<>"", y_a=None, y_b=None, vi_tri_chu=None)
nen.dim_doc(y0, y1, x, x_dim, lop=mt.LOP_DIM, vi_tri_chu=None, chu=""<>"", x_a=None, x_b=None)
nen.dim_xien(p1, p2, qua, lop=mt.LOP_DIM)
nen.dim_goc(dinh, p1, p2, qua, lop=mt.LOP_DIM)
nen.dim_r(tam, r, goc=45.0, le=None, lop=mt.LOP_DIM, chu=""<>"")
nen.dim_phi(x, y, d, goc=60.0, le=mt.LE_DIM, chu=""<>"", chu_ngang=False, lop=mt.LOP_DIM)";

        public static JsonObject Schema()
        {
            JsonObject s = Kieu("string");
            return Obj(("can_sua", Kieu("boolean")), ("tom_tat", s), ("kich_thuoc", s), ("ma", s));
        }

        public static string DauVao(TamAi t, string bango, string maHienTai, string yeuCauNguoi)
        {
            var sb = new StringBuilder();
            sb.Append("Tấm: ").Append(bango);
            if (t != null)
            {
                if (!string.IsNullOrWhiteSpace(t.KichThuoc)) sb.Append(" · kích thước: ").Append(t.KichThuoc);
                if (!string.IsNullOrWhiteSpace(t.MoTa)) sb.Append("\nMô tả lần đọc trước: ").Append(t.MoTa);
                if (!string.IsNullOrWhiteSpace(t.GhiChuNguoi)) sb.Append("\nGhi chú người dùng đã nhập: ").Append(t.GhiChuNguoi);
            }
            if (!string.IsNullOrWhiteSpace(yeuCauNguoi))
                sb.Append("\n\nYÊU CẦU CHỈNH SỬA CỦA NGƯỜI DÙNG (ƯU TIÊN TUYỆT ĐỐI):\n").Append(yeuCauNguoi.Trim());
            else
                sb.Append("\n\nYÊU CẦU: Tự kiểm tra thật kỹ xem Ảnh 2 (hình phần mềm vẽ) có sai lệch, thiếu sót hoặc khác Ảnh 1 (bản vẽ gốc) ở đâu không; nếu có hãy sửa lại mã Python cho chuẩn xác.");
            sb.Append("\n\nAPI NenVe (moi_truong.py):\n").Append(ApiNenVe);
            sb.Append("\n\nMÃ PYTHON HIỆN TẠI (").Append(bango).Append(".py):\n```python\n").Append(maHienTai ?? "").Append("\n```");
            return sb.ToString();
        }

        public static string Body(string model, string quyChuanVe, string anhGocBase64, string anhVeBase64, string dauVao)
        {
            var body = new JsonObject();
            body.Set("model", model);
            body.Set("max_tokens", MaxTokens);
            if (PhongDocBanVe.CoFallback(model)) body.Set("fallbacks", "default");
            var format = new JsonObject();
            format.Set("type", "json_schema");
            format.Set("schema", Schema());
            var oc = new JsonObject();
            oc.Set("effort", "high");
            oc.Set("format", format);
            body.Set("output_config", oc);

            var cache = new JsonObject();
            cache.Set("type", "ephemeral");
            body.Set("system", string.IsNullOrWhiteSpace(quyChuanVe)
                ? new List<object> { Khoi(LoiDan, null) }
                : new List<object> { Khoi(LoiDan, null), Khoi(quyChuanVe, cache) });

            var noiDung = new List<object>();
            noiDung.Add(Khoi("Ảnh 1 — Bản vẽ gốc của khách:", null));
            noiDung.Add(Anh(anhGocBase64));
            noiDung.Add(Khoi("Ảnh 2 — Hình phần mềm vừa vẽ từ file Python hiện tại:", null));
            noiDung.Add(Anh(anhVeBase64));
            noiDung.Add(Khoi(dauVao, null));

            var msg = new JsonObject();
            msg.Set("role", "user");
            msg.Set("content", noiDung);
            body.Set("messages", new List<object> { msg });
            return JsonLite.Serialize(body);
        }

        private static readonly string[] TuCam = {
            "open(", "exec(", "eval(", "compile(", "__import__", "globals(", "locals(",
            "getattr(", "setattr(", "delattr(", "subprocess", "socket", "shutil", "ctypes",
            "os.", "sys.", "pathlib", "urllib", "requests", "input(", "breakpoint("
        };

        /// <summary>Kiểm tra an toàn mã Python riêng của tấm trước khi lưu &amp; chạy.</summary>
        public static string KiemMaTam(string ma)
        {
            if (string.IsNullOrWhiteSpace(ma)) return "Mã Python trả về đang trống.";
            if (!Regex.IsMatch(ma, @"^def\s+ve_tam\s*\(\s*nen\s*\)\s*:", RegexOptions.Multiline))
                return "Mã thiếu hàm def ve_tam(nen):";
            foreach (string dong in ma.Replace("\r", "").Split('\n'))
            {
                string d = dong.Trim();
                if (d.StartsWith("#", StringComparison.Ordinal)) continue;
                var im = Regex.Match(d, @"^(?:from\s+([\w.]+)\s+import\b|import\s+([\w.,\s]+))");
                if (im.Success)
                {
                    var mods = im.Groups[1].Success
                        ? new[] { im.Groups[1].Value }
                        : im.Groups[2].Value.Split(',').Select(m => m.Trim().Split(' ')[0]).ToArray();
                    string la = mods.FirstOrDefault(m => m != "math" && m != "moi_truong");
                    if (la != null) return "Mã import '" + la + "' — chỉ được import math, moi_truong.";
                }
                string cam = TuCam.FirstOrDefault(c => d.Contains(c));
                if (cam != null) return "Mã dùng '" + cam.TrimEnd('(') + "' — không được phép trong code tấm.";
            }
            return null;
        }

        public sealed class KetQuaTinhChinh
        {
            public bool CanSua;
            public string TomTat = "", KichThuoc = "", Ma = "", Loi;
            public long Vao, GhiCache, DocCache, Ra;
        }

        public static KetQuaTinhChinh DocPhanHoi(string json)
        {
            var kq = new KetQuaTinhChinh();
            PhongDocBanVe.PhanHoi p2 = PhongDocBanVe.DocPhanHoi(json);
            kq.Vao = p2.Vao; kq.GhiCache = p2.GhiCache; kq.DocCache = p2.DocCache; kq.Ra = p2.Ra;
            JsonObject goc;
            try { goc = JsonLite.Parse(json ?? "") as JsonObject; } catch (Exception) { goc = null; }
            string text = (goc?.Get("content") as List<object>)?.OfType<JsonObject>().FirstOrDefault(x => x.GetString("type") == "text")?.GetString("text");
            JsonObject nd;
            try { nd = text == null ? null : JsonLite.Parse(text) as JsonObject; } catch (Exception) { nd = null; }
            if (nd == null) { kq.Loi = p2.Loi ?? "Phản hồi AI không đúng mẫu tinh chỉnh"; return kq; }
            kq.CanSua = nd.Get("can_sua") is bool b && b;
            kq.TomTat = (nd.GetString("tom_tat") ?? "").Trim();
            kq.KichThuoc = (nd.GetString("kich_thuoc") ?? "").Trim();
            kq.Ma = nd.GetString("ma") ?? "";
            if (kq.CanSua) kq.Loi = KiemMaTam(kq.Ma);
            return kq;
        }

        private static JsonObject Anh(string base64)
        {
            var src = new JsonObject();
            src.Set("type", "base64"); src.Set("media_type", "image/png"); src.Set("data", base64 ?? "");
            var o = new JsonObject();
            o.Set("type", "image"); o.Set("source", src);
            return o;
        }

        private static JsonObject Kieu(string type) { var o = new JsonObject(); o.Set("type", type); return o; }

        private static JsonObject Obj(params (string Ten, JsonObject Kieu)[] tt)
        {
            var p = new JsonObject();
            foreach (var t in tt) p.Set(t.Ten, t.Kieu);
            JsonObject o = Kieu("object");
            o.Set("properties", p);
            o.Set("required", tt.Select(t => (object)t.Ten).ToList());
            o.Set("additionalProperties", false);
            return o;
        }

        private static JsonObject Khoi(string text, JsonObject cache)
        {
            var o = new JsonObject();
            o.Set("type", "text");
            o.Set("text", string.IsNullOrEmpty(text) ? "(trống)" : text);
            if (cache != null) o.Set("cache_control", cache);
            return o;
        }
    }
}
