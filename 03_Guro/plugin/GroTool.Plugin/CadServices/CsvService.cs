using System;
using System.IO;
#if ZWCAD
using ZwSoft.ZwCAD.ApplicationServices;
#else
using Autodesk.AutoCAD.ApplicationServices;
#endif
using ZwCadPlugin.Core;

namespace ZwCadPlugin.CadServices
{
    public static class CsvService
    {
        public static string DuongDan()
        {
            string thuMuc = Application.GetSystemVariable("DWGPREFIX") as string ?? string.Empty;
            return Path.Combine(thuMuc, TenDonBanVe() + ".csv");
        }

        public static string TenDonBanVe()
        {
            string ten = Application.GetSystemVariable("DWGNAME") as string ?? string.Empty;
            return CsvGro.TenDon(ten);
        }

        public static CsvGro TryDoc(string duongDan, out string loi)
        {
            loi = null;
            if (!File.Exists(duongDan))
            {
                loi = "không thấy file CSV";
                return null;
            }
            try
            {
                using (var fs = new FileStream(duongDan, FileMode.Open, FileAccess.Read, FileShare.ReadWrite | FileShare.Delete))
                using (var ms = new MemoryStream())
                {
                    fs.CopyTo(ms);
                    return CsvGro.Doc(ms.ToArray());
                }
            }
            catch (Exception ex)
            {
                ZwCadPlugin.OhtaBugBridge.Log("GRO/CsvService", ex);
                loi = "không đọc được CSV (" + ex.Message + ")";
                return null;
            }
        }

        public static FileStream MoDeGhi(string duongDan)
        {
            return new FileStream(duongDan, FileMode.Open, FileAccess.ReadWrite, FileShare.None);
        }

        public static byte[] DocHet(FileStream fs)
        {
            fs.Position = 0;
            using (var ms = new MemoryStream())
            {
                fs.CopyTo(ms);
                return ms.ToArray();
            }
        }

        public static void GhiDe(FileStream fs, byte[] data)
        {
            fs.Position = 0;
            fs.SetLength(0);
            fs.Write(data, 0, data.Length);
            fs.Flush(true);
        }
    }
}
