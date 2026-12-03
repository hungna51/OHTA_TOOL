using System;

namespace OhtaTool.Plugin.Core
{
    public sealed class BugSendResult
    {
        public bool Ok { get; private set; }
        public bool RejectedByServer { get; private set; }
        public string Message { get; private set; }

        public static BugSendResult Sent(string message = "") => new BugSendResult { Ok = true, Message = message };
        public static BugSendResult Rejected(string message) => new BugSendResult { RejectedByServer = true, Message = message };
        public static BugSendResult NetworkError(string message) => new BugSendResult { Message = message };

        public static BugSendResult FromReply(FnameSheetReply reply, string error)
        {
            if (reply == null)
                return NetworkError(error);
            if (reply.Ok)
                return Sent(reply.Message ?? "");
            return reply.Retry ? NetworkError(reply.Message ?? "") : Rejected(reply.Message ?? "");
        }
    }

    public static class BugResender
    {
        public static int Run(Func<BugReport, BugSendResult> send)
        {
            int sent = 0;
            foreach (BugReport r in BugQueue.Pending())
            {
                BugSendResult res;
                try
                {
                    res = send(r) ?? BugSendResult.NetworkError("null");
                }
                catch (Exception ex)
                {
                    res = BugSendResult.NetworkError(ex.Message);
                }
                if (res.Ok)
                {
                    BugQueue.Remove(r.Id);
                    sent++;
                }
                else if (res.RejectedByServer)
                {
                    BugQueue.Remove(r.Id);
                    BugLog.Write("BUG", "may chu tu choi bao loi " + r.Id + ", bo khoi hang cho: " + res.Message);
                }
            }
            return sent;
        }
    }
}
