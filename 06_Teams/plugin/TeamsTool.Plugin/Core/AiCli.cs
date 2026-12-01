using System;
using System.Collections.Generic;
using System.Linq;
using System.Text;
using OhtaTool.Plugin.Core;

namespace TeamsTool.Core
{
    public static class AiCli
    {
        public const string Api = "api", ClaudeCode = "claude_code", Antigravity = "antigravity", Ling = "ling";


        public const string UrlLing = "https://api.tbox.cn/api/llm/v1/chat/completions";
        public const string ModelLingMacDinh = "Ling-3.2-flash";

        public static bool CoTep(string bodyClaude)
        {
            var o = JsonLite.Parse(bodyClaude) as JsonObject;
            return (o?.Get("messages") as List<object> ?? new List<object>()).OfType<JsonObject>()
                .SelectMany(m => (m.Get("content") as List<object> ?? new List<object>()).OfType<JsonObject>())
                .Any(k => k.GetString("type") == "document" || k.GetString("type") == "image");
        }

        public static string BodyLing(string bodyClaude, string modelLing)
        {
            YeuCau yc = TachBody(bodyClaude);
            var goc = (JsonObject)JsonLite.Parse(bodyClaude);
            var sys = new StringBuilder();
            foreach (JsonObject k in (goc.Get("system") as List<object> ?? new List<object>()).OfType<JsonObject>()) sys.Append(k.GetString("text")).Append("\n\n");
            if (yc.Schema.Length > 0)
                sys.Append("# ĐỊNH DẠNG TRẢ LỜI (BẮT BUỘC)\nChỉ trả về DUY NHẤT một đối tượng JSON đúng JSON Schema dưới (đủ mọi trường required), không giải thích, không bọc ```.\n").Append(yc.Schema);
            var user = new StringBuilder();
            foreach (JsonObject m in (goc.Get("messages") as List<object> ?? new List<object>()).OfType<JsonObject>())
                foreach (JsonObject k in (m.Get("content") as List<object> ?? new List<object>()).OfType<JsonObject>())
                    if (k.GetString("type") == "text") user.Append(k.GetString("text")).Append("\n\n");
            var tin = new List<object>();
            var s = new JsonObject(); s.Set("role", "system"); s.Set("content", sys.ToString().Trim()); tin.Add(s);
            var u = new JsonObject(); u.Set("role", "user"); u.Set("content", user.ToString().Trim()); tin.Add(u);
            var body = new JsonObject();
            body.Set("model", string.IsNullOrWhiteSpace(modelLing) ? ModelLingMacDinh : modelLing.Trim());
            body.Set("stream", false);
            body.Set("messages", tin);
            return JsonLite.Serialize(body);
        }

        public static string DoiPhanHoiLing(string json)
        {
            JsonObject goc;
            try { goc = JsonLite.Parse(json ?? "") as JsonObject; } catch (Exception) { goc = null; }
            if (goc == null) return Loi("Phản hồi Ling không đọc được: " + DongCuoi(json));
            if (goc.Get("error") is JsonObject e) return Loi("Ling: " + (e.GetString("message") ?? "lỗi không rõ"));
            var choice = (goc.Get("choices") as List<object>)?.OfType<JsonObject>().FirstOrDefault();
            string text = ((choice?.Get("message") as JsonObject)?.GetString("content") ?? "").Trim();
            int a = text.IndexOf('{'), b = text.LastIndexOf('}');
            if (a < 0 || b <= a) return Loi("Ling không trả JSON" + (text.Length > 0 ? ": " + DongCuoi(text) : ""));
            var kq = new JsonObject();
            kq.Set("stop_reason", choice?.GetString("finish_reason") == "length" ? "max_tokens" : "end_turn");
            var us = new JsonObject();
            us.Set("input_tokens", new JsonNumber("0")); us.Set("output_tokens", new JsonNumber("0"));
            kq.Set("usage", us);
            var k = new JsonObject();
            k.Set("type", "text"); k.Set("text", text.Substring(a, b - a + 1));
            kq.Set("content", new List<object> { k });
            return JsonLite.Serialize(kq);
        }

        public sealed class YeuCau
        {
            public string Model = "", Effort = "high", Schema = "", HuongDan = "", PdfBase64;
            public List<string> DanhSachAnh = new List<string>();
            public string AnhBase64
            {
                get => DanhSachAnh.Count > 0 ? DanhSachAnh[0] : null;
                set { DanhSachAnh.Clear(); if (!string.IsNullOrEmpty(value)) DanhSachAnh.Add(value); }
            }
        }

        public static YeuCau TachBody(string body)
        {
            var o = JsonLite.Parse(body) as JsonObject ?? throw new ArgumentException("body không phải JSON");
            var yc = new YeuCau { Model = o.GetString("model") ?? "" };
            var sb = new StringBuilder();
            foreach (JsonObject k in (o.Get("system") as List<object> ?? new List<object>()).OfType<JsonObject>())
                sb.Append(k.GetString("text")).Append("\n\n");
            sb.Append("---\n\n");
            foreach (JsonObject m in (o.Get("messages") as List<object> ?? new List<object>()).OfType<JsonObject>())
                foreach (JsonObject k in (m.Get("content") as List<object> ?? new List<object>()).OfType<JsonObject>())
                {
                    if (k.GetString("type") == "text") sb.Append(k.GetString("text")).Append("\n\n");
                    else if (k.GetString("type") == "document" && k.Get("source") is JsonObject src) yc.PdfBase64 = src.GetString("data");
                    else if (k.GetString("type") == "image" && k.Get("source") is JsonObject srcA)
                    {
                        string data = srcA.GetString("data");
                        if (!string.IsNullOrEmpty(data)) yc.DanhSachAnh.Add(data);
                    }
                }
            yc.HuongDan = sb.ToString().TrimEnd();
            if (o.Get("output_config") is JsonObject oc)
            {
                yc.Effort = oc.GetString("effort") ?? "high";
                if (oc.Get("format") is JsonObject f && f.Get("schema") is JsonObject s) yc.Schema = JsonLite.Serialize(s);
            }
            return yc;
        }

        public const string TepYeuCau = "yeu_cau.md", TepPdf = "ban_ve.pdf", TepAnh = "anh_tam.png", TepAnh2 = "anh_ve.png";

        public static string LoiNhan(bool coPdf, bool coAnh = false, int soAnh = 0) =>
            "Đọc tệp " + TepYeuCau + " trong thư mục làm việc và làm đúng theo hướng dẫn trong đó" + (coPdf ? "; bản vẽ cần đọc là tệp " + TepPdf + " cùng thư mục" : "") +
            (soAnh >= 2 ? "; Ảnh 1 (bản vẽ gốc) là tệp " + TepAnh + ", Ảnh 2 (hình phần mềm vừa vẽ) là tệp " + TepAnh2 + " cùng thư mục"
             : coAnh ? "; ảnh cần xem là tệp " + TepAnh + " cùng thư mục" : "") +
            ". Chỉ đọc tệp — không sửa, không tạo tệp, không chạy lệnh. Trả kết quả đúng JSON schema đã cho.";

        public static List<string> ThamSo(string nguon, YeuCau yc, string thuMuc)
        {
            var a = new List<string> { "-p", LoiNhan(yc.PdfBase64 != null, yc.AnhBase64 != null, yc.DanhSachAnh.Count), "--output-format", "json", "--json-schema", yc.Schema, "--effort", yc.Effort };
            if (nguon == ClaudeCode)
            {
                a.AddRange(new[] { "--allowed-tools", "Read" });
                if (yc.Model.StartsWith("claude-", StringComparison.Ordinal)) a.AddRange(new[] { "--model", yc.Model });
            }
            else a.AddRange(new[] { "--add-dir", thuMuc, "--print-timeout", "600s" });
            return a;
        }

        public static string ThoatThamSo(string s)
        {
            var sb = new StringBuilder("\"");
            int gach = 0;
            foreach (char c in s ?? "")
            {
                if (c == '\\') { gach++; continue; }
                if (c == '"') { sb.Append('\\', gach * 2 + 1).Append('"'); gach = 0; continue; }
                sb.Append('\\', gach).Append(c);
                gach = 0;
            }
            return sb.Append('\\', gach * 2).Append('"').ToString();
        }

        public static string DoiKetQua(string ra)
        {
            JsonObject o = null;
            foreach (string dong in Enumerable.Reverse((ra ?? "").Replace("\r", "").Split('\n')))
            {
                string d = dong.Trim();
                if (!d.StartsWith("{", StringComparison.Ordinal)) continue;
                try { o = JsonLite.Parse(d) as JsonObject; } catch (Exception) { o = null; }
                if (o != null) break;
            }
            if (o == null) return Loi("CLI không trả JSON: " + DongCuoi(ra));
            bool hong = o.Get("is_error") is bool e && e || (o.GetString("status") is string st && st != "SUCCESS");
            string chu = o.Get("structured_output") is JsonObject so ? JsonLite.Serialize(so) : BoRao(o.GetString("result") ?? o.GetString("response") ?? "");
            if (hong || chu.Trim().Length == 0)
                return Loi((o.GetString("result") ?? o.GetString("error") ?? o.GetString("message") ?? o.GetString("status") ?? "CLI báo lỗi").Trim());
            var kq = new JsonObject();
            kq.Set("stop_reason", "end_turn");
            var u = new JsonObject();
            u.Set("input_tokens", new JsonNumber("0"));
            u.Set("output_tokens", new JsonNumber("0"));
            kq.Set("usage", u);
            var k = new JsonObject();
            k.Set("type", "text");
            k.Set("text", chu);
            kq.Set("content", new List<object> { k });
            return JsonLite.Serialize(kq);
        }

        private static string BoRao(string s)
        {
            string t = (s ?? "").Trim();
            if (!t.StartsWith("```", StringComparison.Ordinal)) return t;
            int a = t.IndexOf('\n'), b = t.LastIndexOf("```", StringComparison.Ordinal);
            return a > 0 && b > a ? t.Substring(a + 1, b - a - 1).Trim() : t;
        }

        private static string Loi(string msg)
        {
            var e = new JsonObject();
            e.Set("type", "cli_error");
            e.Set("message", msg);
            var o = new JsonObject();
            o.Set("type", "error");
            o.Set("error", e);
            return JsonLite.Serialize(o);
        }

        private static string DongCuoi(string s) => (s ?? "").Trim().Split('\n').LastOrDefault()?.Trim() ?? "";
    }

    public sealed class GhepLuong
    {
        private readonly Action<string> _suyNghi;
        private readonly StringBuilder _chu = new StringBuilder();
        private readonly JsonObject _usage = new JsonObject();
        private string _dung;

        public GhepLuong(Action<string> suyNghi) { _suyNghi = suyNghi ?? (s => { }); }

        public string Loi { get; private set; }

        public static string Body(string body)
        {
            if (!(JsonLite.Parse(body) is JsonObject o)) return body;
            o.Set("stream", true);
            if (System.Text.RegularExpressions.Regex.IsMatch(o.GetString("model") ?? "", @"^claude-(3|[a-z]+-3|[a-z]+-4(-[0-5])?(-\d{8})?$)")) return JsonLite.Serialize(o);
            var th = new JsonObject();
            th.Set("type", "adaptive");
            th.Set("display", "summarized");
            o.Set("thinking", th);
            return JsonLite.Serialize(o);
        }

        public void Them(string dong)
        {
            if (dong == null || !dong.StartsWith("data:", StringComparison.Ordinal)) return;
            JsonObject ev;
            try { ev = JsonLite.Parse(dong.Substring(5).Trim()) as JsonObject; } catch (Exception) { return; }
            if (ev == null) return;
            switch (ev.GetString("type"))
            {
                case "message_start":
                    ChepUsage((ev.Get("message") as JsonObject)?.Get("usage") as JsonObject);
                    break;
                case "content_block_start":
                    string loai = (ev.Get("content_block") as JsonObject)?.GetString("type");
                    if (loai == "thinking") _suyNghi("\n💭 ");
                    else if (loai == "text") _suyNghi("\n✍ ");
                    break;
                case "content_block_delta":
                    if (ev.Get("delta") is JsonObject d)
                    {
                        if (d.GetString("type") == "thinking_delta") _suyNghi(d.GetString("thinking") ?? "");
                        else if (d.GetString("type") == "text_delta") { string t = d.GetString("text") ?? ""; _chu.Append(t); _suyNghi(t); }
                    }
                    break;
                case "message_delta":
                    _dung = (ev.Get("delta") as JsonObject)?.GetString("stop_reason") ?? _dung;
                    ChepUsage(ev.Get("usage") as JsonObject);
                    break;
                case "error":
                    Loi = JsonLite.Serialize(ev);
                    break;
            }
        }

        private void ChepUsage(JsonObject u)
        {
            if (u == null) return;
            foreach (string k in new[] { "input_tokens", "cache_creation_input_tokens", "cache_read_input_tokens", "output_tokens" })
                if (u.Get(k) != null) _usage.Set(k, u.Get(k));
        }

        public string KetQua()
        {
            if (Loi != null) return Loi;
            var khoi = new JsonObject();
            khoi.Set("type", "text");
            khoi.Set("text", _chu.ToString());
            var kq = new JsonObject();
            kq.Set("type", "message");
            kq.Set("role", "assistant");
            kq.Set("content", new List<object> { khoi });
            kq.Set("stop_reason", _dung ?? "end_turn");
            kq.Set("usage", _usage);
            return JsonLite.Serialize(kq);
        }
    }
}
