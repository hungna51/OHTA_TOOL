using System;
using System.Collections.Generic;
using System.Linq;
using System.Net.Http;
using System.Text;
using OhtaTool.Plugin.Core;

namespace OhtaTool.Plugin.Services
{
    public static class SheetWebApp
    {
        public static FnameSheetReply Post(string fnameModuleDir, string action, Dictionary<string, string> fields,
            int timeoutSeconds, out string body, out string error,
            Action<long, long> progress = null, System.Threading.CancellationToken ct = default)
        {
            body = null;
            error = null;
            if (SheetActions.RequiresVersionGate(action) && FnameSheetWriter.IsUpdateRequired())
            {
                error = FnameSheetWriter.UpdateRequiredMessage();
                return null;
            }
            Dictionary<string, string> cfg = FnameDataSync.ReadConfig(fnameModuleDir);
            string url = cfg.Get("write_url");
            string key = cfg.Get("write_key");
            if (string.IsNullOrEmpty(url) || string.IsNullOrEmpty(key))
            {
                error = "Chưa cấu hình ghi lên Google Sheet: cần write_url trong " + FnameDataSync.ConfigPath(fnameModuleDir)
                    + " và write_key trong " + FnameDataSync.KeyPath(fnameModuleDir) + " (hướng dẫn ở đầu file google_sheet_apps_script.gs).";
                return null;
            }

            fields["key"] = key;
            fields["action"] = action;
            fields["gid"] = cfg.Get("catalog") ?? string.Empty;
            fields["machine"] = Environment.MachineName;
            try
            {
#if NETFRAMEWORK
                System.Net.ServicePointManager.SecurityProtocol |= System.Net.SecurityProtocolType.Tls12;
#endif
                using (var http = new HttpClient { Timeout = TimeSpan.FromSeconds(timeoutSeconds) })
                {
                    string form = string.Join("&", fields.Select(kv => Uri.EscapeDataString(kv.Key) + "=" + EscapeLong(kv.Value ?? string.Empty)));
                    byte[] bytes = Encoding.UTF8.GetBytes(form);
                    var sw = System.Diagnostics.Stopwatch.StartNew();
                    var content = new ProgressContent(bytes, "application/x-www-form-urlencoded", progress, ct);
                    HttpResponseMessage resp = http.PostAsync(url, content, ct).GetAwaiter().GetResult();
                    body = resp.Content.ReadAsStringAsync().GetAwaiter().GetResult();
                    FnameSheetReply reply = FnameSheetReply.Parse(body);
                    if (reply == null)
                        error = "Apps Script không trả về kết quả hợp lệ (HTTP " + (int)resp.StatusCode
                            + "). Kiểm tra write_url, đã triển khai phiên bản mới và chọn \"Người có quyền truy cập: Bất kỳ ai\".";
                    BugLog.Write("SHEET", action + " " + bytes.Length / 1024 + " KB, " + sw.ElapsedMilliseconds + " ms, HTTP " + (int)resp.StatusCode
                        + (reply == null ? ", khong doc duoc JSON" : ", ok=" + reply.Ok + (string.IsNullOrEmpty(reply.Message) ? "" : ": " + reply.Message)));
                    return reply;
                }
            }
            catch (Exception ex)
            {
                error = "Không kết nối được Google Sheet (" + ex.GetBaseException().Message + ").";
                BugLog.Write("SHEET", action + " LOI: " + ex.GetBaseException().Message);
                return null;
            }
        }

        internal static string EscapeLong(string value)
        {
            const int chunk = 30000;
            if (value.Length <= chunk)
                return Uri.EscapeDataString(value);
            var sb = new StringBuilder(value.Length + value.Length / 4);
            int i = 0;
            while (i < value.Length)
            {
                int len = Math.Min(chunk, value.Length - i);
                if (i + len < value.Length && char.IsHighSurrogate(value[i + len - 1]))
                    len--;
                sb.Append(Uri.EscapeDataString(value.Substring(i, len)));
                i += len;
            }
            return sb.ToString();
        }
    }
}
