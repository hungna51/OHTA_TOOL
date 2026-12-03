using System.Collections.Generic;
using System.IO;
using System.Runtime.Serialization;
using System.Runtime.Serialization.Json;
using System.Text;

namespace CsvTool.Core
{
    [DataContract]
    public sealed class GiaTam
    {
        [DataMember(EmitDefaultValue = false)] public bool TuDong;
        [DataMember(EmitDefaultValue = false)] public string LoaiPitchi;
        [DataMember(EmitDefaultValue = false)] public double DonGiaCuon;
        [DataMember] public bool CheDoRieng;
        public double TienVlHienTai;
    }

    [DataContract]
    public sealed class GiaDon
    {
        [DataMember] public string CongTy = "";
        [DataMember] public bool KhongTinhSauQuet;
        [DataMember] public int? CheDoTinh;
        [DataMember] public Dictionary<string, GiaTam> Tam = new Dictionary<string, GiaTam>();

        public GiaTam Lay(string ten)
        {
            if (!Tam.TryGetValue(ten, out GiaTam g)) Tam[ten] = g = new GiaTam();
            return g;
        }

        public void XoaThongTinCu()
        {
            foreach (GiaTam g in Tam.Values) { g.TuDong = false; g.LoaiPitchi = null; g.DonGiaCuon = 0; }
        }

        public void GiuSuaTay(string ten, ThongTinTam moi, ThongTinTam cu)
        {
            if (moi == cu || !Tam.TryGetValue(ten, out GiaTam g)) return;
            if (cu == null) { g.CheDoRieng = false; return; }
            if (g.CheDoRieng) moi.CheDoTinh = cu.CheDoTinh;
        }

        public void DoiTen(string cu, string moi)
        {
            if (Tam.ContainsKey(moi) || !Tam.TryGetValue(cu, out GiaTam g)) return;
            Tam.Remove(cu);
            Tam[moi] = g;
        }

        private static DataContractJsonSerializer BoDoc() =>
            new DataContractJsonSerializer(typeof(GiaDon), new DataContractJsonSerializerSettings { UseSimpleDictionaryFormat = true });

        public static GiaDon DocFile(string file)
        {
            if (!File.Exists(file)) return new GiaDon();
            using (var s = new FileStream(file, FileMode.Open, FileAccess.Read, FileShare.ReadWrite | FileShare.Delete))
            {
                var d = (GiaDon)BoDoc().ReadObject(s);
                d.CongTy = d.CongTy ?? "";
                d.Tam = d.Tam ?? new Dictionary<string, GiaTam>();
                return d;
            }
        }

        public void GhiFile(string file)
        {
            Directory.CreateDirectory(Path.GetDirectoryName(file));
            string tam = file + ".tmp";
            using (var s = new FileStream(tam, FileMode.Create, FileAccess.Write, FileShare.None))
            using (var w = JsonReaderWriterFactory.CreateJsonWriter(s, new UTF8Encoding(false), false, true))
                BoDoc().WriteObject(w, this);
            File.Copy(tam, file, true);
            File.Delete(tam);
        }
    }
}
