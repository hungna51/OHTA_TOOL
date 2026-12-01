namespace ZwCadPlugin.Models
{
    public sealed class GroSettings
    {
        public const string KhungTamMacDinh = "Khung_IN";

        public bool UseVung { get; set; }
        public bool UseTaoKhung { get; set; } = true;
        public string LayerKhungTam { get; set; } = KhungTamMacDinh;
        public bool UseInPdf { get; set; }
        public bool XepCum { get; set; } = true;
        public bool DatMk { get; set; } = true;
        public bool UseXln { get; set; } = true;
        public bool AutoDim { get; set; } = true;

        public GroSettings Sao() => (GroSettings)MemberwiseClone();
    }
}
