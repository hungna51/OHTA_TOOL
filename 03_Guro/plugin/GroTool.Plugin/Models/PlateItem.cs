using System;
using System.Collections.Generic;
using System.ComponentModel;
using System.Runtime.CompilerServices;
#if ZWCAD
using ZwSoft.ZwCAD.DatabaseServices;
#else
using Autodesk.AutoCAD.DatabaseServices;
#endif
using ZwCadPlugin.Core;

namespace ZwCadPlugin.Models
{
    public class PlateItem : INotifyPropertyChanged
    {
        private string _bango = string.Empty;
        private string _thickness = string.Empty;
        private string _quantity = string.Empty;
        private string _material = string.Empty;
        private string _gc = string.Empty;
        private string _status = string.Empty;
        private bool _isOrphan;
        private bool _isModified;
        private string _canhBao;

        private string _role = string.Empty;
        private string _primaryBango = string.Empty;
        private string _customerNote = string.Empty;
        private bool _noCuttingShape;

        public string Bango
        {
            get => _bango;
            set { if (_bango != value) { _bango = value; OnPropertyChanged(); CapNhatDaSua(); } }
        }

        public string Quantity
        {
            get => _quantity;
            set { if (_quantity != value) { _quantity = value; OnPropertyChanged(); CapNhatDaSua(); } }
        }

        public string Material
        {
            get => _material;
            set { if (_material != value) { _material = value; OnPropertyChanged(); CapNhatDaSua(); } }
        }

        public string Thickness
        {
            get => _thickness;
            set { if (_thickness != value) { _thickness = value; OnPropertyChanged(); CapNhatDaSua(); } }
        }

        public string GC
        {
            get => _gc;
            set { if (_gc != value) { _gc = value; OnPropertyChanged(); CapNhatDaSua(); } }
        }

        public string Role
        {
            get => _role;
            set
            {
                if (_role != value)
                {
                    _role = value ?? string.Empty;
                    OnPropertyChanged();
                    OnPropertyChanged(nameof(Note));
                    OnPropertyChanged(nameof(Status));
                }
            }
        }

        public string PrimaryBango
        {
            get => _primaryBango;
            set
            {
                if (_primaryBango != value)
                {
                    _primaryBango = value ?? string.Empty;
                    OnPropertyChanged();
                    OnPropertyChanged(nameof(Note));
                    OnPropertyChanged(nameof(Status));
                }
            }
        }

        public string CustomerNote
        {
            get => _customerNote;
            set
            {
                if (_customerNote != value)
                {
                    _customerNote = value ?? string.Empty;
                    OnPropertyChanged();
                    OnPropertyChanged(nameof(LaXuLySht));
                    TinhLoi();
                }
            }
        }

        public bool LaXuLySht => JapanNoteTranslator.LaXuLySht(_customerNote);

        public bool CoMkChuaDat { get; set; }

        private string _ghiChuThem = string.Empty;

        public string GhiChuThem
        {
            get => _ghiChuThem;
            set
            {
                if (_ghiChuThem != value)
                {
                    _ghiChuThem = value ?? string.Empty;
                    OnPropertyChanged();
                    OnPropertyChanged(nameof(Note));
                    OnPropertyChanged(nameof(Status));
                }
            }
        }

        public bool NoCuttingShape
        {
            get => _noCuttingShape;
            set
            {
                if (_noCuttingShape != value)
                {
                    _noCuttingShape = value;
                    OnPropertyChanged();
                    TinhLoi();
                }
            }
        }

        public string GocBango { get; private set; }
        public string GocQuantity { get; private set; }
        public string GocMaterial { get; private set; }
        public string GocThickness { get; private set; }

        public bool DaSuaBango => !Bang(_bango, GocBango);
        public bool DaSuaQuantity => !Bang(_quantity, GocQuantity);
        public bool DaSuaMaterial => !Bang(_material, GocMaterial);
        public bool DaSuaThickness => !Bang(_thickness, GocThickness);
        public string GocGC { get; private set; }
        public bool DaSuaGC => !string.Equals(CsvGro.ChuanHoaGC(_gc), CsvGro.ChuanHoaGC(GocGC), StringComparison.Ordinal);

        private static bool Bang(string a, string b) =>
            string.Equals((a ?? string.Empty).Trim(), (b ?? string.Empty).Trim(), StringComparison.Ordinal);

        private void CapNhatDaSua()
        {
            IsModified = DaSuaBango || DaSuaQuantity || DaSuaMaterial || DaSuaThickness || DaSuaGC;
            TinhLoi();
        }


        private string _loi;
        private bool _trungBango;

        public string CsvQ { get; set; }
        public string CsvT { get; set; }

        public bool TrungBango
        {
            get => _trungBango;
            set { if (_trungBango != value) { _trungBango = value; TinhLoi(); } }
        }

        public string Loi => _loi;

        public int MucDo => _isOrphan || _noCuttingShape || !string.IsNullOrEmpty(_loi) ? 2
                          : _isModified || !string.IsNullOrEmpty(_canhBao) || LaXuLySht ? 1 : 0;

        private void TinhLoi()
        {
            string moi = null;
            if (!_isOrphan)
            {
                var ds = KiemTraTam.Loi(_quantity, _thickness, _material,
                                        DaSuaQuantity ? null : CsvQ,
                                        DaSuaThickness ? null : CsvT);
                if (_trungBango) ds.Insert(0, "Trùng bango");
                if (ds.Count > 0) moi = string.Join("; ", ds);
            }
            if (moi != _loi)
            {
                _loi = moi;
                OnPropertyChanged(nameof(Loi));
            }
            _status = TinhGhiChu();
            OnPropertyChanged(nameof(Note));
            OnPropertyChanged(nameof(Status));
            OnPropertyChanged(nameof(MucDo));
            OnPropertyChanged(nameof(StatusColor));
        }

        public string Note => TinhGhiChu();

        public string Status
        {
            get => Note;
            set { if (_status != value) { _status = value; OnPropertyChanged(); } }
        }

        public bool IsOrphan
        {
            get => _isOrphan;
            set
            {
                if (_isOrphan != value)
                {
                    _isOrphan = value;
                    OnPropertyChanged();
                    TinhLoi();
                }
            }
        }

        public bool IsModified
        {
            get => _isModified;
            private set
            {
                if (_isModified != value)
                {
                    _isModified = value;
                    _status = TinhGhiChu();
                    OnPropertyChanged();
                    OnPropertyChanged(nameof(Note));
                    OnPropertyChanged(nameof(Status));
                    OnPropertyChanged(nameof(StatusColor));
                    OnPropertyChanged(nameof(MucDo));
                }
            }
        }

        public string StatusColor
        {
            get
            {
                if (MucDo == 2)
                {
                    if (_isOrphan) return "#E53935";
                    if (_noCuttingShape) return "#DC2626";
                    return "#B91C1C";
                }
                if (MucDo == 1)
                {
                    if (_isModified) return "#FB8C00";
                    return "#D97706";
                }
                return "#43A047";
            }
        }

        public string CanhBao
        {
            get => _canhBao;
            set
            {
                if (_canhBao != value)
                {
                    _canhBao = value;
                    _status = TinhGhiChu();
                    OnPropertyChanged();
                    OnPropertyChanged(nameof(Note));
                    OnPropertyChanged(nameof(Status));
                    OnPropertyChanged(nameof(StatusColor));
                    OnPropertyChanged(nameof(MucDo));
                }
            }
        }

        public static bool HienVaiTro { get; set; } = true;

        public void LamMoiGhiChu()
        {
            _status = TinhGhiChu();
            OnPropertyChanged(nameof(Note));
            OnPropertyChanged(nameof(Status));
        }

        public void ThemCanhBao(string s)
        {
            CanhBao = string.IsNullOrEmpty(_canhBao) ? s : _canhBao + "; " + s;
        }

        private string TinhGhiChu()
        {
            var lines = new List<string>();

            if (HienVaiTro && string.Equals(_role, "HONZU", StringComparison.OrdinalIgnoreCase))
            {
                lines.Add("Bản chính");
            }
            else if (HienVaiTro && string.Equals(_role, "GYAKUZU", StringComparison.OrdinalIgnoreCase))
            {
                lines.Add(string.IsNullOrEmpty(_primaryBango) ? "Bản nghịch" : "Bản nghịch - " + _primaryBango);
            }

            if (!string.IsNullOrWhiteSpace(_customerNote))
            {
                lines.Add(_customerNote.Trim());
            }

            if (!string.IsNullOrWhiteSpace(_ghiChuThem))
            {
                lines.Add(_ghiChuThem.Trim());
            }

            if (_isOrphan)
            {
                lines.Add("[!] Hình cô đơn (Thiếu thông tin)");
            }
            else if (_noCuttingShape)
            {
                lines.Add("[!] Không tìm thấy hình cắt");
            }

            if (!string.IsNullOrEmpty(_loi))
            {
                lines.Add("LỖI: " + _loi);
            }

            if (_isModified)
            {
                lines.Add("Đã sửa (Chưa lưu)");
            }

            if (!string.IsNullOrEmpty(_canhBao))
            {
                lines.Add(_canhBao);
            }

            if (LaXuLySht)
            {
                lines.Add("[!] Cần xử lý đổi nét 4-SHT");
            }

            return string.Join("\n", lines);
        }

        public void DanhDauDaKhop()
        {
            GocBango = _bango;
            GocQuantity = _quantity;
            GocMaterial = _material;
            GocThickness = _thickness;
            GocGC = _gc;
            CapNhatDaSua();
            _status = TinhGhiChu();
            OnPropertyChanged(nameof(Note));
            OnPropertyChanged(nameof(Status));
        }

        public ObjectId FrameId { get; set; } = ObjectId.Null;
        public ObjectId BangoTextId { get; set; } = ObjectId.Null;
        public ObjectId MaKhacTextId { get; set; } = ObjectId.Null;
        public List<ObjectId> FnameTextIds { get; set; } = new List<ObjectId>();
        public Extents3d BoundingBox { get; set; }

        public Extents3d? FrameBoundingBox { get; set; }

        public event PropertyChangedEventHandler PropertyChanged;
        protected void OnPropertyChanged([CallerMemberName] string propName = null)
        {
            PropertyChanged?.Invoke(this, new PropertyChangedEventArgs(propName));
        }
    }
}
