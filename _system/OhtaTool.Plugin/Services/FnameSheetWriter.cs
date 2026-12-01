using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Net.Http;
using System.Text;
using Microsoft.Win32;
using OhtaTool.Plugin.Core;

namespace OhtaTool.Plugin.Services
{
    public static class FnameSheetWriter
    {
        private const string RegSubKey = @"Software\OFT_Lisp\OhtaTool\Fname";

        public static bool IsConfigured(string moduleDirectory)
        {
            var cfg = FnameDataSync.ReadConfig(moduleDirectory);
            return !string.IsNullOrEmpty(cfg.Get("write_url")) && !string.IsNullOrEmpty(cfg.Get("write_key"));
        }

        public static (bool ok, string message) SubmitCatalogRequest(string moduleDirectory, string m, string loai, string z, IList<string> thicknesses)
        {
            FnameSheetReply r = Post(moduleDirectory, "submit_request", new Dictionary<string, string>
            {
                ["loai"] = FnameUpdateRequest.LoaiCatalog,
                ["thong_so"] = FnameUpdateRequest.BuildCatalogParams(m, loai, z, thicknesses)
            }, out string error);
            return r == null ? (false, error) : (r.Ok, r.Message ?? string.Empty);
        }

        public static (bool ok, string message) SubmitTrialRequest(string moduleDirectory, TraVThuRecord record, string ghiChu, IList<byte[]> jpegs = null)
        {
            var fields = new Dictionary<string, string>
            {
                ["loai"] = FnameUpdateRequest.LoaiTrialBend,
                ["thong_so"] = FnameUpdateRequest.BuildTrialParams(record, ghiChu)
            };
            for (int i = 0; i < (jpegs?.Count ?? 0) && i < 3; i++)
                fields["anh_" + (i + 1)] = Convert.ToBase64String(jpegs[i]);

            FnameSheetReply r = Post(moduleDirectory, "submit_request", fields, out string error);
            if (r == null)
                return (false, error);
            string msg = r.Message ?? string.Empty;
            if (!r.Ok && msg.IndexOf("không hỗ trợ", StringComparison.OrdinalIgnoreCase) >= 0)
                msg += " — Apps Script trên Google chưa cập nhật: dán lại google_sheet_apps_script.gs rồi Triển khai > Quản lý các tùy chọn triển khai > Sửa > Phiên bản mới.";
            if (r.Ok && !string.IsNullOrEmpty(r.Anh))
                record.Anh = r.Anh;
            return (r.Ok, msg);
        }

        public static (bool ok, bool isAdmin, List<FnameUpdateRequest> requests, string message) ListRequests(string moduleDirectory)
        {
            FnameSheetReply r = Post(moduleDirectory, "list_requests", new Dictionary<string, string>(), out string error);
            if (r == null)
                return (false, LoadIsAdmin(), new List<FnameUpdateRequest>(), error);
            if (!r.Ok)
                return (false, LoadIsAdmin(), new List<FnameUpdateRequest>(), r.Message ?? "Google Sheet từ chối yêu cầu.");

            SaveState(r.IsAdmin, r.Requests.Count);
            return (true, r.IsAdmin, r.Requests, r.IsAdmin
                ? $"Có {r.Requests.Count} yêu cầu chờ duyệt ({DateTime.Now:HH:mm dd/MM})."
                : $"Máy {Environment.MachineName} không có trong danh sách admin.");
        }

        public static List<FnameUpdateRequest> ListMyPendingRequests(string moduleDirectory)
        {
            if (!IsConfigured(moduleDirectory))
                return null;
            FnameSheetReply r = Post(moduleDirectory, "my_requests", new Dictionary<string, string>(), out _);
            if (r == null || !r.Ok)
                return null;
            return r.Requests;
        }

        public static (bool ok, string message) Resolve(string moduleDirectory, FnameUpdateRequest request, bool approve)
        {
            FnameSheetReply r = Post(moduleDirectory, approve ? "approve_request" : "reject_request",
                new Dictionary<string, string> { ["id"] = request?.Id ?? string.Empty }, out string error);
            if (r == null)
                return (false, error);
            if (!r.Ok)
                return (false, r.Message ?? "Google Sheet từ chối yêu cầu.");

            string note = string.Empty;
            if (approve && string.Equals(request.Loai, FnameUpdateRequest.LoaiCatalog, StringComparison.OrdinalIgnoreCase))
            {
                try
                {
                    FnameCatalogData.TryParseThicknessInput(request.Get("T"), out List<string> ts, out _);
                    ApplyToLocalCache(moduleDirectory, request.Get("M"), request.Get("Loai"), request.Get("Z"), ts);
                }
                catch (Exception ex)
                {
                    OhtaTool.Plugin.Core.BugLog.Write("OHTA/FnameSheetWriter", ex);
                    note = " (Chưa cập nhật được dữ liệu trên máy: " + ex.GetBaseException().Message + " — bấm Cập nhật từ Google Sheet.)";
                }
            }
            else if (approve && request.IsLoai(FnameUpdateRequest.LoaiTrialBend))
            {
                try
                {
                    ApplyTrialToLocalCache(moduleDirectory, TraVThuRecord.FromParams(request.Params));
                }
                catch (Exception ex)
                {
                    OhtaTool.Plugin.Core.BugLog.Write("OHTA/FnameSheetWriter", ex);
                    note = " (Chưa cập nhật được dữ liệu trên máy: " + ex.GetBaseException().Message + " — bấm Cập nhật từ Google Sheet.)";
                }
            }
            else if (approve && request.IsLoai(FnameUpdateRequest.LoaiTam))
            {
                try
                {
                    TamRecord rec = TamRecord.FromParams(request.Params);
                    rec.Ngay = DateTime.Today.ToString("yyyy-MM-dd");
                    ApplyTamToLocalCache(moduleDirectory, rec);
                }
                catch (Exception ex)
                {
                    OhtaTool.Plugin.Core.BugLog.Write("OHTA/FnameSheetWriter", ex);
                    note = " (Chưa cập nhật được dữ liệu trên máy: " + ex.GetBaseException().Message + " — bấm Cập nhật từ Google Sheet.)";
                }
            }
            return (true, (r.Message ?? string.Empty) + note);
        }

        public static (bool ok, string message, string anh) SubmitTamRequest(string moduleDirectory, TamRecord record, IList<byte[]> jpegs)
        {
            var fields = new Dictionary<string, string>
            {
                ["loai"] = FnameUpdateRequest.LoaiTam,
                ["thong_so"] = FnameUpdateRequest.BuildTamParams(record)
            };
            for (int i = 0; i < (jpegs?.Count ?? 0) && i < 3; i++)
                fields["anh_" + (i + 1)] = Convert.ToBase64String(jpegs[i]);

            FnameSheetReply r = Post(moduleDirectory, "submit_request", fields, out string error);
            if (r == null)
                return (false, error, string.Empty);
            string msg = r.Message ?? string.Empty;
            if (!r.Ok && msg.IndexOf("không hỗ trợ", StringComparison.OrdinalIgnoreCase) >= 0)
                msg += " — Apps Script trên Google chưa cập nhật: dán lại google_sheet_apps_script.gs rồi Triển khai > Quản lý các tùy chọn triển khai > Sửa > Phiên bản mới.";
            return (r.Ok, msg, r.Anh ?? string.Empty);
        }

        public static void ApplyTamToLocalCache(string moduleDirectory, TamRecord record, string cacheDirectory = null)
        {
            string dir = cacheDirectory ?? FnameDataStore.DefaultCacheDirectory;
            List<TamRecord> rows = TamData.Parse(FnameDataStore.ReadLines(moduleDirectory, "tam", dir));
            TamData.Upsert(rows, record);
            Directory.CreateDirectory(dir);
            string target = Path.Combine(dir, "tam.csv");
            File.WriteAllText(target + ".tmp", string.Join("\n", TamData.ToCsvLines(rows)) + "\n", new UTF8Encoding(true));
            File.Copy(target + ".tmp", target, overwrite: true);
            File.Delete(target + ".tmp");
        }

        public static void ApplyToLocalCache(string moduleDirectory, string m, string loai, string z, IList<string> thicknesses, string cacheDirectory = null)
        {
            string dir = cacheDirectory ?? FnameDataStore.DefaultCacheDirectory;
            string[] current = FnameDataStore.ReadLines(moduleDirectory, "catalog", dir);
            string[] updated = FnameCatalogData.Upsert(current, m, loai, z, thicknesses);
            Directory.CreateDirectory(dir);
            string target = Path.Combine(dir, "catalog.csv");
            File.WriteAllText(target + ".tmp", string.Join("\n", updated) + "\n", new UTF8Encoding(true));
            File.Copy(target + ".tmp", target, overwrite: true);
            File.Delete(target + ".tmp");
        }

        public static void ApplyTrialToLocalCache(string moduleDirectory, TraVThuRecord record, string cacheDirectory = null)
        {
            string dir = cacheDirectory ?? FnameDataStore.DefaultCacheDirectory;
            List<TraVThuRecord> rows = TraVThuData.Parse(FnameDataStore.ReadLines(moduleDirectory, "trav_thu", dir));
            TraVThuData.Upsert(rows, record);
            Directory.CreateDirectory(dir);
            string target = Path.Combine(dir, "trav_thu.csv");
            File.WriteAllText(target + ".tmp", string.Join("\n", TraVThuData.ToCsvLines(rows)) + "\n", new UTF8Encoding(true));
            File.Copy(target + ".tmp", target, overwrite: true);
            File.Delete(target + ".tmp");
        }


        public static bool LoadIsAdmin() => ReadInt("ApprovalIsAdmin") == 1;

        public static bool IsAdminMachine()
        {
            if (LoadIsAdmin())
                return true;
            try
            {
                string kevPy = Path.Combine(
                    Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),
                    "OHTA_TOOL", "kev", ".venv", "Scripts", "python.exe");
                return File.Exists(kevPy);
            }
            catch
            {
                return false;
            }
        }

        public static void SaveIsAdmin(bool isAdmin)
        {
            try
            {
                using (RegistryKey key = Registry.CurrentUser.CreateSubKey(RegSubKey))
                {
                    key?.SetValue("ApprovalIsAdmin", isAdmin ? 1 : 0, RegistryValueKind.DWord);
                }
            }
            catch
            {
            }
        }

        public static int LoadPendingCount() => Math.Max(0, ReadInt("ApprovalPending"));

        public static void SaveState(bool isAdmin, int pending)
        {
            try
            {
                using (RegistryKey key = Registry.CurrentUser.CreateSubKey(RegSubKey))
                {
                    key?.SetValue("ApprovalIsAdmin", isAdmin ? 1 : 0, RegistryValueKind.DWord);
                    key?.SetValue("ApprovalPending", Math.Max(0, pending), RegistryValueKind.DWord);
                }
            }
            catch
            {
            }
        }

        private static int ReadInt(string name)
        {
            try
            {
                using (RegistryKey key = Registry.CurrentUser.OpenSubKey(RegSubKey, writable: false))
                    return key?.GetValue(name) is int v ? v : 0;
            }
            catch
            {
                return 0;
            }
        }

        public static bool IsUpdateRequired() =>
            FnameVersionGate.IsOutdated(OhtaUpdateCommands.LoadedVersion, TraVCalculator.GetSheetConfig());

        public static string UpdateRequiredMessage()
        {
            TraVCalculator.GetSheetConfig().TryGetValue(FnameSheetConfig.MinVersionKey, out string min);
            return $"Cần cập nhật OHTA TOOL: máy đang chạy v{OhtaUpdateCommands.LoadedVersion}, dữ liệu Fname yêu cầu từ v{min} trở lên "
                + "(gõ OHTAUPDATE). Trong lúc chờ vẫn đặt / sửa Fname được, chỉ khoá gửi dữ liệu lên Google Sheet.";
        }


        private static FnameSheetReply Post(string moduleDirectory, string action, Dictionary<string, string> fields, out string error)
        {
            return SheetWebApp.Post(moduleDirectory, action, fields, fields.ContainsKey("anh_1") ? 120 : 30, out _, out error);
        }
    }
}
