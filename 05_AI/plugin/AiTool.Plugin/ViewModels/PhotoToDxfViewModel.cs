using System;
using System.Collections.Generic;
using System.Collections.ObjectModel;
using System.ComponentModel;
using System.Diagnostics;
using System.IO;
using System.Linq;
using System.Runtime.CompilerServices;
using System.Text;
using System.Threading;
using System.Windows;
using System.Windows.Input;
using System.Windows.Media;
using System.Windows.Media.Imaging;
using System.Windows.Threading;
using AiTool.Core;
using AiTool.Services;
#if ZWCAD
using ZwSoft.ZwCAD.ApplicationServices;
using CadApplication = ZwSoft.ZwCAD.ApplicationServices.Application;
#else
using Autodesk.AutoCAD.ApplicationServices;
using CadApplication = Autodesk.AutoCAD.ApplicationServices.Application;
#endif

namespace AiTool.ViewModels
{
    public sealed class Lenh : ICommand
    {
        private readonly Action<object> _a;
        public Lenh(Action a) { _a = _ => a(); }
        public Lenh(Action<object> a) { _a = a; }
        public event EventHandler CanExecuteChanged { add { } remove { } }
        public bool CanExecute(object p) => true;
        public void Execute(object p) => _a(p);
    }

    public sealed class DongLanThu : INotifyPropertyChanged
    {
        public LanThu L { get; set; }
        public ImageSource AnhNho { get; set; }
        public string Gio => L.Gio;
        public string MoTa => L.MoTa;

        private bool _laMoiXong;
        public bool LaMoiXong { get => _laMoiXong; set { if (_laMoiXong != value) { _laMoiXong = value; OnChanged(); OnChanged(nameof(NhanTrangThai)); OnChanged(nameof(CoTrangThai)); OnChanged(nameof(NenTrangThai)); OnChanged(nameof(ChuTrangThai)); } } }

        private bool _laDaChen;
        public bool LaDaChen { get => _laDaChen; set { if (_laDaChen != value) { _laDaChen = value; OnChanged(); OnChanged(nameof(NhanTrangThai)); OnChanged(nameof(CoTrangThai)); OnChanged(nameof(NenTrangThai)); OnChanged(nameof(ChuTrangThai)); } } }

        public bool CoLoi => !string.IsNullOrEmpty(L?.Loi);
        public bool CoTinhChinh => !string.IsNullOrEmpty(L?.NhatKyTinhChinh);
        public bool CoXacNhan => L != null && L.CanXacNhan.Count > 0;

        public string NhanTrangThai =>
            CoLoi ? "Lỗi" :
            LaDaChen ? "Đã chèn" :
            LaMoiXong ? "Mới xong" :
            CoTinhChinh ? "Đã tinh chỉnh" :
            CoXacNhan ? "Xác nhận" : "";

        public bool CoTrangThai => NhanTrangThai.Length > 0;

        public Brush NenTrangThai =>
            CoLoi ? TaoBrush(0xFE, 0xE2, 0xE2) :
            LaDaChen ? TaoBrush(0xDC, 0xFC, 0xE7) :
            LaMoiXong ? TaoBrush(0xDB, 0xEA, 0xFE) :
            CoTinhChinh ? TaoBrush(0xED, 0xE9, 0xFE) :
            TaoBrush(0xFE, 0xF3, 0xC7);

        public Brush ChuTrangThai =>
            CoLoi ? TaoBrush(0xB4, 0x23, 0x18) :
            LaDaChen ? TaoBrush(0x16, 0x65, 0x34) :
            LaMoiXong ? TaoBrush(0x1D, 0x4E, 0xD8) :
            CoTinhChinh ? TaoBrush(0x5B, 0x3F, 0xD1) :
            TaoBrush(0x92, 0x40, 0x0E);

        private static Brush TaoBrush(byte r, byte g, byte b)
        {
            var br = new SolidColorBrush(Color.FromRgb(r, g, b));
            br.Freeze();
            return br;
        }

        public event PropertyChangedEventHandler PropertyChanged;
        private void OnChanged([CallerMemberName] string p = null) => PropertyChanged?.Invoke(this, new PropertyChangedEventArgs(p));
    }

    public sealed class DongHangCho : INotifyPropertyChanged
    {
        public MucHangChoCore M { get; }
        public ImageSource AnhNho { get; }

        public DongHangCho(MucHangChoCore m, ImageSource anhNho)
        {
            M = m;
            AnhNho = anhNho;
        }

        public string Id => M.Id;
        public string Nhan => M.Nhan;
        public bool DangChay => M.TrangThai == TrangThaiViec.DangChay;
        public bool DangCho => M.TrangThai == TrangThaiViec.DangCho;

        public string GhiChu
        {
            get => M.GhiChu;
            set
            {
                if (M.TrangThai != TrangThaiViec.DangCho) return;
                string v = value ?? "";
                if (M.GhiChu == v) return;
                M.GhiChu = v;
                OnChanged();
                OnChanged(nameof(MoTaNgan));
            }
        }

        private string _tienDo = "Đang chờ lượt";
        public string TienDo
        {
            get => _tienDo;
            set { if (_tienDo != value) { _tienDo = value ?? ""; OnChanged(); OnChanged(nameof(MoTaNgan)); } }
        }

        public string MoTaNgan => DangChay ? _tienDo : (string.IsNullOrWhiteSpace(M.GhiChu) ? "Đang chờ · bấm thêm ghi chú" : "Ghi chú: " + M.GhiChu.Trim());

        public void CapNhatTrangThai()
        {
            OnChanged(nameof(DangChay));
            OnChanged(nameof(DangCho));
            OnChanged(nameof(MoTaNgan));
        }

        public event PropertyChangedEventHandler PropertyChanged;
        private void OnChanged([CallerMemberName] string p = null) => PropertyChanged?.Invoke(this, new PropertyChangedEventArgs(p));
    }

    /// <summary>
    /// ViewModel của cửa sổ nổi Photo to DXF: hàng chờ AI nối tiếp (chạy ngầm khi ẩn cửa sổ),
    /// file code Python riêng của tấm (&lt;bango&gt;.py), AI kiểm &amp; tinh chỉnh 2 ảnh kèm Hoàn tác.
    /// </summary>
    public sealed class PhotoToDxfViewModel : INotifyPropertyChanged
    {
        public static PhotoToDxfViewModel HienTai { get; private set; }

        private static readonly string[] DuoiNhan = { ".png", ".jpg", ".jpeg", ".bmp", ".gif", ".tif", ".tiff", ".pdf", ".dxf" };
        private static readonly string[] DuoiAnh = { ".png", ".jpg", ".jpeg", ".bmp", ".gif", ".tif", ".tiff" };
        private readonly Dispatcher _ui;
        private readonly HangChoCore _hangChoCore = new HangChoCore();
        private readonly HashSet<string> _daChen = new HashSet<string>(StringComparer.OrdinalIgnoreCase);
        private readonly HashSet<string> _moiXong = new HashSet<string>(StringComparer.OrdinalIgnoreCase);
        private CancellationTokenSource _huyDangChay;
        private string _thuMucDangVeThuCong;
        private bool _dangNapDs;
        private string _maPyGocDoc = "";

        public PhotoToDxfViewModel(string mauNhan, string thuMucModule)
        {
            _ui = Dispatcher.CurrentDispatcher;
            MauNhan = string.IsNullOrWhiteSpace(mauNhan) ? "#5B3FD1" : mauNhan;
            Exe = DuongDan.Exe(thuMucModule);

            _batGhiChu = DocReg("ghi_chu_bo_sung") == "1";
            _tuKiemSauVe = DocReg("tu_kiem_sau_ve") == "1";
            _ghimTrenCung = DocReg("ghim_cua_so") != "0";
            _thuGonCotTrai = DocReg("thu_gon_cot_trai") == "1";

            DanCmd = new Lenh(Dan);
            ChonTepCmd = new Lenh(ChonTep);
            GuiCmd = new Lenh(GuiComposer);
            HuyNhapCmd = new Lenh(HuyComposer);

            XoaMucChoCmd = new Lenh(p => { if (p is DongHangCho d) XoaHoacHuyMuc(d); });
            XoaTatCaChoCmd = new Lenh(XoaTatCaCho);
            LenHangChoCmd = new Lenh(() => DoiThuTuCho(-1));
            XuongHangChoCmd = new Lenh(() => DoiThuTuCho(1));
            HuyMucDangXemCmd = new Lenh(() => { if (_hangChoChon != null) XoaHoacHuyMuc(_hangChoChon); });

            ChenCmd = new Lenh(() => GuiLenh("OHTADXFCHEN "));
            MoTinhChinhCmd = new Lenh(() => { DangMoTinhChinh = !DangMoTinhChinh; if (DangMoTinhChinh) TinhChinhGoiY = ""; });
            DongTinhChinhCmd = new Lenh(() => DangMoTinhChinh = false);
            ChayTinhChinhCmd = new Lenh(XepTinhChinh);
            HoanTacCmd = new Lenh(ChayHoanTac);

            VeLaiCmd = new Lenh(ChayVeLai);
            LuuVaVeLaiCmd = new Lenh(ChayVeLai);
            MoCodeNgoaiCmd = new Lenh(() => { if (Chon?.CoMaPy == true) Mo("notepad.exe", "\"" + Chon.MaPy + "\""); });
            SuaCodeTrongKhungCmd = new Lenh(() => { DangMoCodePy = true; YeuCauFocusCode?.Invoke(); });
            DungLaiTuMauCmd = new Lenh(ChayDungLaiTuMau);

            DocLaiCmd = new Lenh(XepDocLai);
            VietMauCmd = new Lenh(XepVietMau);
            SuaJsonCmd = new Lenh(() => { if (Chon?.ChiTietJson != null) Mo("notepad.exe", "\"" + Chon.ChiTietJson + "\""); });
            ThuMucCmd = new Lenh(() => { if (Chon != null) Mo("explorer.exe", "\"" + Chon.ThuMuc + "\""); });
            XoaCmd = new Lenh(XoaLanThu);
            ThuNhanhCmd = new Lenh(() => MoExe("--thu-nhanh"));
            ToggleCotTraiCmd = new Lenh(() => ThuGonCotTrai = !ThuGonCotTrai);
            ToggleChiTietCmd = new Lenh(() => DangMoChiTiet = !DangMoChiTiet);
            ToggleCodePyCmd = new Lenh(() => DangMoCodePy = !DangMoCodePy);

            HienTai = this;
            NapDs();
        }

        public event Action YeuCauFocusCode;

        public string MauNhan { get; }
        public string Exe { get; }

        public Brush AccentBrush
        {
            get
            {
                try { return new SolidColorBrush((Color)ColorConverter.ConvertFromString(MauNhan)); }
                catch (Exception) { return new SolidColorBrush(Color.FromRgb(0x5B, 0x3F, 0xD1)); }
            }
        }

        public ICommand DanCmd { get; }
        public ICommand ChonTepCmd { get; }
        public ICommand GuiCmd { get; }
        public ICommand HuyNhapCmd { get; }
        public ICommand XoaMucChoCmd { get; }
        public ICommand XoaTatCaChoCmd { get; }
        public ICommand LenHangChoCmd { get; }
        public ICommand XuongHangChoCmd { get; }
        public ICommand HuyMucDangXemCmd { get; }
        public ICommand ChenCmd { get; }
        public ICommand MoTinhChinhCmd { get; }
        public ICommand DongTinhChinhCmd { get; }
        public ICommand ChayTinhChinhCmd { get; }
        public ICommand HoanTacCmd { get; }
        public ICommand VeLaiCmd { get; }
        public ICommand LuuVaVeLaiCmd { get; }
        public ICommand MoCodeNgoaiCmd { get; }
        public ICommand SuaCodeTrongKhungCmd { get; }
        public ICommand DungLaiTuMauCmd { get; }
        public ICommand DocLaiCmd { get; }
        public ICommand VietMauCmd { get; }
        public ICommand SuaJsonCmd { get; }
        public ICommand ThuMucCmd { get; }
        public ICommand XoaCmd { get; }
        public ICommand ThuNhanhCmd { get; }
        public ICommand ToggleCotTraiCmd { get; }
        public ICommand ToggleChiTietCmd { get; }
        public ICommand ToggleCodePyCmd { get; }

        public ObservableCollection<DongHangCho> HangCho { get; } = new ObservableCollection<DongHangCho>();
        public ObservableCollection<DongLanThu> DanhSach { get; } = new ObservableCollection<DongLanThu>();

        private DongHangCho _hangChoChon;
        public DongHangCho HangChoChon
        {
            get => _hangChoChon;
            set
            {
                if (!Dat(ref _hangChoChon, value)) return;
                if (value != null)
                {
                    _dongChon = null;
                    OnChanged(nameof(DongChon));
                }
                CapNhatCheDoXem();
            }
        }

        private DongLanThu _dongChon;
        public DongLanThu DongChon
        {
            get => _dongChon;
            set
            {
                if (!Dat(ref _dongChon, value)) return;
                if (value != null)
                {
                    _hangChoChon = null;
                    OnChanged(nameof(HangChoChon));
                    if (value.LaMoiXong)
                    {
                        value.LaMoiXong = false;
                        _moiXong.Remove(value.L.ThuMuc);
                        CapNhatThongTinHub();
                    }
                }
                DangMoTinhChinh = false;
                NapMaPyVaoEditor();
                CapNhatCheDoXem();
            }
        }

        private LanThu Chon => _dongChon?.L;
        public string DxfDangChon => Chon != null && Chon.CoDxf ? Chon.Dxf : null;

        public bool DangXemHangCho => _hangChoChon != null;
        public bool DangXemKetQua => _hangChoChon == null && _dongChon != null;
        public bool ChuaChonGi => _hangChoChon == null && _dongChon == null;

        public int SoHangCho => HangCho.Count;
        public int SoMucDangCho => _hangChoCore.DemCho;
        public bool CoHangCho => HangCho.Count > 0;
        public bool CoMucDangCho => _hangChoCore.DemCho > 0;
        public string NhanHangChoHeader => "Đang chạy 1/" + HangCho.Count;
        public bool CoTheLenHangCho => _hangChoChon != null && _hangChoChon.DangCho && HangCho.IndexOf(_hangChoChon) > 0 && HangCho[HangCho.IndexOf(_hangChoChon) - 1].DangCho;
        public bool CoTheXuongHangCho => _hangChoChon != null && _hangChoChon.DangCho && HangCho.IndexOf(_hangChoChon) < HangCho.Count - 1;
        public string TieuDeHangChoChon => _hangChoChon == null ? "" : (_hangChoChon.DangChay ? "ĐANG CHẠY AI" : "ĐANG CHỜ (#" + (HangCho.IndexOf(_hangChoChon) + 1) + ")");
        public ImageSource AnhHangChoChon => _hangChoChon?.AnhNho;

        public bool CoChon => Chon != null;
        public bool KhongBanTam => Chon != null && !DangBanThuMuc(Chon.ThuMuc);
        public bool CoDxf => DxfDangChon != null && KhongBanTam;
        public bool CanMau => Chon != null && Chon.CanMau;
        public bool CoHoanTac => Chon != null && Chon.CoHoanTac && KhongBanTam;
        public bool CoMaPy => Chon != null && Chon.CoMaPy;
        public string TenFileMaPy => Chon?.MaPy != null ? "ai\\ho_so\\" + Path.GetFileName(Path.GetDirectoryName(Chon.MaPy)) + "\\" + Path.GetFileName(Chon.MaPy) : "Chưa có file .py riêng";
        public bool LaDaChenChon => _dongChon?.LaDaChen == true;
        public bool CoNhatKyTinhChinh => !string.IsNullOrWhiteSpace(Chon?.NhatKyTinhChinh);
        public string NhatKyTinhChinhChon => Chon?.NhatKyTinhChinh ?? "";

        public string TieuDeChon => Chon == null ? "" : Chon.MoTa;
        public string GioChon => Chon?.Gio ?? "";
        public string ChiTietChon => Chon?.ChiTiet ?? "";
        public ImageSource AnhGoc => Chon?.Anh == null ? null : NapAnh(Chon.Anh, 0);
        public ImageSource AnhVe => Chon?.Xem == null ? null : NapAnh(Chon.Xem, 0);
        public string LoiChon => Chon?.Loi;
        public bool CoLoi => !string.IsNullOrEmpty(Chon?.Loi);
        public string CanhBaoChon => Chon == null ? "" : string.Join("\n", Chon.CanhBao);
        public bool CoCanhBao => Chon != null && Chon.CanhBao.Count > 0;
        public string XacNhanChon => Chon == null ? "" : "Cần xác nhận (AI tự suy — nét VÀNG trong DXF):\n" + string.Join("\n", Chon.CanXacNhan.Select(s => "• " + s));
        public bool CoXacNhan => Chon != null && Chon.CanXacNhan.Count > 0;
        public string GhiChuChon => Chon == null || Chon.GhiChuNguoi.Length == 0 ? "" : Chon.GhiChuNguoi;
        public bool CoGhiChu => GhiChuChon.Length > 0;
        public string MauThuanChon => Chon == null ? "" : string.Join("\n", Chon.MauThuan.Select(s => "Ghi chú khác hình: " + s));
        public bool CoMauThuan => Chon != null && Chon.MauThuan.Count > 0;

        private string _maPyNoiDung = "";
        public string MaPyNoiDung { get => _maPyNoiDung; set => Dat(ref _maPyNoiDung, value ?? ""); }

        private string _bao = "Sẵn sàng — Dán ảnh (Ctrl+V) hoặc kéo thả nhiều tấm vào hàng chờ.";
        public string Bao { get => _bao; private set => Dat(ref _bao, value); }

        private bool _batGhiChu;
        public bool BatGhiChu { get => _batGhiChu; set { if (Dat(ref _batGhiChu, value)) GhiReg("ghi_chu_bo_sung", value ? "1" : "0"); } }

        private bool _tuKiemSauVe;
        public bool TuKiemSauVe { get => _tuKiemSauVe; set { if (Dat(ref _tuKiemSauVe, value)) GhiReg("tu_kiem_sau_ve", value ? "1" : "0"); } }

        private bool _ghimTrenCung = true;
        public bool GhimTrenCung { get => _ghimTrenCung; set { if (Dat(ref _ghimTrenCung, value)) GhiReg("ghim_cua_so", value ? "1" : "0"); } }

        private bool _thuGonCotTrai;
        public bool ThuGonCotTrai { get => _thuGonCotTrai; set { if (Dat(ref _thuGonCotTrai, value)) { GhiReg("thu_gon_cot_trai", value ? "1" : "0"); OnChanged(nameof(ChieuRongCotTrai)); } } }
        public GridLength ChieuRongCotTrai => _thuGonCotTrai ? new GridLength(0) : new GridLength(268);

        private bool _dangMoChiTiet;
        public bool DangMoChiTiet { get => _dangMoChiTiet; set => Dat(ref _dangMoChiTiet, value); }

        private bool _dangMoCodePy;
        public bool DangMoCodePy { get => _dangMoCodePy; set { if (Dat(ref _dangMoCodePy, value)) OnChanged(nameof(KhongMoCodePy)); } }
        public bool KhongMoCodePy => !_dangMoCodePy;

        private bool _dangMoTinhChinh;
        public bool DangMoTinhChinh { get => _dangMoTinhChinh; set => Dat(ref _dangMoTinhChinh, value); }

        private string _tinhChinhGoiY = "";
        public string TinhChinhGoiY { get => _tinhChinhGoiY; set => Dat(ref _tinhChinhGoiY, value ?? ""); }

        // Khung nhap ghi chu inline truoc khi xep vao hang cho
        private bool _dangNhap;
        public bool DangNhap { get => _dangNhap; private set => Dat(ref _dangNhap, value); }

        private string _ghiChuNhap = "";
        public string GhiChuNhap { get => _ghiChuNhap; set => Dat(ref _ghiChuNhap, value ?? ""); }

        private ImageSource _anhCho;
        public ImageSource AnhCho { get => _anhCho; private set => Dat(ref _anhCho, value); }

        private string _tenTepCho = "";
        public string TenTepCho { get => _tenTepCho; private set => Dat(ref _tenTepCho, value); }

        private readonly List<MucHangChoCore> _choComposer = new List<MucHangChoCore>();

        // Dong bo trang thai ve Tab AI Hub
        private bool _cuaSoDangMo;
        public bool CuaSoDangMo
        {
            get => _cuaSoDangMo;
            set { if (Dat(ref _cuaSoDangMo, value)) CapNhatThongTinHub(); }
        }

        public bool DangChayHub => _hangChoCore.DangChay != null;
        public bool CoMoiXongHub => !DangChayHub && _moiXong.Count > 0;
        public string TrangThaiHub
        {
            get
            {
                if (_hangChoCore.DangChay != null)
                    return "Đang chạy 1/" + _hangChoCore.TongSo + (_cuaSoDangMo ? "" : " (chạy ngầm)");
                if (_moiXong.Count > 0)
                    return _moiXong.Count + " tấm mới xong";
                return "Sẵn sàng (" + DanhSach.Count + " lần thử)";
            }
        }

        private void CapNhatThongTinHub()
        {
            OnChanged(nameof(DangChayHub));
            OnChanged(nameof(CoMoiXongHub));
            OnChanged(nameof(TrangThaiHub));
            OnChanged(nameof(SoHangCho));
            OnChanged(nameof(SoMucDangCho));
            OnChanged(nameof(CoHangCho));
            OnChanged(nameof(CoMucDangCho));
            OnChanged(nameof(NhanHangChoHeader));
        }

        private void CapNhatCheDoXem()
        {
            foreach (string p in new[] {
                nameof(DangXemHangCho), nameof(DangXemKetQua), nameof(ChuaChonGi),
                nameof(CoTheLenHangCho), nameof(CoTheXuongHangCho), nameof(TieuDeHangChoChon), nameof(AnhHangChoChon),
                nameof(CoChon), nameof(KhongBanTam), nameof(CoDxf), nameof(TieuDeChon), nameof(GioChon), nameof(ChiTietChon),
                nameof(AnhGoc), nameof(AnhVe), nameof(LoiChon), nameof(CoLoi), nameof(CanhBaoChon), nameof(CoCanhBao),
                nameof(CanMau), nameof(CoHoanTac), nameof(CoMaPy), nameof(TenFileMaPy), nameof(LaDaChenChon),
                nameof(CoNhatKyTinhChinh), nameof(NhatKyTinhChinhChon), nameof(XacNhanChon), nameof(CoXacNhan),
                nameof(GhiChuChon), nameof(CoGhiChu), nameof(MauThuanChon), nameof(CoMauThuan)
            })
                OnChanged(p);
        }

        private bool DangBanThuMuc(string thuMuc)
        {
            if (string.IsNullOrEmpty(thuMuc)) return false;
            if (string.Equals(_thuMucDangVeThuCong, thuMuc, StringComparison.OrdinalIgnoreCase)) return true;
            return _hangChoCore.DangChay != null && string.Equals(_hangChoCore.DangChay.ThuMucLanThu, thuMuc, StringComparison.OrdinalIgnoreCase);
        }

        private void NapMaPyVaoEditor()
        {
            if (Chon != null && Chon.CoMaPy)
            {
                try { _maPyGocDoc = File.ReadAllText(Chon.MaPy, Encoding.UTF8); }
                catch (Exception) { _maPyGocDoc = ""; }
            }
            else _maPyGocDoc = "";
            MaPyNoiDung = _maPyGocDoc;
        }

        // ----- Tiếp nhận ảnh / tệp vào Hàng chờ -----

        public void Dan()
        {
            try
            {
                if (Clipboard.ContainsFileDropList() && Clipboard.GetFileDropList().Count > 0)
                {
                    var files = Clipboard.GetFileDropList().Cast<string>().ToList();
                    NhanNhieu(files);
                    return;
                }
                BitmapSource anh = Clipboard.GetImage();
                if (anh == null) { Bao = "Bộ nhớ tạm không có ảnh — chụp vùng bản vẽ (Win+Shift+S) rồi dán lại."; return; }
                string dir = Path.Combine(Path.GetTempPath(), "OHTA_TOOL", "p2d_queue");
                Directory.CreateDirectory(dir);
                string f = Path.Combine(dir, "dan_" + DateTime.Now.ToString("HHmmss") + "_" + Guid.NewGuid().ToString("N").Substring(0, 6) + ".png");
                using (var fs = File.Create(f))
                {
                    var en = new PngBitmapEncoder();
                    en.Frames.Add(BitmapFrame.Create(anh));
                    en.Save(fs);
                }
                NhanNhieu(new[] { f }, laAnhTam: true);
            }
            catch (Exception ex) { Bao = "Không dán được: " + ex.Message; }
        }

        private void ChonTep()
        {
            var d = new Microsoft.Win32.OpenFileDialog
            {
                Multiselect = true,
                Filter = "Bản vẽ (ảnh, PDF, DXF)|*.png;*.jpg;*.jpeg;*.bmp;*.gif;*.tif;*.tiff;*.pdf;*.dxf|Mọi tệp|*.*"
            };
            if (d.ShowDialog() == true && d.FileNames.Length > 0)
                NhanNhieu(d.FileNames);
        }

        public void Nhan(string f) => NhanNhieu(new[] { f });

        public void NhanNhieu(IEnumerable<string> tepDs, bool laAnhTam = false)
        {
            var hopLe = (tepDs ?? Enumerable.Empty<string>())
                .Where(f => !string.IsNullOrWhiteSpace(f) && File.Exists(f) && DuoiNhan.Contains(Path.GetExtension(f).ToLowerInvariant()))
                .ToList();
            if (hopLe.Count == 0)
            {
                Bao = "Chỉ nhận ảnh, PDF hoặc DXF.";
                return;
            }

            if (BatGhiChu && hopLe.Count == 1)
            {
                string f = hopLe[0];
                _choComposer.Clear();
                _choComposer.Add(new MucHangChoCore
                {
                    Loai = LoaiViecAi.Moi,
                    TepNguon = f,
                    Nhan = laAnhTam ? "Ảnh dán " + DateTime.Now.ToString("HH:mm:ss") : Path.GetFileName(f),
                    LaAnhTam = laAnhTam,
                    TuKiem = TuKiemSauVe,
                });
                GhiChuNhap = "";
                TenTepCho = _choComposer[0].Nhan;
                AnhCho = LaTepAnh(f) ? NapAnh(f, 0) : null;
                DangNhap = true;
                Bao = "Nhập thông tin bổ sung (tuỳ chọn) rồi bấm Thêm vào hàng chờ (Ctrl+Enter).";
                return;
            }

            foreach (string f in hopLe)
            {
                XepVaoHangCho(new MucHangChoCore
                {
                    Loai = LoaiViecAi.Moi,
                    TepNguon = f,
                    Nhan = laAnhTam ? "Ảnh dán " + DateTime.Now.ToString("HH:mm:ss") : Path.GetFileName(f),
                    LaAnhTam = laAnhTam,
                    TuKiem = TuKiemSauVe,
                });
            }
            Bao = hopLe.Count == 1
                ? "Đã xếp '" + (laAnhTam ? "ảnh dán" : Path.GetFileName(hopLe[0])) + "' vào hàng chờ."
                : "Đã xếp " + hopLe.Count + " tấm vào hàng chờ.";
        }

        private void GuiComposer()
        {
            if (!DangNhap) return;
            string gc = (GhiChuNhap ?? "").Trim();
            foreach (MucHangChoCore m in _choComposer)
            {
                m.GhiChu = gc;
                XepVaoHangCho(m);
            }
            _choComposer.Clear();
            DangNhap = false;
            Bao = "Đã thêm vào hàng chờ.";
        }

        private void HuyComposer()
        {
            foreach (MucHangChoCore m in _choComposer)
                if (m.LaAnhTam && !string.IsNullOrEmpty(m.TepNguon))
                    try { File.Delete(m.TepNguon); } catch (IOException) { }
            _choComposer.Clear();
            DangNhap = false;
            Bao = "Đã huỷ — chưa thêm vào hàng chờ.";
        }

        private void XepDocLai()
        {
            if (Chon == null) return;
            XepVaoHangCho(new MucHangChoCore
            {
                Loai = LoaiViecAi.DocLai,
                ThuMucLanThu = Chon.ThuMuc,
                Nhan = "Đọc lại: " + Chon.MoTa,
                GhiChu = Chon.GhiChuNguoi,
            }, Chon.Anh);
            Bao = "Đã xếp 'Đọc lại (AI)' vào hàng chờ.";
        }

        private void XepVietMau()
        {
            if (Chon == null) return;
            XepVaoHangCho(new MucHangChoCore
            {
                Loai = LoaiViecAi.VietMau,
                ThuMucLanThu = Chon.ThuMuc,
                Nhan = "AI viết mẫu: " + Chon.MoTa,
            }, Chon.Anh);
            Bao = "Đã xếp 'AI viết mẫu' vào hàng chờ.";
        }

        private void XepTinhChinh()
        {
            if (Chon == null) return;
            string goiY = (TinhChinhGoiY ?? "").Trim();
            DangMoTinhChinh = false;
            XepVaoHangCho(new MucHangChoCore
            {
                Loai = LoaiViecAi.TinhChinh,
                ThuMucLanThu = Chon.ThuMuc,
                Nhan = "Tinh chỉnh: " + Chon.MoTa,
                GhiChu = goiY,
            }, Chon.Anh ?? Chon.Xem);
            Bao = "Đã xếp 'AI kiểm & tinh chỉnh' vào hàng chờ.";
        }

        private void XepVaoHangCho(MucHangChoCore m, string anhPreview = null)
        {
            _hangChoCore.Them(m);
            string tepAnh = anhPreview ?? (LaTepAnh(m.TepNguon) ? m.TepNguon : null);
            var dong = new DongHangCho(m, tepAnh == null ? null : NapAnh(tepAnh, 64));
            HangCho.Add(dong);
            CapNhatThongTinHub();
            CapNhatCheDoXem();
            ChayKeTiep();
        }

        private void XoaHoacHuyMuc(DongHangCho d)
        {
            if (d == null) return;
            if (d.DangChay)
            {
                _huyDangChay?.Cancel();
                Bao = "Đang huỷ lượt hiện tại…";
                return;
            }
            if (_hangChoCore.XoaCho(d.Id))
            {
                if (d.M.LaAnhTam && !string.IsNullOrEmpty(d.M.TepNguon))
                    try { File.Delete(d.M.TepNguon); } catch (IOException) { }
                bool dangXem = ReferenceEquals(_hangChoChon, d);
                HangCho.Remove(d);
                if (dangXem)
                {
                    if (DanhSach.Count > 0) DongChon = DanhSach[0];
                    else HangChoChon = HangCho.FirstOrDefault();
                }
                CapNhatThongTinHub();
                CapNhatCheDoXem();
                Bao = "Đã xoá khỏi hàng chờ.";
            }
        }

        private void XoaTatCaCho()
        {
            var bo = HangCho.Where(d => d.DangCho).ToList();
            if (bo.Count == 0) return;
            _hangChoCore.XoaTatCaCho();
            foreach (DongHangCho d in bo)
            {
                if (d.M.LaAnhTam && !string.IsNullOrEmpty(d.M.TepNguon))
                    try { File.Delete(d.M.TepNguon); } catch (IOException) { }
                HangCho.Remove(d);
            }
            if (_hangChoChon != null && !HangCho.Contains(_hangChoChon))
            {
                if (DanhSach.Count > 0) DongChon = DanhSach[0];
                else HangChoChon = HangCho.FirstOrDefault();
            }
            CapNhatThongTinHub();
            CapNhatCheDoXem();
            Bao = "Đã xoá các mục đang chờ.";
        }

        private void DoiThuTuCho(int buoc)
        {
            if (_hangChoChon == null || !_hangChoCore.DoiViTri(_hangChoChon.Id, buoc)) return;
            int idx = HangCho.IndexOf(_hangChoChon);
            HangCho.Move(idx, idx + buoc);
            CapNhatCheDoXem();
        }

        // ----- Bộ chạy tuần tự Hàng chờ -----

        private void ChayKeTiep()
        {
            MucHangChoCore ke = _hangChoCore.LayKeTiep();
            if (ke == null) { CapNhatThongTinHub(); return; }

            DongHangCho dong = HangCho.FirstOrDefault(x => x.Id == ke.Id);
            if (dong != null)
            {
                dong.TienDo = "Đang khởi chạy…";
                dong.CapNhatTrangThai();
            }
            CapNhatThongTinHub();
            CapNhatCheDoXem();

            _huyDangChay = new CancellationTokenSource();
            string tepGhiChuTam = null;
            var ts = new List<string>();
            if (ke.Loai == LoaiViecAi.Moi)
            {
                ts.Add("--thu-nhanh-moi");
                ts.Add(ke.TepNguon);
                if (!string.IsNullOrWhiteSpace(ke.GhiChu))
                {
                    tepGhiChuTam = GhiTepGhiChuTam(ke.GhiChu);
                    ts.Add("--ghi-chu-tep"); ts.Add(tepGhiChuTam);
                }
                if (ke.TuKiem || TuKiemSauVe) ts.Add("--tu-kiem");
            }
            else if (ke.Loai == LoaiViecAi.DocLai)
            {
                ts.Add("--thu-nhanh-doc-lai");
                ts.Add(ke.ThuMucLanThu);
                if (!string.IsNullOrWhiteSpace(ke.GhiChu))
                {
                    tepGhiChuTam = GhiTepGhiChuTam(ke.GhiChu);
                    ts.Add("--ghi-chu-tep"); ts.Add(tepGhiChuTam);
                }
            }
            else if (ke.Loai == LoaiViecAi.VietMau)
            {
                ts.Add("--thu-nhanh-viet-mau");
                ts.Add(ke.ThuMucLanThu);
            }
            else if (ke.Loai == LoaiViecAi.TinhChinh)
            {
                ts.Add("--thu-nhanh-tinh-chinh");
                ts.Add(ke.ThuMucLanThu);
                if (!string.IsNullOrWhiteSpace(ke.GhiChu))
                {
                    tepGhiChuTam = GhiTepGhiChuTam(ke.GhiChu);
                    ts.Add("--ghi-chu-tep"); ts.Add(tepGhiChuTam);
                }
            }

            string thuMuc = ke.ThuMucLanThu, loi = null;
            LanThu kq = null;
            Bao = ke.Nhan + "…";

            ChayExe.Chay(Exe, DuongDan.ThamSo(ts.ToArray()), line =>
            {
                var (loai, chu) = DongExe.Doc(line);
                switch (loai)
                {
                    case LoaiDong.TienDo:
                        _ui.BeginInvoke(new Action(() => { if (dong != null) dong.TienDo = chu; Bao = ke.Nhan + ": " + chu; }));
                        break;
                    case LoaiDong.ThuMuc:
                        thuMuc = chu;
                        ke.ThuMucLanThu = chu;
                        break;
                    case LoaiDong.KetQua:
                        kq = LanThu.TuJson(chu).FirstOrDefault();
                        break;
                    case LoaiDong.Loi:
                        loi = chu;
                        break;
                }
            }, _huyDangChay.Token).ContinueWith(t => _ui.BeginInvoke(new Action(() =>
            {
                if (tepGhiChuTam != null) try { File.Delete(tepGhiChuTam); } catch (IOException) { }
                if (ke.LaAnhTam && !string.IsNullOrEmpty(ke.TepNguon)) try { File.Delete(ke.TepNguon); } catch (IOException) { }

                _hangChoCore.HoanThanh(ke.Id);
                if (dong != null) HangCho.Remove(dong);

                string tmXong = kq?.ThuMuc ?? thuMuc;
                bool nenMo = _dongChon == null || (_hangChoChon != null && ReferenceEquals(_hangChoChon, dong))
                             || (!string.IsNullOrEmpty(tmXong) && string.Equals(Chon?.ThuMuc, tmXong, StringComparison.OrdinalIgnoreCase));

                if (!t.IsCanceled && !t.IsFaulted && loi == null && kq != null && !string.IsNullOrEmpty(tmXong) && !nenMo)
                    _moiXong.Add(tmXong);

                if (!t.IsCanceled && !string.IsNullOrEmpty(tmXong))
                    NapDs(nenMo ? tmXong : null, kq);

                if (t.IsCanceled) Bao = "Đã huỷ '" + ke.Nhan + "'.";
                else if (t.IsFaulted) Bao = "Lỗi: " + t.Exception?.GetBaseException().Message;
                else if (loi != null) Bao = loi;
                else if (kq == null) Bao = "OhtaTeams không trả kết quả (chạy build_ohta.ps1).";
                else if (!nenMo) Bao = "Đã xong '" + kq.MoTa + "' (đã đánh dấu Mới xong ở cột trái).";
                else Bao = kq.CoDxf ? "Đã vẽ — bấm Chèn vào bản vẽ rồi chọn điểm đặt góc dưới trái."
                         : "Chưa vẽ được hình — xem lỗi / bấm AI viết mẫu.";

                CapNhatThongTinHub();
                CapNhatCheDoXem();
                ChayKeTiep();
            })));
        }

        // ----- Các thao tác trực tiếp (không qua hàng chờ AI) -----

        private void ChayVeLai()
        {
            if (Chon == null || DangBanThuMuc(Chon.ThuMuc)) return;
            // Nếu người dùng vừa chỉnh code Python trong khung thì lưu trước khi vẽ lại
            if (Chon.CoMaPy && !string.Equals(MaPyNoiDung, _maPyGocDoc, StringComparison.Ordinal))
            {
                try
                {
                    File.WriteAllText(Chon.MaPy, MaPyNoiDung ?? "", new UTF8Encoding(false));
                    _maPyGocDoc = MaPyNoiDung ?? "";
                }
                catch (Exception ex) { Bao = "Không lưu được file .py: " + ex.Message; return; }
            }
            ChayTrucTiep(Chon.ThuMuc, "--thu-nhanh-ve", "Đang chạy code .py & vẽ lại (không gọi AI)…");
        }

        private void ChayDungLaiTuMau()
        {
            if (Chon == null || DangBanThuMuc(Chon.ThuMuc)) return;
            ChayTrucTiep(Chon.ThuMuc, "--thu-nhanh-dung-lai", "Đang dựng lại file .py từ mẫu thư viện…");
        }

        private void ChayHoanTac()
        {
            if (Chon == null || DangBanThuMuc(Chon.ThuMuc)) return;
            ChayTrucTiep(Chon.ThuMuc, "--thu-nhanh-hoan-tac", "Đang hoàn tác về bản code .py trước đó…");
        }

        private void ChayTrucTiep(string tm, string lenh, string bao)
        {
            _thuMucDangVeThuCong = tm;
            CapNhatCheDoXem();
            Bao = bao;
            string loi = null;
            LanThu kq = null;
            ChayExe.Chay(Exe, DuongDan.ThamSo(lenh, tm), line =>
            {
                var (loai, chu) = DongExe.Doc(line);
                if (loai == LoaiDong.TienDo) _ui.BeginInvoke(new Action(() => Bao = chu));
                else if (loai == LoaiDong.KetQua) kq = LanThu.TuJson(chu).FirstOrDefault();
                else if (loai == LoaiDong.Loi) loi = chu;
            }, CancellationToken.None).ContinueWith(t => _ui.BeginInvoke(new Action(() =>
            {
                _thuMucDangVeThuCong = null;
                NapDs(tm, kq);
                if (t.IsFaulted) Bao = "Lỗi: " + t.Exception?.GetBaseException().Message;
                else if (loi != null) Bao = loi;
                else if (kq == null) Bao = "OhtaTeams không trả kết quả.";
                else Bao = kq.CoDxf ? "Đã cập nhật DXF & ảnh xem trước." : "Chưa vẽ được hình — kiểm tra lại code hoặc thông số.";
                CapNhatCheDoXem();
            })));
        }

        /// <summary>Nạp danh sách lần thử (--thu-nhanh-ds), chọn lại thư mục chonLai (null = giữ lần đang chọn).</summary>
        public void NapDs(string chonLai = null, LanThu moi = null)
        {
            if (_dangNapDs && chonLai == null) return;
            _dangNapDs = true;
            string giu = chonLai ?? Chon?.ThuMuc;
            List<LanThu> ds = null;
            string loi = null;
            ChayExe.Chay(Exe, "--thu-nhanh-ds", dong =>
            {
                var (loai, chu) = DongExe.Doc(dong);
                if (loai == LoaiDong.KetQua) ds = LanThu.TuJson(chu);
                else if (loai == LoaiDong.Loi) loi = chu;
            }, CancellationToken.None).ContinueWith(t => _ui.BeginInvoke(new Action(() =>
            {
                _dangNapDs = false;
                if (t.IsFaulted) { Bao = t.Exception?.GetBaseException().Message; return; }
                if (loi != null) { Bao = loi; return; }
                DanhSach.Clear();
                foreach (LanThu l in ds ?? new List<LanThu>())
                {
                    LanThu chon = moi != null && string.Equals(moi.ThuMuc, l.ThuMuc, StringComparison.OrdinalIgnoreCase) ? moi : l;
                    DanhSach.Add(new DongLanThu
                    {
                        L = chon,
                        AnhNho = chon.Anh == null ? null : NapAnh(chon.Anh, 60),
                        LaDaChen = _daChen.Contains(chon.ThuMuc ?? ""),
                        LaMoiXong = _moiXong.Contains(chon.ThuMuc ?? ""),
                    });
                }
                if (_hangChoChon == null)
                {
                    DongLanThu target = DanhSach.FirstOrDefault(d => string.Equals(d.L.ThuMuc, giu, StringComparison.OrdinalIgnoreCase)) ?? DanhSach.FirstOrDefault();
                    _dongChon = target;
                    OnChanged(nameof(DongChon));
                    if (target != null && target.LaMoiXong)
                    {
                        target.LaMoiXong = false;
                        _moiXong.Remove(target.L.ThuMuc);
                    }
                    NapMaPyVaoEditor();
                }
                CapNhatThongTinHub();
                CapNhatCheDoXem();
            })));
        }

        public void DanhDauDaChen(string dxfPath)
        {
            if (string.IsNullOrEmpty(dxfPath)) return;
            DongLanThu muc = DanhSach.FirstOrDefault(d => string.Equals(d.L.Dxf, dxfPath, StringComparison.OrdinalIgnoreCase)) ?? _dongChon;
            if (muc?.L?.ThuMuc == null) return;
            _daChen.Add(muc.L.ThuMuc);
            muc.LaDaChen = true;
            OnChanged(nameof(LaDaChenChon));
            Bao = "Đã chèn " + Path.GetFileName(dxfPath) + " vào bản vẽ.";
        }

        private void XoaLanThu()
        {
            if (Chon == null || DangBanThuMuc(Chon.ThuMuc)) return;
            if (MessageBox.Show("Xoá hẳn lần thử " + Chon.Gio + "? (ảnh, dữ liệu, file .py riêng, DXF)", "Photo to DXF",
                                MessageBoxButton.YesNo, MessageBoxImage.Question) != MessageBoxResult.Yes) return;
            try { Directory.Delete(Chon.ThuMuc, true); }
            catch (Exception ex) { Bao = "Chưa xoá được (DXF đang mở trong CAD?): " + ex.Message; return; }
            _daChen.Remove(Chon.ThuMuc);
            _moiXong.Remove(Chon.ThuMuc);
            Bao = "Đã xoá lần thử.";
            NapDs("");
        }

        public void HuyTatCaKhiThoatCad()
        {
            try { _huyDangChay?.Cancel(); } catch (Exception) { }
        }

        // ----- Tiện ích CAD / OS -----

        private void GuiLenh(string lenh)
        {
            Document doc = CadApplication.DocumentManager.MdiActiveDocument;
            if (doc == null) { Bao = "Chưa mở bản vẽ nào."; return; }
            if (DxfDangChon == null) { Bao = "Lần thử này chưa có DXF."; return; }
            doc.SendStringToExecute("\x03\x03" + lenh, true, false, false);
        }

        private void MoExe(string thamSo)
        {
            try { ChayExe.Mo(Exe, thamSo); }
            catch (Exception ex) { Bao = ex.Message; }
        }

        private void Mo(string exe, string thamSo)
        {
            try { Process.Start(exe, thamSo); }
            catch (Exception ex) { Bao = "Không mở được: " + ex.Message; }
        }

        private static string GhiTepGhiChuTam(string noiDung)
        {
            string dir = Path.Combine(Path.GetTempPath(), "OHTA_TOOL", "p2d_queue");
            Directory.CreateDirectory(dir);
            string tep = Path.Combine(dir, "ghichu_" + Guid.NewGuid().ToString("N").Substring(0, 8) + ".txt");
            File.WriteAllText(tep, noiDung ?? "", new UTF8Encoding(false));
            return tep;
        }

        private static bool LaTepAnh(string f) =>
            !string.IsNullOrEmpty(f) && DuoiAnh.Contains(Path.GetExtension(f).ToLowerInvariant());

        private const string KhoaReg = @"Software\OFT_Lisp\OhtaTool\AI";

        private static string DocReg(string ten)
        {
            try { using (var k = Microsoft.Win32.Registry.CurrentUser.OpenSubKey(KhoaReg)) return k?.GetValue(ten) as string; }
            catch (Exception) { return null; }
        }

        private static void GhiReg(string ten, string gt)
        {
            try { using (var k = Microsoft.Win32.Registry.CurrentUser.CreateSubKey(KhoaReg)) k?.SetValue(ten, gt ?? ""); }
            catch (Exception) { }
        }

        /// <summary>Ảnh nạp hẳn vào bộ nhớ (OnLoad) để không khoá tệp — xoá / vẽ lại được.</summary>
        private static ImageSource NapAnh(string f, int cao)
        {
            if (!File.Exists(f)) return null;
            try
            {
                var b = new BitmapImage();
                b.BeginInit();
                b.CacheOption = BitmapCacheOption.OnLoad;
                b.CreateOptions = BitmapCreateOptions.IgnoreImageCache;
                if (cao > 0) b.DecodePixelHeight = cao;
                b.UriSource = new Uri(f);
                b.EndInit();
                b.Freeze();
                return b;
            }
            catch (Exception) { return null; }
        }

        public event PropertyChangedEventHandler PropertyChanged;
        private void OnChanged([CallerMemberName] string p = null) => PropertyChanged?.Invoke(this, new PropertyChangedEventArgs(p));
        private bool Dat<T>(ref T f, T v, [CallerMemberName] string p = null)
        {
            if (EqualityComparer<T>.Default.Equals(f, v)) return false;
            f = v;
            OnChanged(p);
            return true;
        }
    }
}
