using System;
using System.Collections.Generic;
using System.IO;
using System.Runtime.Serialization;
using System.Runtime.Serialization.Json;

namespace CsvTool.Core
{
    [DataContract]
    public sealed class DongBangGia
    {
        [DataMember] public string VatLieu;
        [DataMember] public double DoDay, DonGia, GiaUon, GiaCat, GiaMoLo, GiaTappu, GiaVat, TyTrong = 7.85;
    }

    [DataContract]
    public sealed class CongTyDacBiet
    {
        [DataMember] public double DonGiaTamDon, DonGiaTamGiaCong;
        [DataMember] public bool SoSanhGiaThuong;
    }

    [DataContract]
    public sealed class BangGia
    {
        [DataMember] public DateTime CapNhat;
        [DataMember] public List<DongBangGia> Dong = new List<DongBangGia>();
        [DataMember] public Dictionary<string, bool> CongTyUuDai = new Dictionary<string, bool>();
        [DataMember] public Dictionary<string, string> TenNhat = new Dictionary<string, string>();
        [DataMember] public Dictionary<string, CongTyDacBiet> DacBiet = new Dictionary<string, CongTyDacBiet>();
        [DataMember] public Dictionary<string, double> HeSoVL = new Dictionary<string, double>();
        [DataMember] public Dictionary<string, double> HeSoGiaCong = new Dictionary<string, double>();
        [DataMember] public List<double> PitchiTrongLuong = new List<double>(), PitchiChieuDai = new List<double>();
        [DataMember] public List<double> HeSoCuon = new List<double>();
        [DataMember] public double GiaToiThieu, BuToiDa;

        public const string LoiThieuCaiDat = "Database chưa có cài đặt giá tối thiểu / bù tối đa (bảng CaiDatGia). Thêm trên web price-calc trước.";

        private static DataContractJsonSerializer BoDoc() =>
            new DataContractJsonSerializer(typeof(BangGia), new DataContractJsonSerializerSettings { UseSimpleDictionaryFormat = true });

        public byte[] ThanhByte()
        {
            using (var m = new MemoryStream()) { BoDoc().WriteObject(m, this); return m.ToArray(); }
        }

        public static BangGia TuByte(byte[] b)
        {
            using (var m = new MemoryStream(b)) return (BangGia)BoDoc().ReadObject(m);
        }
    }

    public interface INguonBangGia
    {
        BangGia Doc();
    }
}
