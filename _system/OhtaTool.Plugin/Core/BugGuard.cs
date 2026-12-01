using System;

namespace OhtaTool.Plugin.Core
{
    public static class BugGuard
    {
        public static Func<byte[]> Capture { get; set; }
        public static Func<string, string, bool> AskUser { get; set; }
        public static Action<string, string, string, byte[]> ShowForm { get; set; }
        public static Action<string> Notify { get; set; }

        public static void Run(string lenh, Action body)
        {
            BugLog.Write(lenh, "bat dau");
            try
            {
                body();
            }
            catch (Exception ex)
            {
                if (IsUserCancel(ex))
                {
                    BugLog.Write(lenh, "nguoi dung huy");
                    return;
                }
                ReportException(lenh, ex);
            }
        }

        public static void ReportException(string nguon, Exception ex)
        {
            try
            {
                BugLog.Write(nguon, ex);
                if (ex == null || IsUserCancel(ex))
                    return;
                try { Notify?.Invoke("\n[OHTA TOOL] Loi lenh " + nguon + ": " + BugReport.ShortError(ex.Message) + "\n"); } catch { }
                if (!BugDedup.ShouldAsk(nguon, ex))
                    return;
                Ask(nguon, BugReport.ShortError(ex.Message), ex.ToString());
            }
            catch
            {
            }
        }

        public static void ReportLispError(string nguon, string loi)
        {
            try
            {
                BugLog.Write(nguon, "LOI LISP: " + loi);
                if (!BugDedup.ShouldAsk(nguon, loi))
                    return;
                Ask(nguon, BugReport.ShortError(loi), loi);
            }
            catch
            {
            }
        }

        private static void Ask(string nguon, string tomTat, string chiTiet)
        {
            byte[] anh = Capture?.Invoke();
            if (AskUser == null)
                return;
            bool gui;
            BugDedup.InReport = true;
            try
            {
                gui = AskUser(nguon, tomTat);
            }
            finally
            {
                BugDedup.InReport = false;
            }
            if (gui)
                ShowForm?.Invoke(nguon, tomTat, chiTiet, anh);
        }

        public static bool IsUserCancel(Exception ex)
        {
            try
            {
                object status = ex?.GetType().GetProperty("ErrorStatus")?.GetValue(ex, null);
                return status != null && string.Equals(status.ToString(), "UserBreak", StringComparison.OrdinalIgnoreCase);
            }
            catch
            {
                return false;
            }
        }
    }
}
