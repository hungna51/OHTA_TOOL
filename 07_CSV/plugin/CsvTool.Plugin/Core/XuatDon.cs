using System;
using System.Collections.Generic;
using System.IO;
using System.Runtime.Serialization;
using System.Runtime.Serialization.Json;
using System.Text;

namespace CsvTool.Core
{
    [DataContract]
    public sealed class KetQuaXuatDon
    {
        [DataMember(Name = "xong", Order = 0)] public bool Xong;
        [DataMember(Name = "thanh_cong", Order = 1)] public bool ThanhCong;
        [DataMember(Name = "bat_dau", Order = 2)] public string BatDau = "";
        [DataMember(Name = "so_tam", Order = 3)] public int SoTam;
        [DataMember(Name = "csv", Order = 4)] public string Csv;
        [DataMember(Name = "file_a", Order = 5)] public string FileA;
        [DataMember(Name = "pdf", Order = 6)] public string Pdf;
        [DataMember(Name = "loi", Order = 7)] public List<string> Loi = new List<string>();
        [DataMember(Name = "canh_bao", Order = 8)] public List<string> CanhBao = new List<string>();
        [DataMember(Name = "trang_thai", Order = 9)] public string TrangThai = "";
        [DataMember(Name = "moc_a", Order = 10)] public long MocA;
        [DataMember(Name = "moc_pdf", Order = 11)] public long MocPdf;
    }

    public static class XuatDon
    {
        public static string DuongKetQua(string thuMucDon) => Path.Combine(thuMucDon, "ai", "xuat_don.json");

        public static string Ten2(string f) =>
            Path.Combine(Path.GetDirectoryName(f), Path.GetFileNameWithoutExtension(f) + " (2)" + Path.GetExtension(f));

        /// shortcut: "(2)" luôn bị ghi đè ở lần sau, chưa đánh số (3), (4)…; cần giữ nhiều bản thì đổi ở đây.
        public static string TepRa(string f, long mocCu, Func<string, bool> co, Func<string, long> moc)
        {
            if (!co(f)) return f;
            return mocCu != 0 && moc(f) == mocCu ? f : Ten2(f);
        }

        private static DataContractJsonSerializer BoDoc() => new DataContractJsonSerializer(typeof(KetQuaXuatDon));

        public static KetQuaXuatDon Doc(string file)
        {
            try
            {
                if (!File.Exists(file)) return null;
                using (var s = new FileStream(file, FileMode.Open, FileAccess.Read, FileShare.ReadWrite | FileShare.Delete))
                    return (KetQuaXuatDon)BoDoc().ReadObject(s);
            }
            catch (Exception) { return null; }
        }

        public static string ThanhChuoi(KetQuaXuatDon k)
        {
            using (var m = new MemoryStream())
            {
                BoDoc().WriteObject(m, k);
                return Encoding.UTF8.GetString(m.ToArray());
            }
        }

        public static void Ghi(string file, KetQuaXuatDon k)
        {
            Directory.CreateDirectory(Path.GetDirectoryName(file));
            string tam = file + ".tmp";
            File.WriteAllText(tam, ThanhChuoi(k), new UTF8Encoding(false));
            File.Copy(tam, file, true);
            File.Delete(tam);
        }
    }
}
