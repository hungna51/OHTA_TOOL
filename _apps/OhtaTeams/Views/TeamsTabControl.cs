using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.IO;
using System.Linq;
using System.Threading;
using System.Threading.Tasks;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Input;
using System.Windows.Media;
using TeamsTool.Core;
using TeamsTool.Services;

namespace TeamsTool.Views
{
    /// <summary>
    /// Tab Teams: header màu tab + nút ⚙ (cùng kiểu tab AI / Guro). Hai màn hình:
    /// chưa đăng nhập = chỉ nút Đăng nhập giữa palette; đã đăng nhập = Nhóm → Kênh → Tab (Lists) → Đơn → Chi tiết.
    /// Chỉ xem. Dựng bằng code (không XAML) cho gọn.
    /// </summary>
    public sealed class TeamsTabControl : UserControl
    {
        private readonly Brush _mau;

        // Header
        private readonly TextBlock _tenToiHeader = new TextBlock { Foreground = Brushes.White, FontSize = 11.5, VerticalAlignment = VerticalAlignment.Center,
                                                                   TextTrimming = TextTrimming.CharacterEllipsis, MaxWidth = 150 };
        private readonly Border _userBadge = new Border
        {
            Background = KieuTeams.Mau("#1EFFFFFF"), CornerRadius = new CornerRadius(12), Padding = new Thickness(8, 3, 9, 3),
            Margin = new Thickness(0, 0, 6, 0), VerticalAlignment = VerticalAlignment.Center, Visibility = Visibility.Collapsed,
        };
        private readonly StackPanel _khuDuongDanHeader = new StackPanel { Orientation = Orientation.Horizontal, VerticalAlignment = VerticalAlignment.Center };
        private readonly Button _nutTongAi;
        private readonly TextBlock _nutTongAiText = new TextBlock { Text = "Tổng quan AI", FontSize = 11.5, Foreground = Brushes.White, VerticalAlignment = VerticalAlignment.Center };
        private readonly Button _nutKhungAi;

        // Màn hình đăng nhập
        private readonly StackPanel _manDangNhap = new StackPanel { VerticalAlignment = VerticalAlignment.Center, HorizontalAlignment = HorizontalAlignment.Center,
                                                                    Margin = new Thickness(16), MaxWidth = 420 };
        private readonly TextBlock _hdDangNhap = new TextBlock { TextWrapping = TextWrapping.Wrap, TextAlignment = TextAlignment.Center, Foreground = KieuTeams.ChuPhu, Margin = new Thickness(0, 0, 0, 14) };
        private readonly Button _nutDangNhap;
        private readonly StackPanel _khuMa = new StackPanel { Visibility = Visibility.Collapsed, HorizontalAlignment = HorizontalAlignment.Center, Margin = new Thickness(0, 8, 0, 0) };
        private readonly TextBox _ma = new TextBox { IsReadOnly = true, FontSize = 24, FontWeight = FontWeights.Bold, BorderThickness = new Thickness(0),
                                                     Background = Brushes.Transparent, HorizontalContentAlignment = HorizontalAlignment.Center };
        private readonly TextBlock _trangThaiDN = new TextBlock { TextWrapping = TextWrapping.Wrap, TextAlignment = TextAlignment.Center, Foreground = KieuTeams.ChuPhu, Margin = new Thickness(0, 10, 0, 0) };

        // Màn hình chính + Footer
        private readonly ContentControl _khungChinh = new ContentControl { HorizontalContentAlignment = HorizontalAlignment.Stretch, VerticalContentAlignment = VerticalAlignment.Stretch };
        private readonly ScrollViewer _cuon = new ScrollViewer { VerticalScrollBarVisibility = ScrollBarVisibility.Auto, HorizontalScrollBarVisibility = ScrollBarVisibility.Disabled };
        private readonly StackPanel _noiDung = new StackPanel { Margin = new Thickness(12) };
        private ScrollViewer _cuonBangDoc;
        private ScrollViewer _cuonBangNgang;
        private readonly TextBlock _trangThai = new TextBlock { TextWrapping = TextWrapping.NoWrap, TextTrimming = TextTrimming.CharacterEllipsis, Foreground = KieuTeams.ChuPhu, FontSize = 11.5, VerticalAlignment = VerticalAlignment.Center };
        private readonly TextBlock _trangThaiFooter = new TextBlock { Foreground = KieuTeams.ChuPhu, FontSize = 11.5, VerticalAlignment = VerticalAlignment.Center, TextTrimming = TextTrimming.CharacterEllipsis };
        private readonly System.Windows.Shapes.Ellipse _chamTrangThai = new System.Windows.Shapes.Ellipse { Width = 8, Height = 8, Fill = KieuTeams.Mau("#12B76A"), Margin = new Thickness(0, 0, 7, 0), VerticalAlignment = VerticalAlignment.Center };
        private readonly TextBlock _nhanThuMucGoc = new TextBlock { FontSize = 11, Foreground = KieuTeams.ChuPhu, Cursor = Cursors.Hand, VerticalAlignment = VerticalAlignment.Center, TextTrimming = TextTrimming.CharacterEllipsis, MaxWidth = 420 };

        private readonly CheckBox _caDaXong = new CheckBox { Content = "Xem cả đơn xong", VerticalAlignment = VerticalAlignment.Center, Margin = new Thickness(8, 0, 0, 0), Foreground = KieuTeams.ChuChinh };
        private readonly CheckBox _cuaToi = new CheckBox { Content = "Chỉ đơn của tôi", VerticalAlignment = VerticalAlignment.Center, Margin = new Thickness(8, 0, 0, 0), Foreground = KieuTeams.ChuChinh };
        private readonly CheckBox _tuLamMoiCheck = new CheckBox
        {
            Content = "Tự cập nhật", VerticalAlignment = VerticalAlignment.Center, Margin = new Thickness(0, 0, 10, 0),
            Foreground = KieuTeams.ChuChinh, ToolTip = "Tự động kiểm tra thay đổi ở nền và khi quay lại cửa sổ từ Teams",
        };
        private bool _dongBoTuLamMoi;
        private readonly System.Windows.Threading.DispatcherTimer _henLamMoi = new System.Windows.Threading.DispatcherTimer();
        private DateTime _lanDongBoCuoi = DateTime.MinValue;
        private DateTime _lanTaiDanhSachCuoi = DateTime.MinValue;
        private bool _choVeLai, _epVeLai;
        private Window _cuaSoGoc;
        private EventHandler _onCuaSoActivated;
        private readonly TextBox _tim = new TextBox { Width = 210, BorderThickness = new Thickness(0), Background = Brushes.Transparent, VerticalAlignment = VerticalAlignment.Center, VerticalContentAlignment = VerticalAlignment.Center,
                                                     Padding = new Thickness(2, 3, 2, 3), ToolTip = "Tìm đơn: số đơn, tên, ghi chú… (mọi cột, không dấu). Đang tìm thì tìm cả đơn đã xong." };
        private Border _timKhungTam;
        private Border _timKhung => _timKhungTam ?? (_timKhungTam = TaoKhungTim());
        private Border TaoKhungTim()
        {
            var goiY = new TextBlock { Text = "Tìm mã, tên, ghi chú…", Foreground = KieuTeams.Mau("#9AA5B1"), FontSize = 11.5, IsHitTestVisible = false, VerticalAlignment = VerticalAlignment.Center, Margin = new Thickness(3, 0, 0, 0) };
            var xoa = new TextBlock { Text = "✕", Foreground = KieuTeams.Mau("#7B8794"), FontSize = 11, Cursor = Cursors.Hand, VerticalAlignment = VerticalAlignment.Center, Margin = new Thickness(4, 0, 2, 0), ToolTip = "Xoá ô tìm (Esc)", Visibility = Visibility.Collapsed };
            xoa.MouseLeftButtonUp += (s, e) => { _tim.Clear(); _tim.Focus(); };
            _tim.TextChanged += (s, e) =>
            {
                bool trong = string.IsNullOrEmpty(_tim.Text);
                goiY.Visibility = trong ? Visibility.Visible : Visibility.Collapsed;
                xoa.Visibility = trong ? Visibility.Collapsed : Visibility.Visible;
            };
            var oGrid = new Grid();
            oGrid.Children.Add(goiY);
            oGrid.Children.Add(_tim);

            var k = new DockPanel { VerticalAlignment = VerticalAlignment.Center };
            UIElement icSearch = KieuTeams.Icon(Ic.Search, KieuTeams.Mau("#7B8794"), 13.5, 1.8);
            if (icSearch is FrameworkElement fe) fe.Margin = new Thickness(2, 0, 5, 0);
            DockPanel.SetDock(icSearch, Dock.Left);
            DockPanel.SetDock(xoa, Dock.Right);
            k.Children.Add(icSearch);
            k.Children.Add(xoa);
            k.Children.Add(oGrid);
            return new Border
            {
                Background = Brushes.White, BorderBrush = KieuTeams.VienDam, BorderThickness = new Thickness(1),
                CornerRadius = new CornerRadius(6), Padding = new Thickness(6, 2, 6, 2), Margin = new Thickness(0, 0, 8, 0),
                VerticalAlignment = VerticalAlignment.Center, Child = k,
            };
        }
        private readonly System.Windows.Threading.DispatcherTimer _henTim = new System.Windows.Threading.DispatcherTimer { Interval = TimeSpan.FromMilliseconds(300) }; // gõ xong mới lọc
        private readonly ComboBox _nhanVien = new ComboBox { MinWidth = 155, Margin = new Thickness(0, 0, 4, 0), Padding = new Thickness(6, 4, 6, 4), VerticalAlignment = VerticalAlignment.Center, ToolTip = "Chỉ hiện đơn có nhân viên này ở cột người bất kỳ" };
        private const string MoiNhanVien = "(Mọi nhân viên)";
        private string _locNhanh = BangDon.LocTatCa; // lọc nhanh theo nhóm trạng thái trên danh sách
        private List<KeyValuePair<string, string>> _danhBa = new List<KeyValuePair<string, string>>(); // LookupId → tên, xếp theo tên

        /// <summary>Tab Lists đang mở: nhómId, tên nhóm, kênhId, tên kênh, tên tab, siteId, listId, URL list.</summary>
        private string[] _tab;
        private TabTeams _tabDon;
        private List<DonTeams> _don = new List<DonTeams>();
        private List<CotList> _cots = new List<CotList>(); // cột của danh sách đang mở (form sửa)
        private string _toiTen;
        private CancellationTokenSource _huyDangNhap;
        private bool _ban;

        public TeamsTabControl(string tieuDe, string moTa, string mauNhan)
        {
            try { _mau = (Brush)new BrushConverter().ConvertFromString(mauNhan); }
            catch { _mau = KieuTeams.Mau("#3F46B5"); }
            Background = KieuTeams.Nen;
            FontFamily = KieuTeams.Font;
            FontSize = 12;

            // Header
            var logo = new Border
            {
                Background = Brushes.White, CornerRadius = new CornerRadius(6), Width = 30, Height = 30, Margin = new Thickness(0, 0, 10, 0),
                Child = new TextBlock { Text = "OT", Foreground = _mau, FontWeight = FontWeights.Bold, FontSize = 12, HorizontalAlignment = HorizontalAlignment.Center, VerticalAlignment = VerticalAlignment.Center },
            };
            var tieuDeHang = new StackPanel { Orientation = Orientation.Horizontal, VerticalAlignment = VerticalAlignment.Center };
            tieuDeHang.Children.Add(new TextBlock { Text = tieuDe, Foreground = Brushes.White, FontSize = 14, FontWeight = FontWeights.SemiBold, VerticalAlignment = VerticalAlignment.Center, Margin = new Thickness(0, 0, 10, 0) });
            tieuDeHang.Children.Add(_khuDuongDanHeader);
            var tieuDeKhoi = new StackPanel { Orientation = Orientation.Horizontal, VerticalAlignment = VerticalAlignment.Center };
            tieuDeKhoi.Children.Add(logo);
            tieuDeKhoi.Children.Add(tieuDeHang);

            var header = new DockPanel { LastChildFill = true };
            var phaiHd = new StackPanel { Orientation = Orientation.Horizontal, VerticalAlignment = VerticalAlignment.Center };

            var thuNhanh = KieuTeams.NutHeader("Thử nhanh", Ic.Lab, (s, e) => new ThuNhanhWindow(_mau) { Owner = Window.GetWindow(this) }.Show(),
                "Dán / kéo ảnh bản vẽ → AI đọc → vẽ DXF ngay; sửa thông số / mã mẫu rồi vẽ lại; AI viết mẫu mới");
            _nutTongAi = KieuTeams.NutHeader(null, Ic.Sparkle, (s, e) => MoTongPhongAi(),
                "Các đơn đang ở phòng 1 / 2 / 3, hàng chờ, AI đang làm gì — làm nhiều đơn cùng lúc");
            ((StackPanel)_nutTongAi.Content).Children.Add(_nutTongAiText);

            _nutKhungAi = KieuTeams.NutHeader("Khung AI", Ic.Sidebar, (s, e) => { _moKhungAi = !_moKhungAi; CapNhatAi(); },
                "Mở / ẩn khung Phòng AI bên phải màn hình");

            var spUser = new StackPanel { Orientation = Orientation.Horizontal, VerticalAlignment = VerticalAlignment.Center };
            UIElement icUser = KieuTeams.Icon(Ic.User, Brushes.White, 13, 1.8);
            if (icUser is FrameworkElement feu) feu.Margin = new Thickness(0, 0, 5, 0);
            spUser.Children.Add(icUser);
            spUser.Children.Add(_tenToiHeader);
            _userBadge.Child = spUser;

            var gear = KieuTeams.NutCaiDat(_mau, (s, e) => MoCaiDat());

            phaiHd.Children.Add(thuNhanh);
            phaiHd.Children.Add(_nutTongAi);
            phaiHd.Children.Add(_nutKhungAi);
            phaiHd.Children.Add(_userBadge);
            phaiHd.Children.Add(gear);
            DockPanel.SetDock(phaiHd, Dock.Right);
            header.Children.Add(phaiHd);
            header.Children.Add(tieuDeKhoi);

            // Màn hình đăng nhập (dạng thẻ giữa màn hình)
            _nutDangNhap = KieuTeams.NutIcon("Đăng nhập Microsoft 365", Ic.User, _mau, (s, e) => DangNhap());
            _nutDangNhap.FontSize = 13.5;
            _nutDangNhap.Padding = new Thickness(20, 10, 20, 10);
            _nutDangNhap.HorizontalAlignment = HorizontalAlignment.Center;
            _khuMa.Children.Add(new TextBlock { Text = "Mã đăng nhập (đã chép sẵn — dán vào trang Microsoft):", TextWrapping = TextWrapping.Wrap, TextAlignment = TextAlignment.Center, Foreground = KieuTeams.ChuChinh });
            _khuMa.Children.Add(_ma);
            var huy = KieuTeams.NutIcon("Huỷ", Ic.Close, _mau, (s, e) => _huyDangNhap?.Cancel(), chinh: false);
            huy.HorizontalAlignment = HorizontalAlignment.Center;
            _khuMa.Children.Add(huy);
            var loginCardContent = new StackPanel();
            var loginIcon = new Border
            {
                Width = 44, Height = 44, CornerRadius = new CornerRadius(22), Background = KieuTeams.Mau("#EEF2FF"),
                HorizontalAlignment = HorizontalAlignment.Center, Margin = new Thickness(0, 0, 0, 12),
                Child = KieuTeams.Icon(Ic.Chat, _mau, 22, 1.8),
            };
            loginCardContent.Children.Add(loginIcon);
            loginCardContent.Children.Add(new TextBlock { Text = "Kết nối Microsoft 365", FontSize = 16, FontWeight = FontWeights.SemiBold, Foreground = KieuTeams.ChuChinh, TextAlignment = TextAlignment.Center, Margin = new Thickness(0, 0, 0, 6) });
            loginCardContent.Children.Add(_hdDangNhap);
            loginCardContent.Children.Add(_nutDangNhap);
            loginCardContent.Children.Add(_khuMa);
            loginCardContent.Children.Add(_trangThaiDN);
            var loginCard = KieuTeams.The(loginCardContent);
            loginCard.Padding = new Thickness(24);
            _manDangNhap.Children.Add(loginCard);

            // Màn hình chính
            _caDaXong.Click += (s, e) => VeDon();
            _cuaToi.Click += (s, e) => VeDon();
            _tuLamMoiCheck.Click += (s, e) =>
            {
                if (_dongBoTuLamMoi) return;
                CaiDatTeams.TuLamMoi = _tuLamMoiCheck.IsChecked == true;
                CapNhatHenLamMoi();
                if (CaiDatTeams.TuLamMoi) TuDongCapNhat();
            };
            _nhanVien.SelectionChanged += (s, e) => { if (_oDanhSach) VeDon(); };
            _tim.TextChanged += (s, e) => { _henTim.Stop(); _henTim.Start(); };
            _tim.KeyDown += (s, e) => { if (e.Key == Key.Escape) _tim.Clear(); };
            _henChuyen.Tick += (s, e) => QuetChuyenTiep();
            _henChuyen.Start();
            _henLamMoi.Tick += (s, e) => TuDongCapNhat();
            _onCuaSoActivated = (s, e) =>
            {
                if (CaiDatTeams.TuLamMoi && GraphTeams.DaCoDangNhap && _tab != null && (DateTime.Now - _lanDongBoCuoi).TotalSeconds >= 8)
                    TuDongCapNhat();
            };
            _henTim.Tick += (s, e) =>
            {
                _henTim.Stop();
                if (!_oDanhSach) return;
                int caret = _tim.CaretIndex;
                VeDon();
                _tim.Focus(); // vẽ lại gỡ ô tìm khỏi cây giao diện → trả lại con trỏ để gõ tiếp
                _tim.CaretIndex = caret;
            };
            _cuon.Content = _noiDung;
            _khungChinh.Content = _cuon;

            // Cột trái: đăng nhập / danh sách / chi tiết; cột phải: phòng AI (kéo vạch giữa để đổi rộng)
            var than = new Grid();
            than.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star), MinWidth = 340 });
            than.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });
            than.ColumnDefinitions.Add(_cotAi);
            var chia = new GridSplitter { Width = 5, HorizontalAlignment = HorizontalAlignment.Stretch, Background = KieuTeams.Mau("#E2E8F0"),
                                          ResizeBehavior = GridResizeBehavior.PreviousAndNext, ToolTip = "Kéo để đổi rộng phòng AI" };
            _chiaAi = chia;
            Grid.SetColumn(chia, 1);
            Grid.SetColumn(_khungAi, 2);
            than.Children.Add(_manDangNhap);
            than.Children.Add(_khungChinh);
            than.Children.Add(chia);
            than.Children.Add(_khungAi);

            // Footer trạng thái cố định đáy cửa sổ
            _nhanThuMucGoc.MouseLeftButtonUp += (s, e) =>
            {
                string gocTm = CaiDatTeams.ThuMucGoc;
                if (!string.IsNullOrWhiteSpace(gocTm) && Directory.Exists(gocTm)) MoNgoai(gocTm);
                else MoCaiDat();
            };
            var footerDock = new DockPanel();
            DockPanel.SetDock(_nhanThuMucGoc, Dock.Right);
            footerDock.Children.Add(_nhanThuMucGoc);
            var ttHang = new StackPanel { Orientation = Orientation.Horizontal, VerticalAlignment = VerticalAlignment.Center };
            ttHang.Children.Add(_chamTrangThai);
            ttHang.Children.Add(_trangThaiFooter);
            footerDock.Children.Add(ttHang);
            var footer = new Border
            {
                Background = Brushes.White, BorderBrush = KieuTeams.Vien, BorderThickness = new Thickness(0, 1, 0, 0),
                Padding = new Thickness(12, 5, 12, 5), Child = footerDock,
            };

            var goc = new Grid();
            goc.RowDefinitions.Add(new RowDefinition { Height = GridLength.Auto });
            goc.RowDefinitions.Add(new RowDefinition { Height = new GridLength(1, GridUnitType.Star) });
            goc.RowDefinitions.Add(new RowDefinition { Height = GridLength.Auto });
            var hdBorder = new Border { Background = _mau, Padding = new Thickness(12, 8, 12, 8), Child = header };
            Grid.SetRow(than, 1);
            Grid.SetRow(footer, 2);
            goc.Children.Add(hdBorder);
            goc.Children.Add(than);
            goc.Children.Add(footer);
            Content = goc;

            Action onHangThayDoi = () => Dispatcher.BeginInvoke(new Action(CapNhatDemAi));
            Loaded += (s, e) =>
            {
                HangAi.ThayDoi += onHangThayDoi;
                CapNhatDemAi();
                Window w = Window.GetWindow(this);
                if (w != null && !ReferenceEquals(w, _cuaSoGoc))
                {
                    if (_cuaSoGoc != null) _cuaSoGoc.Activated -= _onCuaSoActivated;
                    _cuaSoGoc = w;
                    _cuaSoGoc.Activated += _onCuaSoActivated;
                }
                CapNhatHenLamMoi();
            };
            Unloaded += (s, e) =>
            {
                HangAi.ThayDoi -= onHangThayDoi;
                _henLamMoi.Stop();
                if (_cuaSoGoc != null) { _cuaSoGoc.Activated -= _onCuaSoActivated; _cuaSoGoc = null; }
            };

            CapNhatHenLamMoi();
            CapNhatFooterThuMuc();
            CapNhatHeaderDuongDan();
            CapNhatMan();
            if (GraphTeams.DaCoDangNhap) Chay(SauDangNhap); // còn phiên cũ: vào thẳng tab đã chọn, tự tải đơn một lần
        }

        private void CapNhatHenLamMoi()
        {
            _dongBoTuLamMoi = true;
            _tuLamMoiCheck.IsChecked = CaiDatTeams.TuLamMoi;
            _dongBoTuLamMoi = false;
            _henLamMoi.Interval = TimeSpan.FromSeconds(CaiDatTeams.ChuKyLamMoiGiay);
            if (CaiDatTeams.TuLamMoi && GraphTeams.DaCoDangNhap) _henLamMoi.Start();
            else _henLamMoi.Stop();
        }

        private void TuDongCapNhat()
        {
            if (!CaiDatTeams.TuLamMoi || !GraphTeams.DaCoDangNhap || _tab == null || _ban || _dangCapNhat) return;
            if (_oDanhSach) CapNhatNen(_tab[5], _tab[6], null, imLang: true);
            else if (_chiTietDon != null && _chiTietDangSua == null) CapNhatChiTietNen(imLang: true);
        }

        private void CapNhatDemAi()
        {
            int n = Enumerable.Range(1, 3).Sum(p => HangAi.Hang(p).Count);
            _nutTongAiText.Text = n > 0 ? "Tổng quan AI (" + n + ")" : "Tổng quan AI";
        }

        private void CapNhatFooterThuMuc()
        {
            string gocTm = CaiDatTeams.ThuMucGoc;
            if (string.IsNullOrWhiteSpace(gocTm))
            {
                _nhanThuMucGoc.Text = "Chưa đặt Thư mục đơn (bấm để cài đặt)";
                _nhanThuMucGoc.Foreground = KieuTeams.Mau("#B42318");
                _nhanThuMucGoc.ToolTip = "Mở Cài đặt Teams để chọn Thư mục đơn";
            }
            else
            {
                _nhanThuMucGoc.Text = "Thư mục đơn: " + gocTm;
                _nhanThuMucGoc.Foreground = KieuTeams.ChuPhu;
                _nhanThuMucGoc.ToolTip = "Bấm để mở thư mục: " + gocTm;
            }
        }

        private void CapNhatHeaderDuongDan()
        {
            _khuDuongDanHeader.Children.Clear();
            if (_tab == null) return;
            string nhomId = _tab[0], nhomTen = _tab[1], kenhId = _tab[2], kenhTen = _tab[3], tabTen = _tab[4];
            var nut = KieuTeams.NutHeader(nhomTen + "  ›  " + kenhTen + "  ›  " + tabTen, Ic.Folder,
                (s, e) => Chay(() => HienTabKenh(nhomId, nhomTen, kenhId, kenhTen)),
                "Bấm để chuyển sang tab Lists / kênh / nhóm khác");
            nut.Background = KieuTeams.Mau("#1EFFFFFF");
            nut.Margin = new Thickness(0);
            _khuDuongDanHeader.Children.Add(nut);
        }

        /// <summary>PaletteSet chuyển lăn chuột vào đây (DllTabLoader.CuonHo).</summary>
        public void ScrollByMouseWheel(int wheelDelta)
        {
            ScrollViewer sv = _oDanhSach && _cuonBangDoc != null ? _cuonBangDoc : _cuon;
            sv.ScrollToVerticalOffset(sv.VerticalOffset - wheelDelta / 3.0);
        }

        private void BaoTrangThai(string s)
        {
            string msg = s ?? "";
            _trangThai.Text = _trangThaiFooter.Text = _trangThaiDN.Text = msg;
            _trangThaiFooter.ToolTip = msg.Length > 0 ? msg : null;
            bool loi = msg.StartsWith("Lỗi", StringComparison.OrdinalIgnoreCase)
                    || msg.StartsWith("Không ", StringComparison.OrdinalIgnoreCase)
                    || msg.StartsWith("Chưa ", StringComparison.OrdinalIgnoreCase);
            _chamTrangThai.Fill = KieuTeams.Mau(loi ? "#D92D20" : msg.Length == 0 ? "#9AA5B1" : "#12B76A");
            _trangThaiFooter.Foreground = loi ? KieuTeams.Mau("#B42318") : KieuTeams.ChuPhu;
        }

        // ---------- Phòng AI (khung bên phải) ----------

        private readonly ColumnDefinition _cotAi = new ColumnDefinition { Width = new GridLength(0), MinWidth = 0 };
        private readonly Border _khungAi = new Border { Padding = new Thickness(12, 10, 12, 10), Background = KieuTeams.Nen, BorderBrush = KieuTeams.Vien, BorderThickness = new Thickness(1, 0, 0, 0) };
        private GridSplitter _chiaAi;
        private DonTeams _aiDon;  // đơn đang mở trong phòng AI (null = chưa chọn)
        private bool _moKhungAi;  // mặc định ẩn để nhường chiều ngang cho bảng & chi tiết đơn; bật khi mở đơn hoặc bấm nút Khung AI
        private double _rongAi = 520;

        /// <summary>Chuột phải vào đơn → mở đơn đó trong khung AI bên phải.</summary>
        private readonly Dictionary<string, AiPhongControl> _khungDangChay = new Dictionary<string, AiPhongControl>(); // id đơn → khung (giữ khi đơn còn chạy)

        private void MoPhongAi(DonTeams d)
        {
            _aiDon = d;
            _moKhungAi = true;
            // Đơn đang chạy dở (đã chuyển sang đơn khác rồi quay lại): dùng lại khung cũ để còn thấy tiến độ
            if (!_khungDangChay.TryGetValue(d.Id, out AiPhongControl k) || !AiPhongControl.DangChayDon(d.Id))
                k = _khungDangChay[d.Id] = new AiPhongControl(d, _tab[7], _tab[6], _mau, () => { _aiDon = null; _moKhungAi = false; _khungAi.Child = null; CapNhatAi(); },
                                                              chu => GuiLenChuoiDon(d.Id, chu));
            foreach (string id in _khungDangChay.Keys.Where(x => x != d.Id && !AiPhongControl.DangChayDon(x)).ToList()) _khungDangChay.Remove(id);
            _khungAi.Child = k;
            CapNhatAi();
        }

        private PhongAiWindow _tongPhongAi;

        /// <summary>Mở (hoặc đưa lên trước) màn hình tổng 🤖 Phòng AI.</summary>
        private void MoTongPhongAi()
        {
            if (_tongPhongAi != null) { _tongPhongAi.Activate(); return; }
            _tongPhongAi = new PhongAiWindow(_mau, () => _don, MoPhongAi) { Owner = Window.GetWindow(this) };
            _tongPhongAi.Closed += (s, e) => _tongPhongAi = null;
            _tongPhongAi.Show();
        }

        /// <summary>
        /// ➕ Đưa đơn vào hàng phòng 1 (tải tệp → đọc) mà không cần mở khung từng đơn — phòng 1 đọc lần lượt, đọc xong đơn sang phòng 2 chờ người
        /// và phòng 1 lấy đơn kế. Khung AI của đơn giữ trong _khungDangChay tới khi việc xong.
        /// </summary>
        private void DuaVaoPhongAi(IEnumerable<DonTeams> ds)
        {
            int so = 0;
            foreach (DonTeams d in ds)
            {
                if (AiPhongControl.DangChayDon(d.Id)) continue; // đã có việc trong hàng / đang chạy
                if (!_khungDangChay.TryGetValue(d.Id, out AiPhongControl k))
                    k = _khungDangChay[d.Id] = new AiPhongControl(d, _tab[7], _tab[6], _mau, () => { _aiDon = null; _khungAi.Child = null; CapNhatAi(); },
                                                                  chu => GuiLenChuoiDon(d.Id, chu));
                k.DuaVaoPhong1();
                if (AiPhongControl.DangChayDon(d.Id)) so++;
            }
            BaoTrangThai(so > 0 ? "Đã đưa " + so + " đơn vào hàng phòng 1 — xem 🤖 Phòng AI." : "Không đơn nào được đưa vào (đã có việc trong hàng, hoặc chưa đồng ý gửi bản vẽ cho AI).");
            if (so > 0) MoTongPhongAi();
        }

        private bool _dangTaoMt;

        /// <summary>
        /// Tạo môi trường AI cho một hoặc nhiều đơn (tạo thư mục đơn + ai\goc, ai\ho_so, ai\ban_ve, tải tệp đính kèm + chat,
        /// gộp &lt;Title&gt;-番号.PDF, ghi tiep_nhan.json; không gọi AI, không tự mở Explorer).
        /// </summary>
        private async void TaoMoiTruongAi(List<DonTeams> ds)
        {
            if (ds == null || ds.Count == 0 || _tab == null) return;
            if (_dangTaoMt) { BaoTrangThai("Đang tạo môi trường AI cho đợt trước — chờ xong rồi chạy tiếp."); return; }
            if (string.IsNullOrWhiteSpace(CaiDatTeams.ThuMucGoc))
            {
                MessageBox.Show("Đặt Thư mục đơn ở ⚙ trước (thư mục AI được tạo trong thư mục của đơn).",
                                "Tạo môi trường AI", MessageBoxButton.OK, MessageBoxImage.Information);
                return;
            }
            _dangTaoMt = true;
            string listUrl = _tab[7], listId = _tab[6];
            int xong = 0;
            string tmCuoi = "", bangoCuoi = "";
            int soTepCuoi = 0;
            var boQua = new List<string>();
            var loi = new List<string>();
            try
            {
                foreach (DonTeams d in ds)
                {
                    if (AiPhongControl.DangChayDon(d.Id))
                    {
                        boQua.Add(d.Title + " (đang chạy trong phòng AI)");
                        continue;
                    }
                    string tm = PhongTiepNhan.ThuMucDon(CaiDatTeams.ThuMucGoc, d.Title);
                    if (tm == null)
                    {
                        loi.Add(d.Title + " (tên đơn quá ngắn)");
                        continue;
                    }
                    try
                    {
                        BaoTrangThai("Đang tạo môi trường AI cho " + d.Title + "…");
                        TiepNhan tn = await AiDon.TaoMoiTruongAi(d, listUrl, listId, tm, s => Dispatcher.Invoke(() => BaoTrangThai(d.Title + ": " + s)), CancellationToken.None);
                        if (_khungDangChay.TryGetValue(d.Id, out AiPhongControl k)) k.LamMoi();
                        xong++;
                        tmCuoi = tm;
                        soTepCuoi = tn.Tep.Count;
                        bangoCuoi = tn.BanNhapBango.Length > 0 ? PhongTiepNhan.TenBango(d.Title) + " (" + tn.BanNhapBango + ")" : "";
                    }
                    catch (Exception ex)
                    {
                        loi.Add(d.Title + " (" + ex.Message + ")");
                    }
                }
            }
            finally { _dangTaoMt = false; }

            if (ds.Count == 1 && xong == 1)
                BaoTrangThai("Đã tạo môi trường AI cho " + ds[0].Title + ": " + soTepCuoi + " tệp"
                             + (bangoCuoi.Length > 0 ? ", đã gộp " + bangoCuoi : "") + " → " + tmCuoi);
            else
                BaoTrangThai("Đã tạo môi trường AI cho " + xong + " / " + ds.Count + " đơn."
                             + (boQua.Count > 0 ? " Bỏ qua: " + string.Join(", ", boQua) + "." : "")
                             + (loi.Count > 0 ? " Lỗi: " + loi.Count + "." : ""));
            if (loi.Count > 0)
                MessageBox.Show("Không tạo được môi trường AI cho một số đơn:\n" + string.Join("\n", loi),
                                "Tạo môi trường AI", MessageBoxButton.OK, MessageBoxImage.Warning);
        }

        /// <summary>
        /// Phòng AI gửi bản nháp お問い合わせ / 連絡します: lên chuỗi chat của đơn ở kênh đang mở (chưa có chuỗi thì tạo, như "Tạo trao đổi"),
        /// tag người triển khai + người check của đơn (như chuyển tiếp). Trả câu báo kết quả.
        /// </summary>
        private async Task<string> GuiLenChuoiDon(string donId, string chu)
        {
            DonTeams d = _don.FirstOrDefault(x => x.Id == donId) ?? throw new InvalidOperationException("Không thấy đơn trong danh sách — bấm ⟳ Làm mới.");
            HoiThoai kenh = TraoDoi.KenhPhoBien(_don).FirstOrDefault(k => k.ChannelId == _tab[2]);
            (string Id, string Ten) nhom;
            if (kenh != null)
            {
                nhom = await GraphTeams.NhomCuaInternal(kenh.TeamInternalId, CancellationToken.None)
                       ?? throw new InvalidOperationException("Tài khoản chưa vào nhóm của kênh đơn.");
            }
            else
            {
                nhom = (_tab[0], _tab[1]);
                kenh = new HoiThoai
                {
                    ChannelId = _tab[2],
                    TeamInternalId = await GraphTeams.InternalCuaNhom(_tab[0], CancellationToken.None) ?? "",
                };
            }
            if (_nguoiTag.Count == 0)
                try { _nguoiTag = (await GraphTeams.NguoiCongTyVaSite(_tab[7], CancellationToken.None)).Tag; }
                catch (Exception) { } // không có danh bạ: gửi không tag
            List<NguoiTag> tag = ChuyenTiep.NguoiCanTag(d, _cots, _nguoiTag);
            string noiDung = (tag.Count > 0 ? string.Join(" ", tag.Select(t => "@" + t.Ten)) + "\n" : "") + chu;
            HoiThoai chuoi = TraoDoi.DocHoiThoai(d.HoiThoaiMeta).FirstOrDefault(h => h.ChannelId == kenh.ChannelId
                && (string.IsNullOrEmpty(kenh.TeamInternalId) || h.TeamInternalId == kenh.TeamInternalId));
            string daTag = tag.Count > 0 ? " (tag " + string.Join(", ", tag.Select(t => t.Ten)) + ")" : "";
            if (chuoi == null)
            {
                var (_, thongBao, sau) = await TaoChuoiChoDon(d, kenh, nhom.Id, nhom.Ten, noiDung, tag);
                if (sau != null) { int i = _don.FindIndex(x => x.Id == d.Id); if (i >= 0) _don[i] = sau; }
                return "Đã gửi" + daTag + ". " + thongBao;
            }
            await GraphTeams.TraLoi(nhom.Id, chuoi, noiDung, CancellationToken.None, tag);
            return "Đã gửi lên chuỗi đơn trong nhóm " + nhom.Ten + daTag + ".";
        }

        /// <summary>Hiện khung AI khi đã đăng nhập + đang mở khung AI (_moKhungAi).</summary>
        private void CapNhatAi()
        {
            bool coThe = GraphTeams.DaCoDangNhap && _tab != null;
            _nutKhungAi.Visibility = coThe ? Visibility.Visible : Visibility.Collapsed;
            _nutKhungAi.Background = KieuTeams.Mau(_moKhungAi ? "#40FFFFFF" : "#22FFFFFF");
            bool hien = coThe && _moKhungAi;
            if (!hien && _cotAi.ActualWidth > 0) _rongAi = _cotAi.ActualWidth; // nhớ rộng đã kéo
            if (hien && _aiDon == null && _khungAi.Child == null)
            {
                var box = new StackPanel { VerticalAlignment = VerticalAlignment.Center, HorizontalAlignment = HorizontalAlignment.Center, MaxWidth = 260 };
                var ic = new Border
                {
                    Width = 40, Height = 40, CornerRadius = new CornerRadius(20), Background = KieuTeams.Mau("#EEF2FF"),
                    HorizontalAlignment = HorizontalAlignment.Center, Margin = new Thickness(0, 0, 0, 10),
                    Child = KieuTeams.Icon(Ic.Sparkle, _mau, 20),
                };
                box.Children.Add(ic);
                box.Children.Add(new TextBlock { Text = "Phòng AI", FontWeight = FontWeights.SemiBold, FontSize = 14, Foreground = KieuTeams.ChuChinh, TextAlignment = TextAlignment.Center, Margin = new Thickness(0, 0, 0, 6) });
                box.Children.Add(new TextBlock { Text = "Chuột phải vào một đơn → Mở trong phòng AI (hoặc bấm Phòng AI trong chi tiết đơn) để tải tệp và cho AI đọc bản vẽ.",
                                                 Foreground = KieuTeams.ChuPhu, TextWrapping = TextWrapping.Wrap, TextAlignment = TextAlignment.Center });
                _khungAi.Child = box;
            }
            _cotAi.MinWidth = hien ? 340 : 0;
            _cotAi.Width = new GridLength(hien ? _rongAi : 0);
            _khungAi.Visibility = _chiaAi.Visibility = hien ? Visibility.Visible : Visibility.Collapsed;
        }

        /// <summary>Đã đăng nhập → màn hình chính; chưa → nút Đăng nhập giữa cửa sổ.</summary>
        private void CapNhatMan()
        {
            CapNhatAi();
            bool daVao = GraphTeams.DaCoDangNhap;
            _khungChinh.Visibility = daVao ? Visibility.Visible : Visibility.Collapsed;
            _manDangNhap.Visibility = daVao ? Visibility.Collapsed : Visibility.Visible;
            _tenToiHeader.Text = daVao && _toiTen != null ? _toiTen : "";
            _userBadge.Visibility = daVao && !string.IsNullOrEmpty(_toiTen) ? Visibility.Visible : Visibility.Collapsed;
            if (daVao) return;

            bool coMa = CaiDatTeams.TenantId.Length > 0 && CaiDatTeams.ClientId.Length > 0;
            _nutDangNhap.IsEnabled = coMa;
            _hdDangNhap.Text = coMa
                ? "Đăng nhập tài khoản Microsoft 365 công ty để xem và cập nhật đơn ở các kênh Teams."
                : "Chưa có file cài đặt Teams. Chép file teams.json admin gửi vào\n" + Path.GetDirectoryName(CaiDatTeams.FileMa) + "\nhoặc bấm biểu tượng Cài đặt để nhập.";
        }

        /// <summary>Chạy một việc mạng: chặn bấm chồng, lỗi hiện ở dòng trạng thái thay vì ném vào CAD.</summary>
        private async void Chay(Func<Task> viec)
        {
            if (_ban) return;
            _ban = true;
            try { await viec(); }
            catch (Exception ex) { BaoTrangThai("Lỗi: " + ex.Message); }
            finally
            {
                _ban = false;
                if (!GraphTeams.DaCoDangNhap) CapNhatMan(); // phiên hết hạn (refresh hỏng) → về màn hình đăng nhập
            }
        }

        private void MoCaiDat()
        {
            var w = new TeamsCaiDatWindow(_mau, _danhBaDu.Select(kv => kv.Value).Distinct().ToList());
            bool luu = w.ShowDialog() == true;
            if (w.DaDangXuat)
            {
                _huyDangNhap?.Cancel();
                _toiTen = null;
                _tab = null;
                _moKhungAi = false;
                _chiTietDon = null;
                _chiTietDangSua = null;
                _chiTietChuoi.Clear();
                _don.Clear();
                _noiDung.Children.Clear();
                CapNhatHenLamMoi();
                CapNhatHeaderDuongDan();
                BaoTrangThai("Đã đăng xuất.");
            }
            else if (luu)
            {
                if (_don.Count > 0) GhiDangLam(); // thư mục gốc có thể vừa đổi
                GopDanhBa();                       // danh sách nhân viên ẩn / hiện có thể vừa đổi
                CapNhatFooterThuMuc();
                CapNhatHenLamMoi();
                BaoTrangThai("Đã lưu cài đặt." + _loiGhi);
            }
            CapNhatMan();
        }

        private async void DangNhap()
        {
            if (_huyDangNhap != null) return;
            _huyDangNhap = new CancellationTokenSource(TimeSpan.FromMinutes(15));
            _nutDangNhap.Visibility = Visibility.Collapsed;
            BaoTrangThai("Đang lấy mã đăng nhập…");
            bool xong = false;
            try
            {
                var m = await GraphTeams.BatDauDangNhap(_huyDangNhap.Token);
                _ma.Text = m.MaNguoiDung;
                _khuMa.Visibility = Visibility.Visible;
                try { Clipboard.SetText(m.MaNguoiDung); } catch { }
                BaoTrangThai("Trình duyệt đã mở " + m.Url + " — dán mã, rồi đăng nhập tài khoản công ty. Mã dùng được 15 phút.");
                MoNgoai(m.Url);
                await GraphTeams.ChoDangNhap(m.MaThietBi, m.ChuKy, _huyDangNhap.Token);
                xong = true;
            }
            catch (OperationCanceledException) { BaoTrangThai("Đã huỷ đăng nhập."); }
            catch (Exception ex) { BaoTrangThai("Lỗi đăng nhập: " + ex.Message); }
            finally
            {
                _khuMa.Visibility = Visibility.Collapsed;
                _nutDangNhap.Visibility = Visibility.Visible;
                _huyDangNhap.Dispose();
                _huyDangNhap = null;
            }
            if (xong) Chay(SauDangNhap);
        }

        /// <summary>Lấy tên người đăng nhập; có tab đã chọn lần trước thì mở thẳng, không thì danh sách nhóm.</summary>
        private async Task SauDangNhap()
        {
            (_, _toiTen) = await GraphTeams.Toi(CancellationToken.None);
            CapNhatMan();
            CapNhatHenLamMoi();
            _tab = CaiDatTeams.TabChon();
            if (_tab != null) await TaiDon();
            else await HienNhom();
        }

        // ---------- Điều hướng ----------

        /// <summary>Gỡ control dùng lại (_trangThai, 2 ô lọc) khỏi khung cũ — WPF không cho một control có 2 cha.</summary>
        private static void Tach(FrameworkElement e) => (e.Parent as Panel)?.Children.Remove(e);

        private void XoaTrangThaiChiTiet()
        {
            _phienChiTiet++;
            _chiTietDon = null;
            _chiTietDangSua = null;
            _chiTietTopBar = null;
            _chiTietFormPanel = null;
            _chiTietTepPanel = null;
            _vanTayTepChiTiet = null;
            _chiTietChuoi.Clear();
        }

        /// <summary>Đầu màn hình điều hướng / form sửa: gắn nội dung vào ScrollViewer.</summary>
        private void DauTrang(string duongDan, string nutLui, Action lui)
        {
            _oDanhSach = false;
            XoaTrangThaiChiTiet();
            _cuonBangDoc = null;
            _cuonBangNgang = null;
            _noiDung.Children.Clear();
            _cuon.HorizontalScrollBarVisibility = ScrollBarVisibility.Disabled;
            _khungChinh.Content = _cuon;
            Tach(_trangThai);
            Tach(_caDaXong);
            Tach(_cuaToi);
            Tach(_tuLamMoiCheck);
            Tach(_nhanVien);
            Tach(_timKhung);
            Tach(_thanhNhanh);
            var hang = new DockPanel { Margin = new Thickness(0, 0, 0, 10) };
            if (lui != null)
            {
                var b = KieuTeams.NutIcon(nutLui, Ic.Back, _mau, (s, e) => lui(), chinh: false);
                DockPanel.SetDock(b, Dock.Left);
                hang.Children.Add(b);
            }
            hang.Children.Add(new TextBlock { Text = duongDan, FontSize = 15, FontWeight = FontWeights.SemiBold, Foreground = KieuTeams.ChuChinh, VerticalAlignment = VerticalAlignment.Center,
                                              TextWrapping = TextWrapping.Wrap, Margin = new Thickness(6, 0, 0, 0) });
            _noiDung.Children.Add(hang);
            _cuon.ScrollToTop();
            CapNhatHeaderDuongDan();
            CapNhatAi();
        }

        /// <summary>Một dòng bấm được (nhóm / kênh / tab). bam = null: mờ, ghiChu bên phải.</summary>
        private Border DongChon(string chu, Action bam, string ghiChu = null)
        {
            var dp = new DockPanel();
            UIElement phai = ghiChu != null
                ? (UIElement)new TextBlock { Text = ghiChu, Foreground = KieuTeams.ChuPhu, FontSize = 11.5, VerticalAlignment = VerticalAlignment.Center, Margin = new Thickness(8, 0, 0, 0) }
                : KieuTeams.Icon(Ic.ChevronRight, KieuTeams.ChuPhu, 14);
            if (phai is FrameworkElement fe) fe.Margin = new Thickness(8, 0, 0, 0);
            DockPanel.SetDock(phai, Dock.Right);
            dp.Children.Add(phai);
            dp.Children.Add(new TextBlock { Text = chu, TextWrapping = TextWrapping.Wrap, FontSize = 13, Foreground = KieuTeams.ChuChinh, VerticalAlignment = VerticalAlignment.Center });
            var the = KieuTeams.The(dp);
            the.Padding = new Thickness(14, 10, 14, 10);
            the.Margin = new Thickness(0, 0, 0, 6);
            if (bam == null) { the.Opacity = 0.55; return the; }
            the.Cursor = Cursors.Hand;
            the.MouseEnter += (s, e) => { the.Background = KieuTeams.Mau("#F8FAFC"); the.BorderBrush = _mau; };
            the.MouseLeave += (s, e) => { the.Background = Brushes.White; the.BorderBrush = KieuTeams.Vien; };
            the.MouseLeftButtonUp += (s, e) => bam();
            return the;
        }

        private async Task HienNhom()
        {
            DauTrang("Chọn nhóm", null, null);
            BaoTrangThai("Đang tải danh sách nhóm…");
            var ds = await GraphTeams.Nhom(CancellationToken.None);
            foreach (var n in ds.OrderBy(x => x.Value))
                _noiDung.Children.Add(DongChon(n.Value, () => Chay(() => HienKenh(n.Key, n.Value))));
            BaoTrangThai(ds.Count == 0 ? "Tài khoản này chưa tham gia nhóm Teams nào." : "");
        }

        private async Task HienKenh(string nhomId, string nhomTen)
        {
            DauTrang(nhomTen, "Nhóm", () => Chay(HienNhom));
            BaoTrangThai("Đang tải kênh…");
            var ds = await GraphTeams.KenhCuaNhom(nhomId, CancellationToken.None);
            foreach (var k in ds)
                _noiDung.Children.Add(DongChon(k.Value, () => Chay(() => HienTabKenh(nhomId, nhomTen, k.Key, k.Value))));
            BaoTrangThai("");
        }

        private async Task HienTabKenh(string nhomId, string nhomTen, string kenhId, string kenhTen)
        {
            DauTrang(nhomTen + " / " + kenhTen, "Kênh", () => Chay(() => HienKenh(nhomId, nhomTen)));
            BaoTrangThai("Đang tải tab…");
            var ds = await GraphTeams.TabCuaKenh(nhomId, kenhId, CancellationToken.None);
            foreach (TabTeams t in ds)
            {
                if (t.ListUrl == null) { _noiDung.Children.Add(DongChon(t.Ten, null, "chưa hỗ trợ")); continue; }
                _noiDung.Children.Add(DongChon(t.Ten, () => Chay(async () =>
                {
                    BaoTrangThai("Đang mở danh sách " + t.Ten + "…");
                    var (siteId, listId) = await GraphTeams.MoList(t.ListUrl, CancellationToken.None);
                    _tab = new[] { nhomId, nhomTen, kenhId, kenhTen, t.Ten, siteId, listId, t.ListUrl };
                    _tabDon = t;
                    _locNhanh = BangDon.LocTatCa;
                    _chon.Clear();
                    _congTy = _nguoiSite = null; // site khác: mã người khác
                    CaiDatTeams.GhiTabChon(_tab);
                    CapNhatHeaderDuongDan();
                    await TaiDon();
                })));
            }
            BaoTrangThai(ds.Count == 0 ? "Kênh này không có tab nào." : "");
        }

        // ---------- Danh sách đơn ----------

        /// <summary>
        /// Mở danh sách đơn: có bản lưu tạm thì hiện ngay rồi cập nhật ở nền (không giữ khoá _ban — vẫn bấm xem / quay lại được);
        /// chưa có thì chờ tải.
        /// </summary>
        private async Task TaiDon()
        {
            HienKhungDon();
            string listId = _tab[6];
            var tam = GraphTeams.DocTam(listId);
            if (tam != null)
            {
                var dsTam = await Task.Run(() => PhanTichTeams.DocToanBo(tam.Value.Tho));
                if (_tab?[6] != listId) return;
                DatDon(tam.Value.Tho, dsTam);
                VeDon();
                CapNhatNen(_tab[5], listId, tam.Value.Luc);
                return;
            }
            BaoTrangThai("Đang tải đơn…");
            if (_tabDon == null)
                try { _tabDon = await GraphTeams.TabDon(_tab[0], _tab[2], _tab[4], _tab[7], CancellationToken.None); }
                catch (InvalidOperationException) { }
            var tho = await GraphTeams.TaiList(_tab[5], listId, CancellationToken.None);
            var ds = await Task.Run(() => PhanTichTeams.DocToanBo(tho));
            if (_tab?[6] != listId) return;
            _lanDongBoCuoi = _lanTaiDanhSachCuoi = DateTime.Now;
            DatDon(tho, ds);
            VeDon();
        }

        private string _loiGhi = ""; // lỗi ghi dang_lam.json lần gần nhất, hiện kèm dòng trạng thái

        /// <summary>Gán danh sách đơn mới và ghi dang_lam.json cho tab CAD.</summary>
        private void DatDon(PhanTichTeams.ThoList tho, List<DonTeams> moi)
        {
            if (_tabDon != null && _tab != null)
                foreach (DonTeams d in moi)
                    d.WebUrl = PhanTichTeams.UrlTeamsMoDon(_tabDon, _tab[2], d.Id, d.WebUrl, d.Title);
            _don = moi;
            _cots = PhanTichTeams.DocCot(tho.Cot);
            _danhBaDon = SuaDon.DanhBa(moi, _cots);
            GopDanhBa();
            if (_congTy == null) TaiDanhBaCongTy();
            GhiDangLam();
            QuetChuyenTiep();
        }

        private void GhiDangLam()
        {
            try { CaiDatTeams.GhiDangLam(_don); _loiGhi = ""; }
            catch (Exception ex) { _loiGhi = " — không ghi được đơn đang làm: " + ex.Message; }
        }

        private bool _dangCapNhat, _oDanhSach; // _oDanhSach: đang ở màn hình danh sách đơn

        /// <summary>Tải lại ở nền (từ bản lưu tạm, bấm Làm mới, hoặc tự cập nhật định kỳ). Giữ vị trí cuộn &amp; không nháy khi dữ liệu không đổi.</summary>
        private async void CapNhatNen(string siteId, string listId, DateTime? lucTam, bool imLang = false)
        {
            if (_dangCapNhat)
            {
                if (!imLang) _epVeLai = true;
                return;
            }
            _dangCapNhat = true;
            _lanDongBoCuoi = DateTime.Now;
            string goc = _trangThai.Text + (lucTam == null ? "" : " — bản lưu lúc " + lucTam.Value.ToString("dd/MM HH:mm"));
            if (!imLang) BaoTrangThai(goc + " — đang cập nhật…");
            try
            {
                if (_tabDon == null && _tab != null)
                    try { _tabDon = await GraphTeams.TabDon(_tab[0], _tab[2], _tab[4], _tab[7], CancellationToken.None); }
                    catch (InvalidOperationException) { }
                var tho = await GraphTeams.TaiList(siteId, listId, CancellationToken.None);
                var moi = await Task.Run(() => PhanTichTeams.DocToanBo(tho));
                if (_tab?[6] != listId) return; // đã chuyển sang tab khác
                string vanTayCu = BangDon.DauVanTayDanhSach(_don);
                DatDon(tho, moi);
                _lanTaiDanhSachCuoi = DateTime.Now;
                string vanTayMoi = BangDon.DauVanTayDanhSach(_don);

                if (!_oDanhSach) return;
                if (imLang && !_epVeLai && vanTayCu == vanTayMoi && !_choVeLai)
                {
                    CapNhatChuTrangThaiDanhSach();
                    return;
                }
                bool dangTuongTac = _nhanVien.IsDropDownOpen
                                    || (_chon.Count > 0 && _thanhNhanh.IsKeyboardFocusWithin)
                                    || Mouse.LeftButton == MouseButtonState.Pressed;
                if (imLang && !_epVeLai && dangTuongTac)
                {
                    _choVeLai = true;
                    return;
                }
                _choVeLai = false;
                _epVeLai = false;
                VeDonGiuViTri();
            }
            catch (Exception ex)
            {
                if (_oDanhSach && !imLang) BaoTrangThai(goc + ". Không cập nhật được: " + ex.Message);
            }
            finally
            {
                _dangCapNhat = false;
                if (!GraphTeams.DaCoDangNhap) CapNhatMan();
            }
        }

        private void VeDonGiuViTri()
        {
            double doc = _cuonBangDoc?.VerticalOffset ?? 0;
            double ngang = _cuonBangNgang?.HorizontalOffset ?? 0;
            bool timFocus = _tim.IsKeyboardFocused;
            int timCaret = _tim.CaretIndex;
            VeDon();
            _cuonBangDoc?.ScrollToVerticalOffset(doc);
            _cuonBangNgang?.ScrollToHorizontalOffset(ngang);
            Dispatcher.BeginInvoke(new Action(() =>
            {
                if (!_oDanhSach) return;
                _cuonBangDoc?.ScrollToVerticalOffset(doc);
                _cuonBangNgang?.ScrollToHorizontalOffset(ngang);
                if (timFocus)
                {
                    _tim.Focus();
                    _tim.CaretIndex = Math.Min(timCaret, _tim.Text.Length);
                }
            }), System.Windows.Threading.DispatcherPriority.Loaded);
        }

        private void CapNhatChuTrangThaiDanhSach()
        {
            string tenNv = _nhanVien.SelectedItem as string;
            string idNv = tenNv == null || tenNv == MoiNhanVien ? null : _danhBa.FirstOrDefault(kv => kv.Value == tenNv).Key;
            bool dangTim = _tim.Text.Trim().Length > 0;
            DateTime homNay = DateTime.Today;
            int soLoc = _don.Count(d => (dangTim || _caDaXong.IsChecked == true || !d.DaXong)
                                        && (_cuaToi.IsChecked != true || d.CuaToi(_toiTen))
                                        && BangDon.KhopTim(d, _tim.Text)
                                        && (idNv == null || SuaDon.CoNguoi(d, _cots, idNv))
                                        && BangDon.KhopLocNhanh(d, _locNhanh, homNay));
            BaoTrangThai(soLoc + " / " + _don.Count + " đơn (" + DateTime.Now.ToString("HH:mm:ss") + ")"
                         + (dangTim ? " — kết quả tìm, gồm cả đơn đã xong (Esc xoá)" : "") + _loiGhi);
        }

        /// <summary>Đang chờ tải lần đầu hoặc dựng màn danh sách đơn.</summary>
        private void HienKhungDon()
        {
            if (_tab == null) return;
            CapNhatHeaderDuongDan();
            if (_don.Count == 0)
            {
                DauTrang(_tab[1] + " / " + _tab[3] + " / " + _tab[4], "Tab", () => Chay(() => HienTabKenh(_tab[0], _tab[1], _tab[2], _tab[3])));
                _noiDung.Children.Add(KieuTeams.The(new TextBlock { Text = "Đang chuẩn bị dữ liệu danh sách đơn…", Foreground = KieuTeams.ChuPhu }));
            }
        }

        private Border ChipLoc(string ma, string nhan, int so, string mauNen, string mauChu, string mauVien)
        {
            bool chon = _locNhanh == ma;
            var sp = new StackPanel { Orientation = Orientation.Horizontal, VerticalAlignment = VerticalAlignment.Center };
            sp.Children.Add(new TextBlock
            {
                Text = nhan, FontSize = 11.5, FontWeight = chon ? FontWeights.SemiBold : FontWeights.Normal,
                Foreground = KieuTeams.Mau(mauChu), VerticalAlignment = VerticalAlignment.Center,
            });
            sp.Children.Add(new Border
            {
                Background = chon ? KieuTeams.Mau(mauChu) : KieuTeams.Mau("#18000000"),
                CornerRadius = new CornerRadius(9), Padding = new Thickness(6, 0, 6, 0), Margin = new Thickness(6, 0, 0, 0),
                Child = new TextBlock { Text = so.ToString(), FontSize = 10.5, FontWeight = FontWeights.SemiBold, Foreground = chon ? Brushes.White : KieuTeams.Mau(mauChu) },
            });
            var bd = new Border
            {
                Background = KieuTeams.Mau(mauNen),
                BorderBrush = chon ? KieuTeams.Mau(mauChu) : KieuTeams.Mau(mauVien),
                BorderThickness = new Thickness(chon ? 1.5 : 1),
                CornerRadius = new CornerRadius(14),
                Padding = new Thickness(10, 4, 8, 4),
                Margin = new Thickness(0, 4, 6, 0),
                Cursor = Cursors.Hand,
                Child = sp,
            };
            bd.MouseLeftButtonUp += (s, e) => { _locNhanh = (chon && ma.Length > 0) ? BangDon.LocTatCa : ma; VeDon(); };
            return bd;
        }

        /// <summary>Vẽ danh sách đơn (thanh lọc + KPI chips cố định trên, bảng có tiêu đề cột cố định bên dưới).</summary>
        private void VeDon()
        {
            if (_tab == null) return;
            _oDanhSach = false;
            XoaTrangThaiChiTiet();
            Tach(_trangThai);
            Tach(_caDaXong);
            Tach(_cuaToi);
            Tach(_tuLamMoiCheck);
            Tach(_nhanVien);
            Tach(_timKhung);
            Tach(_thanhNhanh);
            CapNhatHeaderDuongDan();

            string tenNv = _nhanVien.SelectedItem as string;
            string idNv = tenNv == null || tenNv == MoiNhanVien ? null : _danhBa.FirstOrDefault(kv => kv.Value == tenNv).Key;
            bool dangTim = _tim.Text.Trim().Length > 0; // đang tìm: tìm cả đơn đã xong (tìm đơn cũ theo số)
            var coBan = _don.Where(d => (dangTim || _caDaXong.IsChecked == true || !d.DaXong)
                                        && (_cuaToi.IsChecked != true || d.CuaToi(_toiTen))
                                        && BangDon.KhopTim(d, _tim.Text)
                                        && (idNv == null || SuaDon.CoNguoi(d, _cots, idNv))).ToList();
            DateTime homNay = DateTime.Today;
            var demNhom = coBan.GroupBy(d => BangDon.NhomNhanh(d, homNay)).ToDictionary(g => g.Key, g => g.Count());
            int Dem(string k) => demNhom.TryGetValue(k, out int v) ? v : 0;
            var loc = coBan.Where(d => BangDon.KhopLocNhanh(d, _locNhanh, homNay)).ToList();

            // Hàng 1: bộ lọc + công tắc Tự cập nhật + nút Cột / Làm mới
            var hangLoc = new DockPanel();
            var phai = new StackPanel { Orientation = Orientation.Horizontal, VerticalAlignment = VerticalAlignment.Center };
            phai.Children.Add(_tuLamMoiCheck);
            phai.Children.Add(KieuTeams.NutIcon("Cột", Ic.Columns, _mau, (s2, e2) => ChonCot(), chinh: false));
            var lamMoi = KieuTeams.NutIcon("Làm mới", Ic.Refresh, _mau, (s, e) => CapNhatNen(_tab[5], _tab[6], null));
            lamMoi.Margin = new Thickness(0, 2, 0, 2);
            phai.Children.Add(lamMoi);
            DockPanel.SetDock(phai, Dock.Right);
            hangLoc.Children.Add(phai);

            var trai = new WrapPanel { VerticalAlignment = VerticalAlignment.Center };
            trai.Children.Add(_timKhung);
            trai.Children.Add(_nhanVien);
            trai.Children.Add(_cuaToi);
            trai.Children.Add(_caDaXong);
            hangLoc.Children.Add(trai);

            // Hàng 2: dải thẻ lọc nhanh theo trạng thái
            var chips = new WrapPanel { Margin = new Thickness(0, 4, 0, 0) };
            chips.Children.Add(ChipLoc(BangDon.LocTatCa, "Tất cả", coBan.Count, "#F1F5F9", "#102A43", "#CBD2D9"));
            chips.Children.Add(ChipLoc(BangDon.LocQuaHan, "Quá hạn", Dem(BangDon.LocQuaHan), "#FFE4E8", "#B42318", "#FECDD3"));
            chips.Children.Add(ChipLoc(BangDon.LocCauHoi, "Câu hỏi - Xác nhận", Dem(BangDon.LocCauHoi), "#FEE2E2", "#B91C1C", "#FECACA"));
            chips.Children.Add(ChipLoc(BangDon.LocDangCheck, "Đang check", Dem(BangDon.LocDangCheck), "#FEF3C7", "#92400E", "#FDE68A"));
            chips.Children.Add(ChipLoc(BangDon.LocDangTk, "Đang triển khai", Dem(BangDon.LocDangTk), "#E0F2FE", "#0369A1", "#BAE6FD"));
            chips.Children.Add(ChipLoc(BangDon.LocKhac, "Chưa triển khai / Khác", Dem(BangDon.LocKhac), "#F8FAFC", "#475569", "#E2E8F0"));

            var thanhDk = new StackPanel();
            thanhDk.Children.Add(hangLoc);
            thanhDk.Children.Add(chips);
            Border hopDk = KieuTeams.The(thanhDk);
            hopDk.Padding = new Thickness(12, 8, 12, 8);
            hopDk.Margin = new Thickness(0, 0, 0, 8);

            var man = new Grid { Margin = new Thickness(12, 10, 12, 10) };
            man.RowDefinitions.Add(new RowDefinition { Height = GridLength.Auto });
            man.RowDefinitions.Add(new RowDefinition { Height = GridLength.Auto });
            man.RowDefinitions.Add(new RowDefinition { Height = new GridLength(1, GridUnitType.Star) });
            Grid.SetRow(_thanhNhanh, 1);
            UIElement bang = VeBang(loc);
            Grid.SetRow(bang, 2);
            man.Children.Add(hopDk);
            man.Children.Add(_thanhNhanh);
            man.Children.Add(bang);

            _khungChinh.Content = man;
            CapNhatThanhNhanh();
            BaoTrangThai(loc.Count + " / " + _don.Count + " đơn (" + DateTime.Now.ToString("HH:mm:ss") + ")"
                         + (dangTim ? " — kết quả tìm, gồm cả đơn đã xong (Esc xoá)" : "") + _loiGhi);
            _oDanhSach = true;
            CapNhatAi();
        }

        // ---------- Danh bạ nhân viên đầy đủ ----------

        private List<KeyValuePair<string, string>> _danhBaDon = new List<KeyValuePair<string, string>>(); // người đã có trong các đơn
        private List<KeyValuePair<string, string>> _danhBaDu = new List<KeyValuePair<string, string>>();  // cả người bị ẩn: tra tên người đã giao
        private List<KeyValuePair<string, string>> _congTy, _nguoiSite; // (tên, email) công ty / (mã, email) site — null = chưa tải
        private List<NguoiTag> _nguoiTag = new List<NguoiTag>();          // người tag được bằng @ trong chat (id tài khoản Microsoft 365)
        private bool _dangTaiDanhBa;

        /// <summary>_danhBa = người trong đơn + cả công ty (khi đã tải); nạp lại ô Nhân viên, giữ lựa chọn.</summary>
        private void GopDanhBa()
        {
            _danhBaDu = _congTy == null ? _danhBaDon : SuaDon.GopDanhBa(_danhBaDon, _congTy, _nguoiSite);
            HashSet<string> an = CaiDatTeams.NhanVienAn; // ⚙ → Danh sách nhân viên: ẩn công ty khách, Administrator…
            _danhBa = _danhBaDu.Where(kv => !an.Contains(kv.Value)).ToList();
            string dangChon = _nhanVien.SelectedItem as string;
            _nhanVien.Items.Clear();
            _nhanVien.Items.Add(MoiNhanVien);
            foreach (var kv in _danhBa) _nhanVien.Items.Add(kv.Value);
            _nhanVien.SelectedItem = dangChon != null && _nhanVien.Items.Contains(dangChon) ? dangChon : MoiNhanVien;
        }

        /// <summary>Tải danh bạ công ty (1 lần mỗi phiên) để giao đơn được cho cả người chưa từng có trong đơn. Lỗi → giữ danh bạ từ đơn.</summary>
        private async void TaiDanhBaCongTy()
        {
            if (_dangTaiDanhBa || _tab == null) return;
            _dangTaiDanhBa = true;
            try
            {
                var (congTy, site, tag) = await GraphTeams.NguoiCongTyVaSite(_tab[7], CancellationToken.None);
                _congTy = congTy;
                _nguoiTag = tag;
                _nguoiSite = site;
                GopDanhBa();
            }
            catch (Exception ex) { _loiGhi += " — chưa tải được danh bạ công ty: " + ex.Message.Split('\n')[0]; }
            finally { _dangTaiDanhBa = false; }
        }

        /// <summary>
        /// Người chọn từ danh bạ công ty mà chưa có mã trên site ("upn:…") → xin mã (ensureuser) trước khi ghi đơn;
        /// nhớ mã để lần sau không xin lại.
        /// </summary>
        private async Task<List<KeyValuePair<CotList, object>>> GiaiMaNguoi(List<KeyValuePair<CotList, object>> doi)
        {
            var kq = new List<KeyValuePair<CotList, object>>();
            foreach (var kv in doi)
            {
                if (kv.Key.Loai != "personOrGroup" || !(kv.Value is List<string> ids) || !ids.Any(x => x.StartsWith(SuaDon.ChuaCoMa, StringComparison.Ordinal)))
                { kq.Add(kv); continue; }
                var moi = new List<string>();
                foreach (string id in ids)
                {
                    if (!id.StartsWith(SuaDon.ChuaCoMa, StringComparison.Ordinal)) { moi.Add(id); continue; }
                    string email = id.Substring(SuaDon.ChuaCoMa.Length);
                    BaoTrangThai("Đang thêm " + TenNguoi(id) + " vào danh sách người của site…");
                    string ma = await GraphTeams.MaNguoi(_tab[7], email, CancellationToken.None);
                    _nguoiSite?.Add(new KeyValuePair<string, string>(ma, email));
                    moi.Add(ma);
                }
                kq.Add(new KeyValuePair<CotList, object>(kv.Key, moi));
            }
            if (_congTy != null) GopDanhBa();
            return kq;
        }

        // ---------- Sửa nhanh nhiều đơn ----------

        private readonly HashSet<string> _chon = new HashSet<string>();                       // id đơn đang tích (giữ qua lọc / vẽ lại)
        private readonly Dictionary<string, CheckBox> _oChon = new Dictionary<string, CheckBox>(); // ô tích của các dòng đang vẽ
        private readonly Border _thanhNhanh = new Border { Margin = new Thickness(0, 0, 0, 8), CornerRadius = new CornerRadius(7), Padding = new Thickness(12, 8, 12, 8),
                                                            Background = KieuTeams.Mau("#EEF2FF"), BorderBrush = KieuTeams.Mau("#A5B4FC"), BorderThickness = new Thickness(1), Visibility = Visibility.Collapsed };
        private string _cotNhanh;                 // cột đang chọn ở thanh sửa nhanh
        private Func<object> _docNhanh;           // đọc giá trị ô nhập của thanh
        private bool _dongBoChon;                 // đang tích / bỏ tích hàng loạt: chưa vẽ lại thanh

        /// <summary>Thanh "Đã chọn N đơn": chọn cột + giá trị → Áp dụng cho mọi đơn đã tích.</summary>
        private void CapNhatThanhNhanh()
        {
            if (_chon.Count == 0) { _thanhNhanh.Visibility = Visibility.Collapsed; return; }
            _thanhNhanh.Visibility = Visibility.Visible;
            var cotSua = _cots.Where(c => c.SuaDuoc && c.Ten != "Title").ToList();
            if (_cotNhanh == null || cotSua.All(c => c.Ten != _cotNhanh))
                _cotNhanh = (cotSua.FirstOrDefault(c => PhanTichTeams.BoDau(c.TieuDe).Contains("han hoan thanh")) ?? cotSua.FirstOrDefault())?.Ten;

            var hang = new WrapPanel { VerticalAlignment = VerticalAlignment.Center };
            hang.Children.Add(new TextBlock { Text = "Đã chọn " + _chon.Count + " đơn — gán", FontWeight = FontWeights.SemiBold, Foreground = KieuTeams.ChuChinh, VerticalAlignment = VerticalAlignment.Center, Margin = new Thickness(0, 0, 8, 0) });
            var cb = new ComboBox { MinWidth = 175, VerticalAlignment = VerticalAlignment.Center, Margin = new Thickness(0, 0, 8, 0) };
            foreach (CotList c in cotSua) cb.Items.Add(new ComboBoxItem { Content = c.TieuDe, Tag = c.Ten });
            cb.SelectedItem = cb.Items.Cast<ComboBoxItem>().FirstOrDefault(x => (string)x.Tag == _cotNhanh);
            hang.Children.Add(cb);
            hang.Children.Add(new TextBlock { Text = "=", VerticalAlignment = VerticalAlignment.Center, Margin = new Thickness(0, 0, 8, 0), FontWeight = FontWeights.SemiBold });
            CotList cot = cotSua.FirstOrDefault(c => c.Ten == _cotNhanh);
            if (cot != null)
            {
                var (o, doc) = TaoONhap(cot, SuaDon.GiaTriForm(cot, null));
                o.MinWidth = 190;
                o.VerticalAlignment = VerticalAlignment.Center;
                o.Margin = new Thickness(0, 0, 8, 0);
                _docNhanh = doc;
                hang.Children.Add(o);
            }
            hang.Children.Add(KieuTeams.NutIcon("Áp dụng", Ic.Check, _mau, (s, e) => ApDungNhanh(cot)));
            hang.Children.Add(KieuTeams.NutIcon("Đưa vào phòng AI", Ic.Sparkle, _mau, (s, e) => DuaVaoPhongAi(_don.Where(x => _chon.Contains(x.Id)).ToList()), chinh: false)
                .Also(b => b.ToolTip = "Đưa các đơn đã tích vào hàng phòng 1 (tải tệp → AI đọc lần lượt từng đơn)"));
            hang.Children.Add(KieuTeams.NutIcon("Tạo môi trường AI", Ic.FolderPlus, _mau, (s, e) => TaoMoiTruongAi(_don.Where(x => _chon.Contains(x.Id)).ToList()), chinh: false)
                .Also(b => b.ToolTip = "Tạo thư mục đơn + ai\\goc, tải tệp đính kèm / chat, gộp 番号.PDF (không gọi AI)"));
            hang.Children.Add(KieuTeams.NutIcon("Bỏ chọn", Ic.Close, _mau, (s, e) =>
            {
                _dongBoChon = true;
                _chon.Clear();
                foreach (CheckBox x in _oChon.Values) x.IsChecked = false;
                _dongBoChon = false;
                CapNhatThanhNhanh();
            }, chinh: false));
            cb.SelectionChanged += (s, e) => { _cotNhanh = (cb.SelectedItem as ComboBoxItem)?.Tag as string; CapNhatThanhNhanh(); };
            _thanhNhanh.Child = hang;
        }

        /// <summary>Gán cùng một giá trị cho cột của mọi đơn đã tích: xác nhận 1 lần, gửi từng đơn (kèm eTag), báo kết quả, tải lại danh sách.</summary>
        private void ApDungNhanh(CotList cot)
        {
            if (cot == null || _docNhanh == null) return;
            object moi;
            try { moi = _docNhanh(); }
            catch (FormatException ex) { BaoTrangThai(ex.Message); return; }
            string loi = SuaDon.KiemTra(cot, moi);
            if (loi != null) { BaoTrangThai(loi); return; }
            var don = _don.Where(d => _chon.Contains(d.Id)).ToList();
            if (don.Count == 0) return;
            if (MessageBox.Show("Gán " + cot.TieuDe + " = " + HienGiaTri(cot, moi) + "\ncho " + don.Count + " đơn: " + string.Join(", ", don.Take(15).Select(d => d.Title))
                                + (don.Count > 15 ? "…" : "") + "\n\nLưu lên Teams?", "Sửa nhanh", MessageBoxButton.OKCancel, MessageBoxImage.Question) != MessageBoxResult.OK) return;

            string siteId = _tab[5], listId = _tab[6];
            Chay(async () =>
            {
                string body = SuaDon.Body(await GiaiMaNguoi(new List<KeyValuePair<CotList, object>> { new KeyValuePair<CotList, object>(cot, moi) }));
                var hong = new List<string>();
                int xong = 0;
                foreach (DonTeams d in don)
                {
                    BaoTrangThai("Đang lưu " + (xong + hong.Count + 1) + " / " + don.Count + "…");
                    try { await GraphTeams.SuaDon(siteId, listId, d.Id, d.ETag, body, CancellationToken.None); xong++; }
                    catch (DonDaDoiException) { hong.Add(d.Title + " (vừa bị người khác sửa)"); }
                    catch (InvalidOperationException ex) when (!ex.Message.StartsWith("Chưa")) { hong.Add(d.Title + " (" + ex.Message + ")"); } // thiếu quyền / chưa đăng nhập: dừng hẳn, Chay báo lỗi
                }
                BaoTrangThai("Đang tải lại danh sách…");
                var tho = await GraphTeams.TaiList(siteId, listId, CancellationToken.None);
                var ds = await Task.Run(() => PhanTichTeams.DocToanBo(tho));
                if (_tab?[6] != listId) return;
                DatDon(tho, ds);
                _chon.Clear();
                VeDon();
                string kq = "Đã gán " + cot.TieuDe + " cho " + xong + " / " + don.Count + " đơn.";
                BaoTrangThai(kq + (hong.Count > 0 ? " Lỗi: " + string.Join("; ", hong) : ""));
                if (hong.Count > 0) MessageBox.Show(kq + "\n\nKhông lưu được:\n" + string.Join("\n", hong), "Sửa nhanh", MessageBoxButton.OK, MessageBoxImage.Warning);
            });
        }

        // ---------- Bảng đơn ----------

        private readonly HashSet<string> _nhomDong = new HashSet<string>(); // nhóm hạn đang thu gọn ("" = Chưa được gán)
        // shortcut: vẽ tối đa 500 dòng (StackPanel không ảo hoá); nhiều hơn thì lọc / thu gọn nhóm — cần hơn thì chuyển sang ListView ảo hoá
        private const int DongToiDa = 500;
        private static readonly string[] MauNen = { "#DCEBFF", "#FFE3D6", "#DDF3DC", "#F1E1FF", "#FFF0C2", "#D6F2F2", "#FFDDE8", "#E6E6F5" };
        private static readonly string[] MauChu = { "#1F4E99", "#9A3B10", "#1F6B2A", "#6B2C91", "#7A5B00", "#0F6466", "#9B1E4A", "#3D3D7A" };

        /// <summary>Cột đang hiện: chọn ở ☰ Cột (registry cot_hien_&lt;listId&gt;), chưa chọn thì mặc định.</summary>
        private List<CotList> CotHien()
        {
            string luu = CaiDatTeams.Doc("cot_hien_" + _tab[6]);
            var kq = luu.Split('\n').Select(t => _cots.FirstOrDefault(c => c.Ten == t)).Where(c => c != null).ToList();
            return kq.Count > 0 ? kq : BangDon.CotMacDinh(_cots, _don).Select(t => _cots.First(c => c.Ten == t)).ToList();
        }

        private static double DoRong(CotList c) =>
            c.Ten == "Title" ? 115 : c.Loai == "personOrGroup" ? 155 : c.Loai == "dateTime" ? (c.CoGio ? 124 : 98)
            : c.Loai == "choice" ? 128 : c.Loai == "boolean" ? 68 : c.Loai == "number" ? 82 : 175;

        /// <summary>Một hàng bảng: cột 0 là vạch màu trái + ô tích, các cột sau rộng cố định để mọi hàng thẳng cột.</summary>
        private static Grid HangBang(List<CotList> cots, Brush nen)
        {
            var g = new Grid { Background = nen, HorizontalAlignment = HorizontalAlignment.Left };
            g.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(34) });
            foreach (CotList c in cots) g.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(DoRong(c)) });
            return g;
        }

        private static void DatO(Grid g, UIElement o, int cot)
        {
            Grid.SetColumn(o, cot);
            g.Children.Add(o);
        }

        private static Border Nhan(string chu, CotList c, double rong = 0)
        {
            bool nguoi = c.Loai == "personOrGroup";
            int i = BangDon.MauNhan(chu, MauNen.Length);
            Brush vien = nguoi ? KieuTeams.Mau(PhanTichTeams.BoDau(c.TieuDe).Contains("trien khai") ? "#C13B76" : "#1F8A65") : null;
            var tt = nguoi ? null : BangDon.MauTrangThai(chu); // Trạng thái: màu cố định như Lists
            UIElement noiDung;
            if (nguoi)
            {
                var sp = new StackPanel { Orientation = Orientation.Horizontal, VerticalAlignment = VerticalAlignment.Center };
                sp.Children.Add(new System.Windows.Shapes.Ellipse { Width = 6, Height = 6, Fill = vien, Margin = new Thickness(0, 0, 5, 0), VerticalAlignment = VerticalAlignment.Center });
                sp.Children.Add(new TextBlock { Text = chu, FontSize = 11, Foreground = KieuTeams.ChuChinh, FontWeight = FontWeights.Medium, TextTrimming = TextTrimming.CharacterEllipsis });
                noiDung = sp;
            }
            else
                noiDung = new TextBlock { Text = chu, FontSize = 11, Foreground = KieuTeams.Mau(tt?.Chu ?? MauChu[i]), FontWeight = FontWeights.Medium, TextTrimming = TextTrimming.CharacterEllipsis };

            return new Border
            {
                Background = nguoi ? Brushes.White : KieuTeams.Mau(tt?.Nen ?? MauNen[i]),
                BorderBrush = nguoi ? KieuTeams.Mau("#D9E2EC") : (tt != null ? KieuTeams.Mau("#33000000") : null),
                BorderThickness = new Thickness(nguoi || tt != null ? 1 : 0),
                CornerRadius = new CornerRadius(nguoi ? 5 : 10),
                Padding = new Thickness(7, 2, 7, 2),
                Margin = new Thickness(0, 1, 4, 1),
                MaxWidth = rong > 0 ? rong : DoRong(c) - 14,
                VerticalAlignment = VerticalAlignment.Center,
                Child = noiDung,
            };
        }

        private FrameworkElement O(CotList c, DonTeams d)
        {
            string gt = c.Ten == "Title" ? d.Title : d.TatCa.FirstOrDefault(kv => kv.Key == c.TieuDe).Value ?? "";
            if (c.Ten == "Title" && d.Id == CaiDatTeams.DonChon)
            {
                var sp = new StackPanel { Orientation = Orientation.Horizontal, VerticalAlignment = VerticalAlignment.Center, ToolTip = "Đang ghim làm đơn hiện tại: " + gt };
                UIElement pin = KieuTeams.Icon(Ic.Pin, _mau, 12, 1.9);
                if (pin is FrameworkElement fe) fe.Margin = new Thickness(0, 0, 4, 0);
                sp.Children.Add(pin);
                sp.Children.Add(new TextBlock { Text = gt, TextTrimming = TextTrimming.CharacterEllipsis, VerticalAlignment = VerticalAlignment.Center, FontSize = 11.5, FontWeight = FontWeights.SemiBold, Foreground = _mau });
                return sp;
            }
            if (gt.Length > 0 && (c.Loai == "personOrGroup" || c.Loai == "choice"))
            {
                var p = new WrapPanel { ToolTip = gt, VerticalAlignment = VerticalAlignment.Center };
                foreach (string x in BangDon.TachNhan(gt)) p.Children.Add(Nhan(x, c));
                return p;
            }
            return new TextBlock
            {
                Text = gt.Replace('\n', ' '), TextTrimming = TextTrimming.CharacterEllipsis, VerticalAlignment = VerticalAlignment.Center,
                ToolTip = gt.Length > 20 ? gt : null, FontSize = 11.5,
                Foreground = KieuTeams.ChuChinh, FontWeight = c.Ten == "Title" ? FontWeights.SemiBold : FontWeights.Normal,
            };
        }

        /// <summary>
        /// Ô tiêu đề cột kéo thả được: nhấn giữ rồi kéo sang tiêu đề khác, thả = cột chiếm chỗ cột đó.
        /// </summary>
        private Border OTieuDe(List<CotList> cots, int i)
        {
            CotList c = cots[i];
            var o = new Border
            {
                Background = Brushes.Transparent,
                BorderThickness = new Thickness(3, 0, 3, 0), BorderBrush = Brushes.Transparent,
                AllowDrop = true, Cursor = Cursors.SizeAll, ToolTip = c.TieuDe + " — kéo để đổi vị trí cột",
                Child = new TextBlock { Text = c.TieuDe.ToUpperInvariant(), FontSize = 10.5, FontWeight = FontWeights.SemiBold, Foreground = KieuTeams.ChuPhu,
                                        Margin = new Thickness(5, 9, 5, 9), TextTrimming = TextTrimming.CharacterEllipsis },
            };
            Point? batDau = null;
            o.PreviewMouseLeftButtonDown += (s, e) => batDau = e.GetPosition(o);
            o.PreviewMouseLeftButtonUp += (s, e) => batDau = null;
            o.MouseMove += (s, e) =>
            {
                if (batDau == null || e.LeftButton != MouseButtonState.Pressed) return;
                Vector d = e.GetPosition(o) - batDau.Value;
                if (Math.Abs(d.X) < SystemParameters.MinimumHorizontalDragDistance && Math.Abs(d.Y) < SystemParameters.MinimumVerticalDragDistance) return;
                batDau = null;
                o.Opacity = 0.5;
                DragDrop.DoDragDrop(o, new DataObject("ohta-cot", c.Ten), DragDropEffects.Move);
                o.Opacity = 1;
            };
            o.DragOver += (s, e) =>
            {
                string tu = e.Data.GetData("ohta-cot") as string;
                int a = cots.FindIndex(x => x.Ten == tu);
                e.Effects = a < 0 || a == i ? DragDropEffects.None : DragDropEffects.Move;
                o.BorderBrush = e.Effects == DragDropEffects.None ? Brushes.Transparent : _mau;
                o.BorderThickness = a < i ? new Thickness(0, 0, 3, 0) : new Thickness(3, 0, 0, 0);
                e.Handled = true;
            };
            o.DragLeave += (s, e) => o.BorderBrush = Brushes.Transparent;
            o.Drop += (s, e) =>
            {
                o.BorderBrush = Brushes.Transparent;
                List<string> moi = BangDon.DoiCho(cots.Select(x => x.Ten).ToList(), e.Data.GetData("ohta-cot") as string, c.Ten);
                if (moi == null) return;
                CaiDatTeams.Ghi("cot_hien_" + _tab[6], string.Join("\n", moi));
                double ngang = _cuonBangNgang?.HorizontalOffset ?? 0;
                Dispatcher.BeginInvoke(new Action(() => { VeDon(); _cuonBangNgang?.ScrollToHorizontalOffset(ngang); }));
            };
            return o;
        }

        private UIElement VeBang(List<DonTeams> loc)
        {
            List<CotList> cots = CotHien();
            var tieu = HangBang(cots, KieuTeams.Mau("#F1F5F9"));
            for (int i = 0; i < cots.Count; i++)
                DatO(tieu, OTieuDe(cots, i), i + 1);
            var tatCa = new CheckBox { IsChecked = loc.Count > 0 && loc.All(d => _chon.Contains(d.Id)), HorizontalAlignment = HorizontalAlignment.Center,
                                       VerticalAlignment = VerticalAlignment.Center, ToolTip = "Chọn / bỏ chọn mọi đơn đang hiện" };
            void ChonHet(bool co)
            {
                _dongBoChon = true;
                foreach (DonTeams d in loc) { if (co) _chon.Add(d.Id); else _chon.Remove(d.Id); }
                foreach (CheckBox o in _oChon.Values) o.IsChecked = _chon.Contains((string)o.Tag);
                _dongBoChon = false;
                CapNhatThanhNhanh();
            }
            tatCa.Checked += (s, e) => ChonHet(true);
            tatCa.Unchecked += (s, e) => ChonHet(false);
            DatO(tieu, tatCa, 0);
            var tieuBoc = new Border { BorderBrush = KieuTeams.VienDam, BorderThickness = new Thickness(0, 0, 0, 1), Child = tieu };

            var bang = new StackPanel { HorizontalAlignment = HorizontalAlignment.Left };
            _oChon.Clear();

            DateTime homNay = DateTime.Today;
            int daVe = 0;
            foreach (var nhom in BangDon.NhomTheoHan(loc))
            {
                string khoa = nhom.Key?.ToString("dd/MM/yyyy") ?? "";
                bool dong = _nhomDong.Contains(khoa);
                bool quaHan = nhom.Key != null && nhom.Key.Value.Date < homNay;
                bool homNayNhom = nhom.Key != null && nhom.Key.Value.Date == homNay;
                Brush mauNhom = KieuTeams.Mau(quaHan ? "#E11D48" : homNayNhom ? "#D97706" : "#4F46E5");

                var hangDau = new StackPanel { Orientation = Orientation.Horizontal, VerticalAlignment = VerticalAlignment.Center };
                UIElement icCh = KieuTeams.Icon(dong ? Ic.ChevronRight : Ic.ChevronDown, KieuTeams.ChuPhu, 13, 2);
                if (icCh is FrameworkElement feCh) feCh.Margin = new Thickness(0, 0, 7, 0);
                hangDau.Children.Add(icCh);
                hangDau.Children.Add(new TextBlock
                {
                    Text = "HẠN HOÀN THÀNH: " + (khoa.Length == 0 ? "Chưa được gán" : khoa),
                    FontWeight = FontWeights.SemiBold, FontSize = 11.5, Foreground = KieuTeams.ChuChinh, VerticalAlignment = VerticalAlignment.Center,
                });
                hangDau.Children.Add(new Border
                {
                    Background = KieuTeams.Mau("#E2E8F0"), CornerRadius = new CornerRadius(9), Padding = new Thickness(7, 1, 7, 1), Margin = new Thickness(8, 0, 0, 0),
                    Child = new TextBlock { Text = nhom.Count().ToString(), FontSize = 10.5, FontWeight = FontWeights.SemiBold, Foreground = KieuTeams.Mau("#334E68") },
                });
                var dau = new Border
                {
                    Background = KieuTeams.Mau("#F8FAFC"), BorderBrush = mauNhom, BorderThickness = new Thickness(4, 0, 0, 0),
                    Padding = new Thickness(10, 6, 10, 6), Margin = new Thickness(0, daVe == 0 ? 0 : 8, 0, 0),
                    Cursor = Cursors.Hand, Child = hangDau,
                };
                dau.MouseLeftButtonUp += (s, e) =>
                {
                    double doc = _cuonBangDoc?.VerticalOffset ?? 0;
                    if (!_nhomDong.Remove(khoa)) _nhomDong.Add(khoa);
                    VeDon();
                    _cuonBangDoc?.ScrollToVerticalOffset(doc);
                };
                bang.Children.Add(dau);
                if (dong) continue;

                foreach (DonTeams d in nhom.OrderBy(x => x.Title))
                {
                    if (daVe >= DongToiDa) break;
                    string mau = BangDon.MauDong(d, homNay);
                    Brush nen = KieuTeams.Mau(mau == "hong" ? "#FFE4E8" : mau == "do" ? "#FEE2E2" : mau == "vang" ? "#FEF3C7" : mau == "xanh" ? "#E0F2FE" : "#FFFFFF");
                    var h = HangBang(cots, nen);
                    h.MinHeight = 34;
                    if (d.CuaToi(_toiTen)) DatO(h, new Border { Background = _mau, Width = 4, HorizontalAlignment = HorizontalAlignment.Left }, 0);
                    var chon = new CheckBox { IsChecked = _chon.Contains(d.Id), Tag = d.Id, HorizontalAlignment = HorizontalAlignment.Center, VerticalAlignment = VerticalAlignment.Center };
                    chon.Checked += (s, e) => { _chon.Add(d.Id); if (!_dongBoChon) CapNhatThanhNhanh(); };
                    chon.Unchecked += (s, e) => { _chon.Remove(d.Id); if (!_dongBoChon) CapNhatThanhNhanh(); };
                    _oChon[d.Id] = chon;
                    DatO(h, chon, 0);
                    for (int i = 0; i < cots.Count; i++)
                    {
                        FrameworkElement o = O(cots[i], d);
                        o.Margin = new Thickness(7, 5, 7, 5);
                        DatO(h, new Border { ClipToBounds = true, Child = o }, i + 1);
                    }
                    var rowBoc = new Border { BorderBrush = KieuTeams.Mau("#E2E8F0"), BorderThickness = new Thickness(0, 0, 0, 1), Child = h, Cursor = Cursors.Hand };
                    rowBoc.MouseEnter += (s, e) => h.Opacity = 0.88;
                    rowBoc.MouseLeave += (s, e) => h.Opacity = 1.0;
                    rowBoc.MouseLeftButtonUp += (s, e) => HienChiTiet(d);
                    rowBoc.ContextMenu = MenuDon(d);
                    bang.Children.Add(rowBoc);
                    daVe++;
                }
            }
            if (loc.Count == 0)
                bang.Children.Add(new TextBlock { Text = "Không có đơn nào khớp bộ lọc hiện tại.", Foreground = KieuTeams.ChuPhu, Margin = new Thickness(16, 20, 16, 20) });
            if (daVe >= DongToiDa)
                bang.Children.Add(new TextBlock { Text = "Chỉ hiện " + DongToiDa + " dòng đầu — lọc theo nhân viên hoặc thu gọn nhóm để xem các đơn khác.",
                                                  Foreground = KieuTeams.Mau("#B42318"), Margin = new Thickness(10, 8, 10, 8) });

            _cuonBangDoc = new ScrollViewer
            {
                Content = bang,
                VerticalScrollBarVisibility = ScrollBarVisibility.Auto,
                HorizontalScrollBarVisibility = ScrollBarVisibility.Disabled,
            };
            var luoiBang = new Grid();
            luoiBang.RowDefinitions.Add(new RowDefinition { Height = GridLength.Auto });
            luoiBang.RowDefinitions.Add(new RowDefinition { Height = new GridLength(1, GridUnitType.Star) });
            Grid.SetRow(_cuonBangDoc, 1);
            luoiBang.Children.Add(tieuBoc);
            luoiBang.Children.Add(_cuonBangDoc);

            _cuonBangNgang = new ScrollViewer
            {
                Content = luoiBang,
                HorizontalScrollBarVisibility = ScrollBarVisibility.Auto,
                VerticalScrollBarVisibility = ScrollBarVisibility.Disabled,
            };
            return new Border
            {
                Background = Brushes.White,
                BorderBrush = KieuTeams.Vien,
                BorderThickness = new Thickness(1),
                CornerRadius = new CornerRadius(7),
                ClipToBounds = true,
                Child = _cuonBangNgang,
            };
        }

        /// <summary>
        /// ☰ Cột: tích cột muốn hiện và sắp thứ tự bằng ▲ ▼ (cột đang hiện ở đầu, đúng thứ tự trên bảng),
        /// nhớ riêng từng danh sách.
        /// </summary>
        private void ChonCot()
        {
            List<CotList> hien = CotHien();
            var hop = hien.Concat(_cots.Where(c => !hien.Contains(c)))
                          .Select(c => new CheckBox { Content = c.TieuDe, Tag = c.Ten, IsChecked = hien.Contains(c), VerticalAlignment = VerticalAlignment.Center })
                          .ToList();
            var ds = new StackPanel();
            void Ve()
            {
                ds.Children.Clear();
                for (int i = 0; i < hop.Count; i++)
                {
                    int vt = i;
                    var hang = new DockPanel { Margin = new Thickness(0, 1, 0, 1) };
                    Button Doi(string chu, int buoc, bool duoc)
                    {
                        var b = new Button { Content = chu, Width = 26, Height = 22, Margin = new Thickness(0, 0, 3, 0), IsEnabled = duoc, Padding = new Thickness(0),
                                             ToolTip = buoc < 0 ? "Đưa lên (sang trái trên bảng)" : "Đưa xuống (sang phải trên bảng)" };
                        b.Click += (s, e) =>
                        {
                            CheckBox h = hop[vt];
                            hop.RemoveAt(vt);
                            hop.Insert(vt + buoc, h);
                            Ve();
                        };
                        return b;
                    }
                    var len = Doi("▲", -1, vt > 0);
                    var xuong = Doi("▼", 1, vt < hop.Count - 1);
                    DockPanel.SetDock(len, Dock.Left);
                    DockPanel.SetDock(xuong, Dock.Left);
                    hang.Children.Add(len);
                    hang.Children.Add(xuong);
                    (hop[vt].Parent as Panel)?.Children.Remove(hop[vt]);
                    hang.Children.Add(hop[vt]);
                    ds.Children.Add(hang);
                }
            }
            Ve();
            var w = new Window
            {
                Title = "Chọn và sắp xếp cột", Width = 380, Height = 600, WindowStartupLocation = WindowStartupLocation.CenterOwner,
                Owner = Window.GetWindow(this), ShowInTaskbar = false, Background = KieuTeams.Nen, FontFamily = KieuTeams.Font,
            };
            var nut = new StackPanel { Orientation = Orientation.Horizontal, HorizontalAlignment = HorizontalAlignment.Right, Margin = new Thickness(0, 8, 0, 0) };
            nut.Children.Add(KieuTeams.Nut("Mặc định", _mau, (s, e) => { CaiDatTeams.Ghi("cot_hien_" + _tab[6], ""); w.Close(); VeDon(); }, chinh: false));
            nut.Children.Add(KieuTeams.Nut("Huỷ", _mau, (s, e) => w.Close(), chinh: false));
            nut.Children.Add(KieuTeams.Nut("Lưu", _mau, (s, e) =>
            {
                var chon = hop.Where(h => h.IsChecked == true).Select(h => (string)h.Tag).ToList();
                if (chon.Count == 0) return;
                CaiDatTeams.Ghi("cot_hien_" + _tab[6], string.Join("\n", chon));
                w.Close();
                VeDon();
            }));
            var goc = new DockPanel { Margin = new Thickness(12) };
            DockPanel.SetDock(nut, Dock.Bottom);
            goc.Children.Add(nut);
            goc.Children.Add(new ScrollViewer { Content = ds, VerticalScrollBarVisibility = ScrollBarVisibility.Auto });
            w.Content = goc;
            w.ShowDialog();
        }

        private DonTeams _chiTietDon;
        private string _chiTietDangSua;
        private Border _chiTietTopBar;
        private StackPanel _chiTietFormPanel;
        private WrapPanel _chiTietTepPanel;
        private string _vanTayTepChiTiet;
        private sealed class TrangThaiChuoiChiTiet
        {
            public Grid Khung;
            public HoiThoai Kenh, Chuoi;
            public ScrollViewer Cuon;
            public StackPanel DsTin;
            public string VanTayTin;
            public Func<bool> DangSoan;
        }
        private readonly List<TrangThaiChuoiChiTiet> _chiTietChuoi = new List<TrangThaiChuoiChiTiet>();

        /// <summary>
        /// Chi tiết đơn khoa học 2 cột độc lập + thanh tóm tắt đầu trang:
        /// bên trái là Tệp đính kèm (hỗ trợ kéo thả &amp; Thêm tệp) + form OHTA COMPANY / OFT BY OHTA;
        /// bên phải là Trao đổi trên Teams giãn trọn chiều cao, hỗ trợ dán ảnh / đính kèm / kéo thả tệp.
        /// </summary>
        private void HienChiTiet(DonTeams d, string thongBao = null, string dangSua = null)
        {
            _oDanhSach = false;
            XoaTrangThaiChiTiet();
            _chiTietDon = d;
            _chiTietDangSua = dangSua;
            _cuonBangDoc = null;
            _cuonBangNgang = null;
            Tach(_trangThai);
            Tach(_caDaXong);
            Tach(_cuaToi);
            Tach(_tuLamMoiCheck);
            Tach(_nhanVien);
            Tach(_timKhung);
            Tach(_thanhNhanh);
            CapNhatHeaderDuongDan();
            BaoTrangThai("");

            _chiTietTopBar = new Border
            {
                Background = Brushes.White, BorderBrush = KieuTeams.Vien, BorderThickness = new Thickness(0, 0, 0, 1),
                Padding = new Thickness(12, 8, 12, 8), Child = TaoTopDockChiTiet(d),
            };

            // 2 cột cuộn độc lập, ngăn bởi GridSplitter
            var traiStack = new StackPanel { Margin = new Thickness(0, 0, 4, 0) };
            int phien = _phienChiTiet;
            _tenTepDon.Clear();
            traiStack.Children.Add(KhoiTep(d, phien));
            _chiTietFormPanel = new StackPanel();
            VeFormChiTiet(_chiTietFormPanel, d, dangSua);
            traiStack.Children.Add(_chiTietFormPanel);

            var cuonTrai = new ScrollViewer { Content = traiStack, VerticalScrollBarVisibility = ScrollBarVisibility.Auto, HorizontalScrollBarVisibility = ScrollBarVisibility.Disabled };
            Border phaiChat = KhoiChat(d, phien);

            var hai = new Grid { Margin = new Thickness(12, 10, 12, 10) };
            hai.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(0.48, GridUnitType.Star), MinWidth = 340 });
            hai.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(6) });
            hai.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(0.52, GridUnitType.Star), MinWidth = 360 });
            var chiaHai = new GridSplitter { Width = 6, HorizontalAlignment = HorizontalAlignment.Stretch, Background = Brushes.Transparent, ResizeBehavior = GridResizeBehavior.PreviousAndNext, ToolTip = "Kéo để đổi rộng form và chat" };
            Grid.SetColumn(chiaHai, 1);
            Grid.SetColumn(phaiChat, 2);
            hai.Children.Add(cuonTrai);
            hai.Children.Add(chiaHai);
            hai.Children.Add(phaiChat);

            var root = new Grid();
            root.RowDefinitions.Add(new RowDefinition { Height = GridLength.Auto });
            root.RowDefinitions.Add(new RowDefinition { Height = GridLength.Auto });
            root.RowDefinitions.Add(new RowDefinition { Height = new GridLength(1, GridUnitType.Star) });
            root.Children.Add(_chiTietTopBar);
            if (!string.IsNullOrEmpty(thongBao))
            {
                var banner = new Border
                {
                    Background = KieuTeams.Mau("#ECFDF5"), BorderBrush = KieuTeams.Mau("#A7F3D0"), BorderThickness = new Thickness(1),
                    CornerRadius = new CornerRadius(6), Padding = new Thickness(12, 7, 12, 7), Margin = new Thickness(12, 8, 12, 0),
                    Child = new TextBlock { Text = thongBao, Foreground = KieuTeams.Mau("#065F46"), TextWrapping = TextWrapping.Wrap, FontSize = 12 },
                };
                Grid.SetRow(banner, 1);
                root.Children.Add(banner);
            }
            Grid.SetRow(hai, 2);
            root.Children.Add(hai);

            _khungChinh.Content = root;
            CapNhatAi();
        }

        private DockPanel TaoTopDockChiTiet(DonTeams d)
        {
            var topDock = new DockPanel();
            WrapPanel nut = NutChiTiet(d);
            DockPanel.SetDock(nut, Dock.Right);
            topDock.Children.Add(nut);

            var traiTop = new WrapPanel { VerticalAlignment = VerticalAlignment.Center };
            var back = KieuTeams.NutIcon("Danh sách", Ic.Back, _mau, (s, e) => VeDon(), chinh: false);
            back.Margin = new Thickness(0, 2, 10, 2);
            traiTop.Children.Add(back);
            traiTop.Children.Add(new TextBlock
            {
                Text = d.Title, FontSize = 17, FontWeight = FontWeights.Bold, Foreground = KieuTeams.ChuChinh,
                VerticalAlignment = VerticalAlignment.Center, Margin = new Thickness(0, 0, 10, 0),
            });
            string ttChu = !string.IsNullOrEmpty(d.TrangThai) ? d.TrangThai : d.StatusJp;
            if (!string.IsNullOrEmpty(ttChu))
            {
                var mauTt = BangDon.MauTrangThai(ttChu.Split(',')[0].Trim());
                traiTop.Children.Add(new Border
                {
                    Background = KieuTeams.Mau(mauTt?.Nen ?? "#EEF2FF"),
                    BorderBrush = KieuTeams.Mau("#33000000"), BorderThickness = new Thickness(1),
                    CornerRadius = new CornerRadius(11), Padding = new Thickness(9, 2, 9, 2),
                    Margin = new Thickness(0, 2, 8, 2), VerticalAlignment = VerticalAlignment.Center,
                    Child = new TextBlock { Text = ttChu, FontSize = 11.5, FontWeight = FontWeights.SemiBold, Foreground = KieuTeams.Mau(mauTt?.Chu ?? "#3F46B5") },
                });
            }
            if (d.Han != null)
            {
                bool tre = !d.DaXong && d.Han.Value.Date < DateTime.Today;
                traiTop.Children.Add(new Border
                {
                    Background = KieuTeams.Mau(tre ? "#FFE4E8" : "#F1F5F9"),
                    BorderBrush = KieuTeams.Mau(tre ? "#FECDD3" : "#CBD2D9"), BorderThickness = new Thickness(1),
                    CornerRadius = new CornerRadius(11), Padding = new Thickness(9, 2, 9, 2),
                    Margin = new Thickness(0, 2, 8, 2), VerticalAlignment = VerticalAlignment.Center,
                    Child = new TextBlock { Text = "Hạn: " + d.Han.Value.ToString("dd/MM/yyyy"), FontSize = 11.5, FontWeight = FontWeights.Medium, Foreground = KieuTeams.Mau(tre ? "#B42318" : "#334E68") },
                });
            }
            if (!string.IsNullOrEmpty(d.TrienKhai))
                traiTop.Children.Add(new TextBlock { Text = "TK: " + d.TrienKhai, FontSize = 11.5, Foreground = KieuTeams.ChuPhu, VerticalAlignment = VerticalAlignment.Center, Margin = new Thickness(0, 2, 10, 2) });
            if (!string.IsNullOrEmpty(d.Check))
                traiTop.Children.Add(new TextBlock { Text = "Check: " + d.Check, FontSize = 11.5, Foreground = KieuTeams.ChuPhu, VerticalAlignment = VerticalAlignment.Center, Margin = new Thickness(0, 2, 0, 2) });
            topDock.Children.Add(traiTop);
            return topDock;
        }

        private void VeFormChiTiet(StackPanel formPanel, DonTeams d, string dangSua)
        {
            if (formPanel == null) return;
            formPanel.Children.Clear();
            bool anOTrong = CaiDatTeams.Doc("an_o_trong") == "1";
            bool sua = !string.IsNullOrEmpty(d.ETag);
            List<CotList> cots = _cots.Count > 0 ? _cots
                : d.TatCa.Select(kv => new CotList { Ten = kv.Key, TieuDe = kv.Key, Loai = "khac" }).ToList();
            bool daGanNutAn = false;
            foreach (string phan in new[] { BangDon.PhanNhat, BangDon.PhanViet })
            {
                var cotPhan = cots.Where(c => BangDon.PhanForm(c) == phan).ToList();
                if (anOTrong)
                    cotPhan = cotPhan.Where(c => c.Ten == "Title" || c.Ten == dangSua
                        || (d.TatCa.FirstOrDefault(kv => kv.Key == c.TieuDe).Value ?? "").Length > 0).ToList();
                if (cotPhan.Count == 0 && daGanNutAn) continue;

                var khoi = new StackPanel();
                var tdHang = new DockPanel { Margin = new Thickness(0, 0, 0, 10) };
                if (!daGanNutAn)
                {
                    daGanNutAn = true;
                    var cbAn = new CheckBox { Content = "Ẩn ô trống", IsChecked = anOTrong, VerticalAlignment = VerticalAlignment.Center, FontSize = 11.5, Foreground = KieuTeams.ChuPhu };
                    cbAn.Click += (s, e) => { CaiDatTeams.Ghi("an_o_trong", cbAn.IsChecked == true ? "1" : ""); VeFormChiTiet(formPanel, _chiTietDon ?? d, dangSua); };
                    DockPanel.SetDock(cbAn, Dock.Right);
                    tdHang.Children.Add(cbAn);
                }
                tdHang.Children.Add(new TextBlock { Text = phan, FontWeight = FontWeights.Bold, FontSize = 13.5, Foreground = KieuTeams.ChuChinh, VerticalAlignment = VerticalAlignment.Center });
                khoi.Children.Add(tdHang);

                if (cotPhan.Count == 0)
                    khoi.Children.Add(ChuPhu("(Tất cả ô đều trống — bỏ chọn \"Ẩn ô trống\" để nhập.)"));
                else
                {
                    var luoi = new Grid();
                    for (int k = 0; k < 3; k++) luoi.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });
                    for (int i = 0; i < cotPhan.Count; i++)
                    {
                        if (i % 3 == 0) luoi.RowDefinitions.Add(new RowDefinition { Height = GridLength.Auto });
                        FrameworkElement o = OTruong(d, cotPhan[i], sua, cotPhan[i].Ten == dangSua);
                        Grid.SetRow(o, i / 3);
                        Grid.SetColumn(o, i % 3);
                        luoi.Children.Add(o);
                    }
                    khoi.Children.Add(luoi);
                }
                formPanel.Children.Add(KieuTeams.The(khoi));
            }
        }

        // ---------- Tệp đính kèm + chat kèm đơn (tải sau khi form đã hiện) ----------

        private int _phienChiTiet; // tăng mỗi lần vẽ chi tiết: kết quả tải về muộn của trang cũ thì bỏ
        private readonly List<string> _tenTepDon = new List<string>();

        private static TextBlock ChuPhu(string s, bool loi = false) =>
            new TextBlock { Text = s, Foreground = loi ? KieuTeams.Mau("#B42318") : KieuTeams.ChuPhu, TextWrapping = TextWrapping.Wrap };

        private Border KhoiTep(DonTeams d, int phien)
        {
            var ds = new WrapPanel { Margin = new Thickness(0, 2, 0, 0) };
            _chiTietTepPanel = ds;
            Button nutThem = null;
            nutThem = KieuTeams.NutIcon("Thêm tệp…", Ic.Plus, _mau, async (s, e) =>
            {
                var dlg = new Microsoft.Win32.OpenFileDialog { Title = "Chọn tệp đính kèm lên đơn " + d.Title, Multiselect = true };
                if (dlg.ShowDialog(Window.GetWindow(this)) != true || dlg.FileNames.Length == 0) return;
                nutThem.IsEnabled = false;
                try { await ThemTepVaoDonAsync(d, dlg.FileNames, ds, phien); }
                finally { nutThem.IsEnabled = true; }
            }, chinh: false, coIcon: 13);
            nutThem.Margin = new Thickness(0);
            nutThem.Padding = new Thickness(9, 4, 9, 4);
            nutThem.ToolTip = "Tải tệp từ máy lên mục Đính kèm của đơn trên Microsoft Lists (AllSites.Write)";

            var header = new DockPanel { Margin = new Thickness(0, 0, 0, 6) };
            DockPanel.SetDock(nutThem, Dock.Right);
            header.Children.Add(nutThem);
            var td = new StackPanel { Orientation = Orientation.Horizontal, VerticalAlignment = VerticalAlignment.Center };
            UIElement ic = KieuTeams.Icon(Ic.Paperclip, _mau, 15);
            if (ic is FrameworkElement fe) fe.Margin = new Thickness(0, 0, 6, 0);
            td.Children.Add(ic);
            td.Children.Add(new TextBlock { Text = "Tệp đính kèm của đơn", FontWeight = FontWeights.SemiBold, FontSize = 13.5, Foreground = KieuTeams.ChuChinh, VerticalAlignment = VerticalAlignment.Center });
            header.Children.Add(td);

            var p = new StackPanel();
            p.Children.Add(header);
            p.Children.Add(ds);
            p.Children.Add(new TextBlock { Text = "Kéo thả tệp vào khung này hoặc bấm Thêm tệp… để đính kèm trực tiếp lên đơn.", Foreground = KieuTeams.Mau("#7B8794"), FontSize = 10.5, Margin = new Thickness(0, 4, 0, 0) });

            if (!d.CoTep)
            {
                _vanTayTepChiTiet = "";
                ds.Children.Add(ChuPhu("Đơn chưa có tệp đính kèm."));
            }
            else
            {
                ds.Children.Add(ChuPhu("Đang tải danh sách tệp…"));
                _ = TaiTepVaoAsync(ds, d, phien);
            }

            Border the = KieuTeams.The(p);
            the.AllowDrop = true;
            the.DragEnter += (s, e) =>
            {
                bool co = e.Data.GetDataPresent(DataFormats.FileDrop);
                e.Effects = co ? DragDropEffects.Copy : DragDropEffects.None;
                if (co) the.BorderBrush = _mau;
                e.Handled = true;
            };
            the.DragOver += (s, e) =>
            {
                e.Effects = e.Data.GetDataPresent(DataFormats.FileDrop) ? DragDropEffects.Copy : DragDropEffects.None;
                e.Handled = true;
            };
            the.DragLeave += (s, e) => the.BorderBrush = KieuTeams.Vien;
            the.Drop += async (s, e) =>
            {
                the.BorderBrush = KieuTeams.Vien;
                if (!(e.Data.GetData(DataFormats.FileDrop) is string[] files) || files.Length == 0) return;
                await ThemTepVaoDonAsync(d, files.Where(File.Exists), ds, phien);
            };
            return the;
        }

        private async Task ThemTepVaoDonAsync(DonTeams d, IEnumerable<string> duongDans, WrapPanel ds, int phien)
        {
            var dsFile = (duongDans ?? Enumerable.Empty<string>()).Where(f => !string.IsNullOrEmpty(f) && File.Exists(f)).ToList();
            if (dsFile.Count == 0 || _tab == null) return;
            string listUrl = _tab[7], listId = _tab[6];
            try
            {
                if (d.CoTep && _tenTepDon.Count == 0)
                    try
                    {
                        var cu = await GraphTeams.TepCuaDon(listUrl, listId, d.Id, CancellationToken.None);
                        foreach (TepDinhKem x in cu) _tenTepDon.Add(x.Ten);
                    }
                    catch (Exception) { }
                int xong = 0;
                foreach (string f in dsFile)
                {
                    BaoTrangThai("Đang đính kèm tệp (" + (xong + 1) + "/" + dsFile.Count + "): " + Path.GetFileName(f) + "…");
                    TepDinhKem moi = await GraphTeams.ThemTepDon(listUrl, listId, d.Id, f, _tenTepDon, CancellationToken.None);
                    _tenTepDon.Add(moi.Ten);
                    xong++;
                }
                d.CoTep = true;
                BaoTrangThai("Đã đính kèm " + xong + " tệp lên đơn " + d.Title + ".");
                if (phien == _phienChiTiet) await TaiTepVaoAsync(ds, d, phien);
            }
            catch (Exception ex)
            {
                BaoTrangThai("Lỗi đính kèm tệp: " + ex.Message);
                MessageBox.Show("Không đính kèm được tệp lên đơn:\n" + ex.Message, "Tệp đính kèm", MessageBoxButton.OK, MessageBoxImage.Warning);
            }
        }

        private async Task<bool> TaiTepVaoAsync(WrapPanel ds, DonTeams d, int phien, bool imLang = false)
        {
            if (ds == null || _tab == null) return false;
            string listUrl = _tab[7], listId = _tab[6];
            try
            {
                List<TepDinhKem> tep = await GraphTeams.TepCuaDon(listUrl, listId, d.Id, CancellationToken.None);
                if (phien != _phienChiTiet) return false;
                string vanTay = TraoDoi.DauVanTayTep(tep);
                if (imLang && _vanTayTepChiTiet != null && vanTay == _vanTayTepChiTiet) return false;
                _vanTayTepChiTiet = vanTay;
                _tenTepDon.Clear();
                foreach (TepDinhKem x in tep) _tenTepDon.Add(x.Ten);
                d.CoTep = tep.Count > 0;
                ds.Children.Clear();
                if (tep.Count == 0) ds.Children.Add(ChuPhu("Đơn chưa có tệp đính kèm."));
                foreach (TepDinhKem t in tep)
                {
                    Button b = null;
                    b = KieuTeams.NutIcon(t.Ten, Ic.Doc, _mau, async (s, e) =>
                    {
                        b.IsEnabled = false;
                        try { MoNgoai(await GraphTeams.TaiTep(listUrl, d.Id, t, CancellationToken.None)); }
                        catch (Exception ex) { MessageBox.Show("Không tải được " + t.Ten + ":\n" + ex.Message, "Tệp đính kèm", MessageBoxButton.OK, MessageBoxImage.Warning); }
                        finally { b.IsEnabled = true; }
                    }, chinh: false, coIcon: 13);
                    b.Padding = new Thickness(9, 4, 9, 4);
                    b.ToolTip = "Tải về máy và mở";
                    ds.Children.Add(b);
                }
                return true;
            }
            catch (Exception ex)
            {
                if (!imLang && phien == _phienChiTiet) { ds.Children.Clear(); ds.Children.Add(ChuPhu(ex.Message, true)); }
                return false;
            }
        }

        // Ảnh chat đã tải trong phiên (URL → ảnh) — vẽ lại chi tiết / trả lời không tải lại
        private readonly Dictionary<string, System.Windows.Media.Imaging.BitmapImage> _anhChat = new Dictionary<string, System.Windows.Media.Imaging.BitmapImage>();

        /// <summary>Ảnh dán trong tin: hiện thu nhỏ (tải nền), bấm để mở ảnh cỡ thật bằng trình xem ảnh của Windows.</summary>
        private FrameworkElement AnhChat(string url)
        {
            var anh = new Image { MaxHeight = 260, Stretch = Stretch.Uniform, HorizontalAlignment = HorizontalAlignment.Left, Cursor = Cursors.Hand, ToolTip = "Bấm để mở ảnh cỡ thật" };
            var khung = new Border { Margin = new Thickness(0, 4, 0, 2), HorizontalAlignment = HorizontalAlignment.Left, Child = ChuPhu("Đang tải ảnh…") };
            async void Tai()
            {
                try
                {
                    if (!_anhChat.TryGetValue(url, out var bmp))
                    {
                        byte[] b = await GraphTeams.TaiAnhChat(url, CancellationToken.None);
                        bmp = new System.Windows.Media.Imaging.BitmapImage();
                        bmp.BeginInit();
                        bmp.CacheOption = System.Windows.Media.Imaging.BitmapCacheOption.OnLoad;
                        bmp.StreamSource = new MemoryStream(b);
                        bmp.EndInit();
                        bmp.Freeze();
                        _anhChat[url] = bmp;
                    }
                    anh.Source = bmp;
                    khung.Child = anh;
                }
                catch (Exception ex) { khung.Child = ChuPhu("Không tải được ảnh: " + ex.Message.Split('\n')[0], true); }
            }
            anh.MouseLeftButtonUp += (s, e) =>
            {
                try
                {
                    if (!(anh.Source is System.Windows.Media.Imaging.BitmapImage bmp)) return;
                    string f = Path.Combine(Path.GetTempPath(), "OHTA_TOOL", "teams", "chat", "anh_" + Math.Abs(url.GetHashCode()) + ".png");
                    Directory.CreateDirectory(Path.GetDirectoryName(f));
                    var enc = new System.Windows.Media.Imaging.PngBitmapEncoder();
                    enc.Frames.Add(System.Windows.Media.Imaging.BitmapFrame.Create(bmp));
                    using (var ra = File.Create(f)) enc.Save(ra);
                    MoNgoai(f);
                }
                catch (Exception ex) { MessageBox.Show("Không mở được ảnh:\n" + ex.Message, "Chat", MessageBoxButton.OK, MessageBoxImage.Warning); }
            };
            Tai();
            return khung;
        }

        /// <summary>Tệp gửi kèm trong tin: bấm → tải về máy (Graph /shares) rồi mở.</summary>
        private Button NutTepChat(TepDinhKem f)
        {
            Button b = null;
            b = KieuTeams.NutIcon(f.Ten, Ic.Doc, _mau, async (s, e) =>
            {
                b.IsEnabled = false;
                try { MoNgoai(await GraphTeams.TaiTepChat(f, CancellationToken.None)); }
                catch (Exception ex) { MessageBox.Show("Không tải được " + f.Ten + ":\n" + ex.Message, "Chat", MessageBoxButton.OK, MessageBoxImage.Warning); }
                finally { b.IsEnabled = true; }
            }, chinh: false, coIcon: 13);
            b.Padding = new Thickness(9, 4, 9, 4);
            b.ToolTip = "Tải về máy và mở";
            return b;
        }

        /// <summary>
        /// Khung chat bên phải: giãn trọn chiều cao, hỗ trợ nhiều kênh xếp cột ngang,
        /// gõ @ tag người, đính kèm tệp, dán ảnh (Ctrl+V) và kéo thả tệp.
        /// </summary>
        private Border KhoiChat(DonTeams d, int phien)
        {
            var td = new StackPanel { Orientation = Orientation.Horizontal, VerticalAlignment = VerticalAlignment.Center, Margin = new Thickness(0, 0, 0, 8) };
            UIElement ic = KieuTeams.Icon(Ic.Chat, _mau, 16);
            if (ic is FrameworkElement fe) fe.Margin = new Thickness(0, 0, 6, 0);
            td.Children.Add(ic);
            td.Children.Add(new TextBlock { Text = "Trao đổi trên Teams", FontWeight = FontWeights.SemiBold, FontSize = 13.5, Foreground = KieuTeams.ChuChinh });

            List<HoiThoai> cua = TraoDoi.DocHoiThoai(d.HoiThoaiMeta);
            var daDung = new HashSet<HoiThoai>();
            var cot = new List<(HoiThoai Kenh, HoiThoai Chuoi)>();
            foreach (HoiThoai k in TraoDoi.KenhPhoBien(_don).OrderBy(k => k.ChannelId == _tab?[2] ? 0 : 1))
            {
                HoiThoai c = cua.FirstOrDefault(h => !daDung.Contains(h) && h.ChannelId == k.ChannelId && h.TeamInternalId == k.TeamInternalId);
                if (c != null) daDung.Add(c);
                cot.Add((k, c));
            }
            if (_tab != null && cot.All(x => x.Kenh.ChannelId != _tab[2]))
                cot.Insert(0, (new HoiThoai { ChannelId = _tab[2], TeamInternalId = "" }, cua.FirstOrDefault(h => h.ChannelId == _tab[2])));
            foreach (HoiThoai c in cua.Where(h => !daDung.Contains(h) && !cot.Any(x => x.Chuoi == h))) cot.Add((c, c));
            if (DateTime.Now - _lanQuetCuoi > TimeSpan.FromSeconds(30)) QuetChuyenTiep();

            var ngang = new System.Windows.Controls.Primitives.UniformGrid { Rows = 1, Columns = Math.Max(1, cot.Count) };
            for (int i = 0; i < cot.Count; i++)
            {
                var khung = new Grid { Margin = new Thickness(i == 0 ? 0 : 6, 0, i == cot.Count - 1 ? 0 : 6, 0) };
                khung.Children.Add(ChuPhu("Đang tải chat…"));
                ngang.Children.Add(khung);
                var tt = new TrangThaiChuoiChiTiet { Khung = khung, Kenh = cot[i].Kenh, Chuoi = cot[i].Chuoi };
                _chiTietChuoi.Add(tt);
                if (tt.Chuoi != null) _ = TaiChuoiVaoAsync(tt, phien, d);
                else KhungTaoChuoi(tt, d, phien);
            }

            var g = new Grid();
            g.RowDefinitions.Add(new RowDefinition { Height = GridLength.Auto });
            g.RowDefinitions.Add(new RowDefinition { Height = new GridLength(1, GridUnitType.Star) });
            Grid.SetRow(ngang, 1);
            g.Children.Add(td);
            g.Children.Add(ngang);
            Border the = KieuTeams.The(g);
            the.Margin = new Thickness(0);
            return the;
        }

        private TextBlock TieuDeNhom(string ten) =>
            new TextBlock { Text = "Nhóm " + ten, Foreground = _mau, FontWeight = FontWeights.SemiBold, FontSize = 12, Margin = new Thickness(0, 0, 0, 6) };

        private static string CoTep(long bytes) =>
            bytes >= 1024 * 1024 ? (bytes / (1024.0 * 1024.0)).ToString("0.1", System.Globalization.CultureInfo.InvariantCulture) + " MB"
            : Math.Max(1, (int)Math.Ceiling(bytes / 1024.0)) + " KB";

        /// <summary>
        /// Ô soạn tin nhắn chat dùng chung cho Gửi trả lời &amp; Tạo trao đổi:
        /// gõ @ tag người, Ctrl+V dán ảnh chụp màn hình hoặc tệp, kéo thả tệp, nút Đính kèm, dải xem trước tệp/ảnh chờ gửi.
        /// </summary>
        private (UIElement Khung, TextBox O, List<NguoiTag> DaTag, List<byte[]> AnhDan, List<string> TepMay) TaoKhungSoanChat(
            string goiY, string nhanNutGui, Func<TextBox, List<NguoiTag>, List<byte[]>, List<string>, Button, Task> khiGui)
        {
            var anhDan = new List<byte[]>();
            var tepMay = new List<string>();
            var xemTruoc = new WrapPanel { Margin = new Thickness(0, 0, 0, 4), Visibility = Visibility.Collapsed };

            void VeXemTruoc()
            {
                xemTruoc.Children.Clear();
                if (anhDan.Count == 0 && tepMay.Count == 0) { xemTruoc.Visibility = Visibility.Collapsed; return; }
                xemTruoc.Visibility = Visibility.Visible;
                for (int i = 0; i < anhDan.Count; i++)
                {
                    int idx = i;
                    var sp = new StackPanel { Orientation = Orientation.Horizontal, VerticalAlignment = VerticalAlignment.Center };
                    try
                    {
                        var bmp = new System.Windows.Media.Imaging.BitmapImage();
                        bmp.BeginInit();
                        bmp.CacheOption = System.Windows.Media.Imaging.BitmapCacheOption.OnLoad;
                        bmp.StreamSource = new MemoryStream(anhDan[i]);
                        bmp.EndInit();
                        bmp.Freeze();
                        sp.Children.Add(new Image { Source = bmp, MaxHeight = 42, MaxWidth = 76, Stretch = Stretch.Uniform, Margin = new Thickness(0, 0, 5, 0) });
                    }
                    catch (Exception) { sp.Children.Add(new TextBlock { Text = "Ảnh " + (i + 1), FontSize = 11, Margin = new Thickness(0, 0, 5, 0) }); }
                    var xoa = new TextBlock { Text = "✕", FontSize = 11, Cursor = Cursors.Hand, Foreground = KieuTeams.Mau("#B42318"), VerticalAlignment = VerticalAlignment.Center, ToolTip = "Bỏ ảnh này" };
                    xoa.MouseLeftButtonUp += (s, e) => { anhDan.RemoveAt(idx); VeXemTruoc(); };
                    sp.Children.Add(xoa);
                    xemTruoc.Children.Add(new Border
                    {
                        Background = KieuTeams.Mau("#F8FAFC"), BorderBrush = KieuTeams.VienDam, BorderThickness = new Thickness(1),
                        CornerRadius = new CornerRadius(5), Padding = new Thickness(4), Margin = new Thickness(0, 2, 5, 2), Child = sp,
                    });
                }
                for (int i = 0; i < tepMay.Count; i++)
                {
                    int idx = i;
                    string f = tepMay[i];
                    long sz = 0;
                    try { sz = new FileInfo(f).Length; } catch (Exception) { }
                    var sp = new StackPanel { Orientation = Orientation.Horizontal, VerticalAlignment = VerticalAlignment.Center };
                    UIElement ic = KieuTeams.Icon(Ic.Doc, _mau, 12);
                    if (ic is FrameworkElement fe) fe.Margin = new Thickness(0, 0, 4, 0);
                    sp.Children.Add(ic);
                    sp.Children.Add(new TextBlock { Text = Path.GetFileName(f) + " (" + CoTep(sz) + ")", FontSize = 11, MaxWidth = 170, TextTrimming = TextTrimming.CharacterEllipsis, VerticalAlignment = VerticalAlignment.Center, Margin = new Thickness(0, 0, 6, 0) });
                    var xoa = new TextBlock { Text = "✕", FontSize = 11, Cursor = Cursors.Hand, Foreground = KieuTeams.Mau("#B42318"), VerticalAlignment = VerticalAlignment.Center, ToolTip = "Bỏ tệp này" };
                    xoa.MouseLeftButtonUp += (s, e) => { tepMay.RemoveAt(idx); VeXemTruoc(); };
                    sp.Children.Add(xoa);
                    xemTruoc.Children.Add(new Border
                    {
                        Background = KieuTeams.Mau("#F8FAFC"), BorderBrush = KieuTeams.VienDam, BorderThickness = new Thickness(1),
                        CornerRadius = new CornerRadius(5), Padding = new Thickness(6, 3, 6, 3), Margin = new Thickness(0, 2, 5, 2), Child = sp,
                    });
                }
            }

            void ThemTep(IEnumerable<string> dsFile)
            {
                bool doi = false;
                foreach (string f in dsFile ?? Enumerable.Empty<string>())
                {
                    if (string.IsNullOrEmpty(f) || !File.Exists(f)) continue;
                    if (!tepMay.Any(x => string.Equals(x, f, StringComparison.OrdinalIgnoreCase))) { tepMay.Add(f); doi = true; }
                }
                if (doi) VeXemTruoc();
            }

            var o = new TextBox
            {
                AcceptsReturn = true, TextWrapping = TextWrapping.Wrap, MinHeight = 46, MaxHeight = 130,
                VerticalScrollBarVisibility = ScrollBarVisibility.Auto, BorderThickness = new Thickness(0), Background = Brushes.Transparent,
                ToolTip = goiY,
            };
            var nhanGoiY = new TextBlock
            {
                Text = "Nhập tin nhắn, gõ @ để tag, Ctrl+V dán ảnh/tệp, hoặc kéo thả tệp…",
                Foreground = KieuTeams.Mau("#9AA5B1"), FontSize = 11.5, IsHitTestVisible = false,
                TextWrapping = TextWrapping.Wrap, Margin = new Thickness(2, 1, 2, 0),
            };
            o.TextChanged += (s, e) => nhanGoiY.Visibility = string.IsNullOrEmpty(o.Text) ? Visibility.Visible : Visibility.Collapsed;
            List<NguoiTag> daTag = GanGoiYTag(o);

            DataObject.AddPastingHandler(o, (s, e) =>
            {
                try
                {
                    if (Clipboard.ContainsFileDropList())
                    {
                        var sc = Clipboard.GetFileDropList();
                        ThemTep(sc.Cast<string>());
                        e.CancelCommand();
                    }
                    else if (!Clipboard.ContainsText() && Clipboard.ContainsImage())
                    {
                        var bmp = Clipboard.GetImage();
                        if (bmp != null)
                        {
                            var enc = new System.Windows.Media.Imaging.PngBitmapEncoder();
                            enc.Frames.Add(System.Windows.Media.Imaging.BitmapFrame.Create(bmp));
                            using (var ms = new MemoryStream()) { enc.Save(ms); anhDan.Add(ms.ToArray()); }
                            VeXemTruoc();
                        }
                        e.CancelCommand();
                    }
                }
                catch (Exception) { }
            });

            var oGrid = new Grid();
            oGrid.Children.Add(nhanGoiY);
            oGrid.Children.Add(o);

            Button nutGui = null;
            nutGui = KieuTeams.NutIcon(nhanNutGui, Ic.Send, _mau, async (s, e) => await khiGui(o, daTag, anhDan, tepMay, nutGui));
            nutGui.Margin = new Thickness(0);

            Button nutDinhKem = KieuTeams.NutIcon("Đính kèm", Ic.Paperclip, _mau, (s, e) =>
            {
                var dlg = new Microsoft.Win32.OpenFileDialog { Title = "Chọn tệp gửi lên hội thoại Teams", Multiselect = true };
                if (dlg.ShowDialog(Window.GetWindow(this)) == true) ThemTep(dlg.FileNames);
            }, chinh: false, coIcon: 13.5);
            nutDinhKem.Margin = new Thickness(0);
            nutDinhKem.Padding = new Thickness(9, 5, 9, 5);
            nutDinhKem.ToolTip = "Đính kèm tệp từ máy (hoặc Ctrl+V dán ảnh / kéo thả tệp vào khung này)";

            var hangNut = new DockPanel { Margin = new Thickness(0, 6, 0, 0) };
            DockPanel.SetDock(nutGui, Dock.Right);
            DockPanel.SetDock(nutDinhKem, Dock.Left);
            hangNut.Children.Add(nutGui);
            hangNut.Children.Add(nutDinhKem);

            var benTrong = new StackPanel();
            benTrong.Children.Add(xemTruoc);
            benTrong.Children.Add(oGrid);
            benTrong.Children.Add(hangNut);

            var vien = new Border
            {
                Background = Brushes.White, BorderBrush = KieuTeams.VienDam, BorderThickness = new Thickness(1),
                CornerRadius = new CornerRadius(7), Padding = new Thickness(8), Margin = new Thickness(0, 8, 0, 0),
                AllowDrop = true, Child = benTrong,
            };
            vien.DragEnter += (s, e) =>
            {
                bool co = e.Data.GetDataPresent(DataFormats.FileDrop);
                e.Effects = co ? DragDropEffects.Copy : DragDropEffects.None;
                if (co) vien.BorderBrush = _mau;
                e.Handled = true;
            };
            vien.DragOver += (s, e) => { e.Effects = e.Data.GetDataPresent(DataFormats.FileDrop) ? DragDropEffects.Copy : DragDropEffects.None; e.Handled = true; };
            vien.DragLeave += (s, e) => vien.BorderBrush = KieuTeams.VienDam;
            vien.Drop += (s, e) =>
            {
                vien.BorderBrush = KieuTeams.VienDam;
                if (e.Data.GetData(DataFormats.FileDrop) is string[] files) ThemTep(files);
            };
            return (vien, o, daTag, anhDan, tepMay);
        }

        private void VeDanhSachTin(StackPanel ds, List<TinNhan> tin, bool laNguon, DonTeams d)
        {
            ds.Children.Clear();
            foreach (TinNhan t in tin)
            {
                bool cuaMinh = !string.IsNullOrEmpty(_toiTen) && string.Equals(t.Nguoi, _toiTen, StringComparison.OrdinalIgnoreCase);
                var tinStack = new StackPanel();
                var dauTin = new DockPanel { Margin = new Thickness(0, 0, 0, 2) };
                var gio = new TextBlock { Text = t.Luc?.ToString("dd/MM HH:mm") ?? "", FontSize = 10.5, Foreground = KieuTeams.Mau("#7B8794"), VerticalAlignment = VerticalAlignment.Center };
                DockPanel.SetDock(gio, Dock.Right);
                dauTin.Children.Add(gio);
                dauTin.Children.Add(new TextBlock { Text = t.Nguoi, FontWeight = FontWeights.SemiBold, FontSize = 11.5, Foreground = cuaMinh ? _mau : KieuTeams.ChuChinh });
                tinStack.Children.Add(dauTin);
                if (t.Chu.Length > 0)
                    tinStack.Children.Add(new TextBox { Text = t.Chu, IsReadOnly = true, BorderThickness = new Thickness(0), Background = Brushes.Transparent, TextWrapping = TextWrapping.Wrap, Foreground = KieuTeams.ChuChinh });
                foreach (string url in t.Anh) tinStack.Children.Add(AnhChat(url));
                if (t.Tep.Count > 0)
                {
                    var tep = new WrapPanel { Margin = new Thickness(0, 4, 0, 0) };
                    foreach (TepDinhKem f in t.Tep) tep.Children.Add(NutTepChat(f));
                    tinStack.Children.Add(tep);
                }
                var oTin = new Border
                {
                    Child = tinStack,
                    Background = KieuTeams.Mau(cuaMinh ? "#EEF2FF" : "#F8FAFC"),
                    BorderBrush = KieuTeams.Mau(cuaMinh ? "#C7D2FE" : "#E2E8F0"),
                    BorderThickness = new Thickness(1),
                    CornerRadius = new CornerRadius(7),
                    Padding = new Thickness(10, 7, 10, 7),
                    Margin = new Thickness(0, 0, 0, 6),
                };
                if (laNguon && t.LaTinNguoi) { TinNhan tinNay = t; oTin.ContextMenu = MenuChuyen("Chuyển tiếp tin này sang kênh đơn", () => ChuyenTay(d, new List<TinNhan> { tinNay })); }
                ds.Children.Add(oTin);
            }
        }

        private async Task TaiChuoiVaoAsync(TrangThaiChuoiChiTiet tt, int phien, DonTeams d)
        {
            Grid khung = tt.Khung;
            HoiThoai h = tt.Chuoi;
            try
            {
                var kq = await GraphTeams.TaiChuoi(h, CancellationToken.None);
                if (phien != _phienChiTiet) return;
                khung.Children.Clear();
                khung.RowDefinitions.Clear();
                if (kq == null) { khung.Children.Add(ChuPhu("Chuỗi chat nằm ở nhóm Teams bạn chưa tham gia.")); return; }
                khung.RowDefinitions.Add(new RowDefinition { Height = GridLength.Auto });
                khung.RowDefinitions.Add(new RowDefinition { Height = new GridLength(1, GridUnitType.Star) });
                khung.RowDefinitions.Add(new RowDefinition { Height = GridLength.Auto });

                var tieuDe = TieuDeNhom(kq.Value.NhomTen);
                bool laNguon = KenhChuyen()?.Nguon is HoiThoai ng && ng.ChannelId == h.ChannelId && ng.TeamInternalId == h.TeamInternalId;
                if (laNguon)
                {
                    tieuDe.ToolTip = "Chuột phải: chuyển tiếp cả chuỗi sang kênh có tab đơn";
                    tieuDe.ContextMenu = MenuChuyen("Chuyển tiếp cả chuỗi sang kênh đơn", () => ChuyenTay(d, kq.Value.Tin.Where(x => x.LaTinNguoi).ToList()));
                }
                khung.Children.Add(tieuDe);

                var ds = new StackPanel { Margin = new Thickness(0, 0, 6, 0) };
                VeDanhSachTin(ds, kq.Value.Tin, laNguon, d);
                var sv = new ScrollViewer { Content = ds, VerticalScrollBarVisibility = ScrollBarVisibility.Auto, HorizontalScrollBarVisibility = ScrollBarVisibility.Disabled };
                bool daCuonDau = false;
                sv.Loaded += (s, e) => { if (!daCuonDau) { daCuonDau = true; sv.ScrollToEnd(); } };
                Grid.SetRow(sv, 1);
                khung.Children.Add(sv);

                var (soan, oSoan, _, anhDanSoan, tepMaySoan) = TaoKhungSoanChat(
                    "Trả lời trong chuỗi hội thoại — gõ @ tag người, Ctrl+V dán ảnh hoặc đính kèm tệp",
                    "Gửi trả lời",
                    async (o, daTag, anhDan, tepMay, gui) =>
                    {
                        if (o.Text.Trim().Length == 0 && anhDan.Count == 0 && tepMay.Count == 0)
                        {
                            BaoTrangThai("Nhập nội dung hoặc đính kèm ảnh/tệp trước khi gửi.");
                            o.Focus();
                            return;
                        }
                        gui.IsEnabled = false;
                        BaoTrangThai("Đang gửi trả lời lên Teams…");
                        try
                        {
                            await GraphTeams.TraLoi(kq.Value.NhomId, h, o.Text, CancellationToken.None, daTag, anhDan, tepMay, d.Title,
                                msg => Dispatcher.Invoke(() => BaoTrangThai(msg)));
                            await Task.Delay(400); // chờ Graph cập nhật trả lời mới trước khi tải lại
                            BaoTrangThai("Đã gửi trả lời vào chuỗi đơn " + d.Title + ".");
                            if (phien != _phienChiTiet) return;
                            tt.Cuon = null;
                            tt.DsTin = null;
                            tt.VanTayTin = null;
                            khung.Children.Clear();
                            khung.RowDefinitions.Clear();
                            khung.Children.Add(ChuPhu("Đã gửi. Đang tải lại chat…"));
                            await TaiChuoiVaoAsync(tt, phien, _chiTietDon ?? d);
                        }
                        catch (Exception ex)
                        {
                            gui.IsEnabled = true;
                            BaoTrangThai("Lỗi gửi trả lời: " + ex.Message);
                            MessageBox.Show("Không gửi được:\n" + ex.Message, "Chat", MessageBoxButton.OK, MessageBoxImage.Warning);
                        }
                    });
                tt.Cuon = sv;
                tt.DsTin = ds;
                tt.VanTayTin = TraoDoi.DauVanTayChuoi(kq.Value.Tin);
                tt.DangSoan = () => oSoan.Text.Trim().Length > 0 || anhDanSoan.Count > 0 || tepMaySoan.Count > 0;
                Grid.SetRow(soan, 2);
                khung.Children.Add(soan);
            }
            catch (Exception ex)
            {
                if (phien == _phienChiTiet)
                {
                    khung.Children.Clear();
                    khung.RowDefinitions.Clear();
                    khung.Children.Add(ChuPhu(ex.Message, true));
                }
            }
        }

        /// <summary>
        /// Gõ "@" trong ô chat → danh sách gợi ý người (danh bạ công ty, bỏ người ẩn ở ⚙, lọc không dấu) ngay dưới ô;
        /// ↑ ↓ chọn, Enter / Tab chèn "@Tên ", Esc đóng, bấm chuột cũng chèn. Trả danh sách người đã chọn (để gửi tag thật).
        /// </summary>
        private List<NguoiTag> GanGoiYTag(TextBox o)
        {
            var daTag = new List<NguoiTag>();
            var ds = new ListBox { MaxHeight = 220, MinWidth = 220, DisplayMemberPath = "Ten" };
            var pop = new System.Windows.Controls.Primitives.Popup
            {
                PlacementTarget = o, Placement = System.Windows.Controls.Primitives.PlacementMode.Bottom, StaysOpen = false, AllowsTransparency = true,
                Child = new Border { Child = ds, Background = Brushes.White, BorderBrush = KieuTeams.Mau("#D0D5DD"), BorderThickness = new Thickness(1) },
            };
            int viTri = -1;
            void Chen()
            {
                if (!(ds.SelectedItem is NguoiTag n) || viTri < 0) return;
                int conTro = o.CaretIndex;
                o.Text = o.Text.Substring(0, viTri) + "@" + n.Ten + " " + o.Text.Substring(conTro);
                o.CaretIndex = viTri + n.Ten.Length + 2;
                if (daTag.All(x => x.Id != n.Id)) daTag.Add(n);
                pop.IsOpen = false;
                o.Focus();
            }
            o.TextChanged += (s, e) =>
            {
                var (vt, tim) = TraoDoi.DoanTag(o.Text, o.CaretIndex);
                viTri = vt;
                if (vt < 0 || _nguoiTag.Count == 0) { pop.IsOpen = false; return; }
                HashSet<string> an = CaiDatTeams.NhanVienAn;
                string k = PhanTichTeams.BoDau(tim);
                var goiY = _nguoiTag.Where(n => !an.Contains(n.Ten) && PhanTichTeams.BoDau(n.Ten).Contains(k)).Take(8).ToList();
                if (goiY.Count == 0) { pop.IsOpen = false; return; }
                ds.ItemsSource = goiY;
                ds.SelectedIndex = 0;
                pop.IsOpen = true;
            };
            o.PreviewKeyDown += (s, e) =>
            {
                if (!pop.IsOpen) return;
                if (e.Key == Key.Down) { ds.SelectedIndex = Math.Min(ds.SelectedIndex + 1, ds.Items.Count - 1); e.Handled = true; }
                else if (e.Key == Key.Up) { ds.SelectedIndex = Math.Max(ds.SelectedIndex - 1, 0); e.Handled = true; }
                else if (e.Key == Key.Enter || e.Key == Key.Tab) { Chen(); e.Handled = true; }
                else if (e.Key == Key.Escape) { pop.IsOpen = false; e.Handled = true; }
            };
            ds.PreviewMouseLeftButtonUp += (s, e) => Chen();
            return daTag;
        }

        // ---------- Chuyển tiếp chat kênh nguồn (OHTA-受注) → kênh có tab đơn (OHTA-日本) ----------

        private readonly System.Windows.Threading.DispatcherTimer _henChuyen = new System.Windows.Threading.DispatcherTimer { Interval = TimeSpan.FromMinutes(5) };
        private bool _dangChuyen;
        private DateTime _lanQuetCuoi = DateTime.MinValue;

        /// <summary>Cặp kênh: đích = kênh có tab danh sách đơn, nguồn = kênh còn lại trong 2 kênh dùng nhiều nhất. Thiếu một → null.</summary>
        private (HoiThoai Nguon, HoiThoai Dich)? KenhChuyen()
        {
            if (_tab == null || _don.Count == 0) return null;
            List<HoiThoai> kenh = TraoDoi.KenhPhoBien(_don);
            HoiThoai dich = kenh.FirstOrDefault(k => k.ChannelId == _tab[2]), nguon = kenh.FirstOrDefault(k => k.ChannelId != _tab[2]);
            return dich == null || nguon == null ? ((HoiThoai, HoiThoai)?)null : (nguon, dich);
        }

        /// <summary>
        /// Tự chuyển tiếp (máy bật ở ⚙): đọc tin mới của kênh nguồn từ mốc, tin thuộc chuỗi của đơn nào thì chuyển sang chuỗi của đơn đó
        /// ở kênh đích (chưa có chuỗi thì tạo). Lặng lẽ: không hỏi, không hộp báo — kết quả / lỗi ghi vào ⚙.
        /// </summary>
        private async void QuetChuyenTiep()
        {
            if (_dangChuyen || !CaiDatTeams.TuChuyenTiep || !(KenhChuyen() is var cap) || cap == null) return;
            _dangChuyen = true;
            _lanQuetCuoi = DateTime.Now;
            DateTime batDau = DateTime.Now;
            try
            {
                var (nguon, dich) = cap.Value;
                var nhomNguon = await GraphTeams.NhomCuaInternal(nguon.TeamInternalId, CancellationToken.None);
                var nhomDich = await GraphTeams.NhomCuaInternal(dich.TeamInternalId, CancellationToken.None);
                if (nhomNguon == null || nhomDich == null) { CaiDatTeams.KetQuaChuyen = batDau.ToString("dd/MM HH:mm") + " — tài khoản chưa vào nhóm nguồn / đích"; return; }
                DateTime moc = CaiDatTeams.MocChuyen ?? DateTime.Today;
                List<TinNhan> tin = await GraphTeams.TinKenhTuMoc(nhomNguon.Value.Id, nguon.ChannelId, moc, CancellationToken.None);
                var donTheoGoc = new Dictionary<string, DonTeams>();
                foreach (DonTeams d in _don)
                    foreach (HoiThoai h in TraoDoi.DocHoiThoai(d.HoiThoaiMeta).Where(x => x.ChannelId == nguon.ChannelId && x.TeamInternalId == nguon.TeamInternalId))
                        donTheoGoc[h.ConvId] = d;
                int so = 0;
                foreach (var chuoi in ChuyenTiep.TinCanChuyen(tin, moc, donTheoGoc.Keys).GroupBy(t => t.GocId))
                    so += await ChuyenTinDon(donTheoGoc[chuoi.Key], chuoi.ToList(), nhomNguon.Value.Ten, dich, nhomDich.Value);
                CaiDatTeams.MocChuyen = batDau.AddMinutes(-2); // lùi 2 phút: tin gửi trong lúc quét không bị sót (trùng thì bỏ qua)
                CaiDatTeams.KetQuaChuyen = batDau.ToString("dd/MM HH:mm") + " — " + so + " tin";
            }
            catch (Exception ex) { CaiDatTeams.KetQuaChuyen = batDau.ToString("dd/MM HH:mm") + " — lỗi: " + ex.Message.Split('\n')[0]; }
            finally { _dangChuyen = false; }
        }

        /// <summary>
        /// Chuyển các tin của một đơn sang chuỗi của đơn ở kênh đích: chưa có chuỗi thì tạo (kèm thẻ Về: đơn); tin đã có bên đích (cùng dòng đầu
        /// + đoạn đầu nội dung) thì bỏ qua; ảnh đăng lại, tệp chép sang thư mục "Chuyển từ &lt;nhóm&gt;/&lt;đơn&gt;" của kênh đích. Trả số tin đã chuyển.
        /// </summary>
        private async Task<int> ChuyenTinDon(DonTeams d, List<TinNhan> tin, string nhomNguonTen, HoiThoai kenhDich, (string Id, string Ten) nhomDich)
        {
            HoiThoai chuoiDich = TraoDoi.DocHoiThoai(d.HoiThoaiMeta).FirstOrDefault(h => h.ChannelId == kenhDich.ChannelId && h.TeamInternalId == kenhDich.TeamInternalId);
            if (chuoiDich == null)
            {
                var (moi, _, sau) = await TaoChuoiChoDon(d, kenhDich, nhomDich.Id, nhomDich.Ten, "Trao đổi chuyển tiếp từ " + nhomNguonTen, null);
                chuoiDich = moi;
                if (sau != null) d = sau;
            }
            List<TinNhan> daCo = (await GraphTeams.TaiChuoi(chuoiDich, CancellationToken.None))?.Tin ?? new List<TinNhan>();
            if (_nguoiTag.Count == 0) // lần quét đầu có thể chạy trước khi danh bạ công ty tải xong
                try { _nguoiTag = (await GraphTeams.NguoiCongTyVaSite(_tab[7], CancellationToken.None)).Tag; }
                catch (Exception) { } // không có danh bạ: chuyển không tag
            List<NguoiTag> tag = ChuyenTiep.NguoiCanTag(d, _cots, _nguoiTag); // người triển khai + người check của đơn
            int so = 0;
            foreach (TinNhan t in tin.OrderBy(x => x.Luc))
            {
                if (ChuyenTiep.DaChuyen(daCo, nhomNguonTen, t)) continue;
                var anh = new List<AnhChuyen>();
                for (int i = 0; i < t.Anh.Count; i++)
                {
                    byte[] b = await GraphTeams.TaiAnhChat(t.Anh[i], CancellationToken.None);
                    anh.Add(new AnhChuyen { TamId = (i + 1).ToString(), Byte = b, LoaiNoiDung = ChuyenTiep.LoaiAnh(b) });
                }
                var tep = new List<TepChuyen>();
                foreach (TepDinhKem f in t.Tep)
                    tep.Add(await GraphTeams.ChepTepSangKenh(nhomDich.Id, kenhDich.ChannelId, ChuyenTiep.ThuMucTep(nhomNguonTen, d.Title), f.Ten,
                                                            await GraphTeams.ByteTepChat(f, CancellationToken.None), CancellationToken.None));
                string body = ChuyenTiep.BodyChuyen(ChuyenTiep.DauChuyen(nhomNguonTen, t), ChuyenTiep.HtmlChuyen(t.Html, t.Anh), anh, tep, tag);
                await GraphTeams.DangTraLoi(nhomDich.Id, chuoiDich, body, CancellationToken.None);
                so++;
            }
            return so;
        }

        /// <summary>Chuột phải vào dòng đơn.</summary>
        private ContextMenu MenuDon(DonTeams d)
        {
            MenuItem Muc(string chu, string ic, RoutedEventHandler bam, bool dam = false)
            {
                var mi = new MenuItem { Header = chu, Icon = KieuTeams.Icon(ic, dam ? _mau : KieuTeams.ChuChinh, 14) };
                if (dam) mi.FontWeight = FontWeights.SemiBold;
                mi.Click += bam;
                return mi;
            }
            var m = new ContextMenu();
            bool trongChon = _chon.Contains(d.Id) && _chon.Count > 1;
            m.Items.Add(Muc("Mở trong phòng AI", Ic.Sparkle, (s, e) => MoPhongAi(d), dam: true));
            m.Items.Add(Muc(trongChon ? "Đưa " + _chon.Count + " đơn đã chọn vào phòng AI" : "Đưa vào phòng AI (đọc khi tới lượt)",
                            Ic.Plus, (s, e) => DuaVaoPhongAi(trongChon ? _don.Where(x => _chon.Contains(x.Id)).ToList() : new List<DonTeams> { d })));
            m.Items.Add(Muc(trongChon ? "Tạo môi trường AI (" + _chon.Count + " đơn đã chọn)" : "Tạo môi trường AI",
                            Ic.FolderPlus, (s, e) => TaoMoiTruongAi(trongChon ? _don.Where(x => _chon.Contains(x.Id)).ToList() : new List<DonTeams> { d })));
            m.Items.Add(new Separator());
            m.Items.Add(Muc("Mở chi tiết đơn", Ic.Doc, (s, e) => HienChiTiet(d)));
            return m;
        }

        private static ContextMenu MenuChuyen(string chu, Action lam)
        {
            var mi = new MenuItem { Header = "↪ " + chu };
            mi.Click += (s, e) => lam();
            var m = new ContextMenu();
            m.Items.Add(mi);
            return m;
        }

        /// <summary>Chuột phải → chuyển tiếp nhanh (không hỏi, không cần bật ⚙): tin đã có bên kia thì bỏ qua; xong vẽ lại chi tiết đơn.</summary>
        private void ChuyenTay(DonTeams d, List<TinNhan> tin)
        {
            if (!(KenhChuyen() is var cap) || cap == null) { BaoTrangThai("Chưa xác định được kênh đích để chuyển tiếp."); return; }
            Chay(async () =>
            {
                BaoTrangThai("Đang chuyển tiếp…");
                var (nguon, dich) = cap.Value;
                var nhomNguon = await GraphTeams.NhomCuaInternal(nguon.TeamInternalId, CancellationToken.None);
                var nhomDich = await GraphTeams.NhomCuaInternal(dich.TeamInternalId, CancellationToken.None);
                if (nhomNguon == null || nhomDich == null) { BaoTrangThai("Tài khoản chưa vào nhóm nguồn / đích."); return; }
                int so = await ChuyenTinDon(d, tin, nhomNguon.Value.Ten, dich, nhomDich.Value);
                DonTeams sau = _don.FirstOrDefault(x => x.Id == d.Id) ?? d;
                HienChiTiet(sau, so == 0 ? "Các tin này đã có ở " + nhomDich.Value.Ten + " rồi." : "Đã chuyển " + so + " tin sang " + nhomDich.Value.Ten + ".");
            });
        }

        /// <summary>Kênh đơn chưa có chuỗi chat: tên nhóm + khung trống + ô soạn kèm đính kèm/dán ảnh + nút Tạo trao đổi.</summary>
        private async void KhungTaoChuoi(TrangThaiChuoiChiTiet tt, DonTeams d, int phien)
        {
            Grid khung = tt.Khung;
            HoiThoai kenh = tt.Kenh;
            try
            {
                (string Id, string Ten)? nhom;
                if (string.IsNullOrEmpty(kenh.TeamInternalId) && _tab != null && kenh.ChannelId == _tab[2])
                {
                    nhom = (_tab[0], _tab[1]);
                    kenh.TeamInternalId = await GraphTeams.InternalCuaNhom(_tab[0], CancellationToken.None) ?? "";
                }
                else
                {
                    nhom = await GraphTeams.NhomCuaInternal(kenh.TeamInternalId, CancellationToken.None);
                }
                if (phien != _phienChiTiet) return;
                khung.Children.Clear();
                khung.RowDefinitions.Clear();
                if (nhom == null) { khung.Children.Add(ChuPhu("Kênh nằm ở nhóm Teams bạn chưa tham gia.")); return; }
                khung.RowDefinitions.Add(new RowDefinition { Height = GridLength.Auto });
                khung.RowDefinitions.Add(new RowDefinition { Height = new GridLength(1, GridUnitType.Star) });
                khung.RowDefinitions.Add(new RowDefinition { Height = GridLength.Auto });

                khung.Children.Add(TieuDeNhom(nhom.Value.Ten));
                var trong = new Border
                {
                    Background = KieuTeams.Mau("#F8FAFC"), BorderBrush = KieuTeams.Vien, BorderThickness = new Thickness(1), CornerRadius = new CornerRadius(7),
                    Child = new TextBlock { Text = "Chưa có trao đổi về đơn " + d.Title + " trong kênh này.\nNhập nội dung hoặc đính kèm tệp/ảnh bên dưới rồi bấm Tạo trao đổi.",
                                            Foreground = KieuTeams.ChuPhu, TextAlignment = TextAlignment.Center, TextWrapping = TextWrapping.Wrap,
                                            VerticalAlignment = VerticalAlignment.Center, Margin = new Thickness(16) },
                };
                Grid.SetRow(trong, 1);
                khung.Children.Add(trong);

                var (soan, oSoan, _, anhDanSoan, tepMaySoan) = TaoKhungSoanChat(
                    "Nội dung tin đầu tiên — gõ @ tag người, Ctrl+V dán ảnh hoặc đính kèm tệp",
                    "Tạo trao đổi",
                    async (o, daTag, anhDan, tepMay, tao) =>
                    {
                        if (o.Text.Trim().Length == 0 && anhDan.Count == 0 && tepMay.Count == 0)
                        {
                            BaoTrangThai("Nhập nội dung hoặc đính kèm ảnh/tệp trước khi tạo trao đổi.");
                            o.Focus();
                            return;
                        }
                        var kem = new List<string>();
                        if (anhDan.Count > 0) kem.Add(anhDan.Count + " ảnh dán");
                        if (tepMay.Count > 0) kem.Add(tepMay.Count + " tệp");
                        string tomTat = (o.Text.Trim().Length > 0 ? o.Text.Trim() : "(không có chữ)")
                                      + (kem.Count > 0 ? "\n[Đính kèm: " + string.Join(", ", kem) + "]" : "");
                        if (MessageBox.Show("Gửi tin mở trao đổi về đơn " + d.Title + " vào nhóm " + nhom.Value.Ten + "?\n\n" + tomTat, "Tạo trao đổi",
                                            MessageBoxButton.OKCancel, MessageBoxImage.Question) != MessageBoxResult.OK) return;
                        string listId = _tab[6];
                        tao.IsEnabled = false;
                        BaoTrangThai("Đang tạo trao đổi…");
                        try
                        {
                            var (_, thongBao, sau) = await TaoChuoiChoDon(d, kenh, nhom.Value.Id, nhom.Value.Ten, o.Text, daTag, anhDan, tepMay,
                                msg => Dispatcher.Invoke(() => BaoTrangThai(msg)));
                            if (_tab?[6] != listId || phien != _phienChiTiet) return;
                            HienChiTiet(sau ?? d, thongBao);
                        }
                        catch (Exception ex)
                        {
                            tao.IsEnabled = true;
                            BaoTrangThai("Lỗi tạo trao đổi: " + ex.Message);
                            MessageBox.Show("Không tạo được trao đổi:\n" + ex.Message, "Chat", MessageBoxButton.OK, MessageBoxImage.Warning);
                        }
                    });
                tt.Cuon = null;
                tt.DsTin = null;
                tt.VanTayTin = null;
                tt.DangSoan = () => oSoan.Text.Trim().Length > 0 || anhDanSoan.Count > 0 || tepMaySoan.Count > 0;
                Grid.SetRow(soan, 2);
                khung.Children.Add(soan);
            }
            catch (Exception ex)
            {
                if (phien == _phienChiTiet)
                {
                    khung.Children.Clear();
                    khung.RowDefinitions.Clear();
                    khung.Children.Add(ChuPhu(ex.Message, true));
                }
            }
        }

        /// <summary>
        /// Tự động làm mới đơn đang mở trong chi tiết (trường form, tệp đính kèm, các chuỗi chat) mà không làm mất ô đang gõ chat.
        /// Nếu quá 3 phút chưa tải danh sách tổng thì đồng bộ ngầm danh sách + dang_lam.json cho tab CAD.
        /// </summary>
        private async void CapNhatChiTietNen(bool imLang = true)
        {
            if (_dangCapNhat || _ban || _chiTietDon == null || _chiTietDangSua != null || _tab == null) return;
            _dangCapNhat = true;
            _lanDongBoCuoi = DateTime.Now;
            DonTeams cu = _chiTietDon;
            int phien = _phienChiTiet;
            string siteId = _tab[5], listId = _tab[6];
            if (!imLang) BaoTrangThai("Đang làm mới chi tiết đơn " + cu.Title + "…");
            try
            {
                bool coDoi = false;
                DonTeams sau = await TaiLaiMotDon(siteId, listId, cu.Id);
                if (phien != _phienChiTiet || _chiTietDon?.Id != cu.Id || _chiTietDangSua != null) return;
                if (sau != null && BangDon.DauVanTayDanhSach(new[] { cu }) != BangDon.DauVanTayDanhSach(new[] { sau }))
                {
                    _chiTietDon = sau;
                    if (_chiTietTopBar != null) _chiTietTopBar.Child = TaoTopDockChiTiet(sau);
                    VeFormChiTiet(_chiTietFormPanel, sau, null);
                    coDoi = true;
                }
                DonTeams donHien = _chiTietDon ?? cu;

                if (_chiTietTepPanel != null)
                    if (await TaiTepVaoAsync(_chiTietTepPanel, donHien, phien, imLang: true))
                        coDoi = true;

                foreach (TrangThaiChuoiChiTiet tt in _chiTietChuoi.ToList())
                {
                    if (phien != _phienChiTiet) return;
                    if (tt.Chuoi != null && tt.DsTin != null && tt.Cuon != null)
                    {
                        var kq = await GraphTeams.TaiChuoi(tt.Chuoi, CancellationToken.None);
                        if (phien != _phienChiTiet || kq == null) continue;
                        string vanTayMoi = TraoDoi.DauVanTayChuoi(kq.Value.Tin);
                        if (vanTayMoi != tt.VanTayTin)
                        {
                            tt.VanTayTin = vanTayMoi;
                            bool oCuoi = tt.Cuon.ScrollableHeight <= 0 || tt.Cuon.VerticalOffset >= tt.Cuon.ScrollableHeight - 24;
                            bool laNguon = KenhChuyen()?.Nguon is HoiThoai ng && ng.ChannelId == tt.Chuoi.ChannelId && ng.TeamInternalId == tt.Chuoi.TeamInternalId;
                            VeDanhSachTin(tt.DsTin, kq.Value.Tin, laNguon, donHien);
                            if (oCuoi)
                            {
                                ScrollViewer sv = tt.Cuon;
                                _ = Dispatcher.BeginInvoke(new Action(() => sv.ScrollToEnd()), System.Windows.Threading.DispatcherPriority.Loaded);
                            }
                            coDoi = true;
                        }
                    }
                    else if (tt.Chuoi != null && tt.DsTin == null && (tt.DangSoan == null || !tt.DangSoan()))
                    {
                        await TaiChuoiVaoAsync(tt, phien, donHien);
                    }
                    else if (tt.Chuoi == null && (tt.DangSoan == null || !tt.DangSoan()))
                    {
                        HoiThoai chuoiMoi = TraoDoi.DocHoiThoai(donHien.HoiThoaiMeta).FirstOrDefault(h =>
                            h.ChannelId == tt.Kenh.ChannelId
                            && (string.IsNullOrEmpty(tt.Kenh.TeamInternalId) || h.TeamInternalId == tt.Kenh.TeamInternalId));
                        if (chuoiMoi != null)
                        {
                            tt.Chuoi = chuoiMoi;
                            await TaiChuoiVaoAsync(tt, phien, donHien);
                            coDoi = true;
                        }
                    }
                }

                if ((DateTime.Now - _lanTaiDanhSachCuoi).TotalMinutes >= 3 && _tab?[6] == listId)
                {
                    var tho = await GraphTeams.TaiList(siteId, listId, CancellationToken.None);
                    var moi = await Task.Run(() => PhanTichTeams.DocToanBo(tho));
                    if (_tab?[6] == listId)
                    {
                        DatDon(tho, moi);
                        _lanTaiDanhSachCuoi = DateTime.Now;
                    }
                }

                if (phien == _phienChiTiet)
                    BaoTrangThai((coDoi ? "Đã tự cập nhật đơn " : "Đã kiểm tra đơn ") + donHien.Title + " (" + DateTime.Now.ToString("HH:mm:ss") + ")" + _loiGhi);
            }
            catch (Exception ex)
            {
                if (!imLang && phien == _phienChiTiet) BaoTrangThai("Không làm mới được chi tiết đơn: " + ex.Message);
            }
            finally
            {
                _dangCapNhat = false;
                if (!GraphTeams.DaCoDangNhap) CapNhatMan();
            }
        }

        /// <summary>
        /// Mở chuỗi mới về đơn trong kênh (tin đầu kèm thẻ "📋 Về: đơn") rồi gắn vào cột ẩn của đơn (giữ chuỗi cũ; đơn vừa bị sửa → đọc lại, ghi lại 1 lần).
        /// Dùng cho nút Tạo trao đổi, GuiLenChuoiDon và tự chuyển tiếp. Hỗ trợ đính kèm ảnh dán &amp; tệp từ máy.
        /// </summary>
        private async Task<(HoiThoai Chuoi, string ThongBao, DonTeams Sau)> TaoChuoiChoDon(DonTeams d, HoiThoai kenh, string nhomId, string nhomTen, string chu, List<NguoiTag> daTag,
                                                                                           IList<byte[]> anhDan = null, IList<string> tepMay = null, Action<string> bao = null)
        {
            string siteId = _tab[5], listId = _tab[6];
            string cotMeta = d.HoiThoaiCot.Length > 0 ? d.HoiThoaiCot : _don.Select(x => x.HoiThoaiCot).FirstOrDefault(x => x.Length > 0);
            if (_tabDon == null)
                try { _tabDon = await GraphTeams.TabDon(_tab[0], _tab[2], _tab[4], _tab[7], CancellationToken.None); }
                catch (InvalidOperationException) { } // không đọc được tab: dùng link SharePoint
            string urlMo = PhanTichTeams.UrlTeamsMoDon(_tabDon, _tab[2], d.Id, d.WebUrl, d.Title);
            var (conv, kieu, loiThe) = await GraphTeams.TaoHoiThoai(nhomId, kenh.ChannelId, chu, d.Title, urlMo, _tabDon?.Id, CancellationToken.None, daTag, anhDan, tepMay, bao);
            string teamInternal = !string.IsNullOrEmpty(kenh.TeamInternalId) ? kenh.TeamInternalId : (await GraphTeams.InternalCuaNhom(nhomId, CancellationToken.None) ?? "");
            var chuoi = new HoiThoai { ConvId = conv, ChannelId = kenh.ChannelId, TeamInternalId = teamInternal };
            string thongBao = "Đã tạo trao đổi trong nhóm " + nhomTen
                + (kieu == "lists" ? " (kèm thẻ Về: " + d.Title + " của Lists)." : kieu == "the" ? " (kèm thẻ 📋 Về: " + d.Title + ")." : " (tin có link tới đơn).")
                + (loiThe.Length > 0 ? "\nTeams không nhận: " + loiThe : "");
            DonTeams moi = d;
            bool daGhiMeta = false;
            if (cotMeta == null)
                thongBao += " Chưa gắn được vào đơn (danh sách chưa có cột chat ẩn) — xem trong kênh.";
            else
            {
                try
                {
                    if (string.IsNullOrEmpty(moi.ETag)) moi = await TaiLaiMotDon(siteId, listId, d.Id) ?? moi;
                    for (int lan = 0; lan < 2; lan++)
                    {
                        var body = new OhtaTool.Plugin.Core.JsonObject();
                        body.Set(cotMeta, TraoDoi.ThemHoiThoai(moi.HoiThoaiMeta, chuoi));
                        try { await GraphTeams.SuaDon(siteId, listId, d.Id, moi.ETag, OhtaTool.Plugin.Core.JsonLite.Serialize(body), CancellationToken.None); daGhiMeta = true; break; }
                        catch (DonDaDoiException) when (lan == 0) { moi = await TaiLaiMotDon(siteId, listId, d.Id) ?? moi; } // người khác vừa sửa: đọc bản mới rồi ghi lại
                    }
                }
                catch (Exception ex)
                {
                    thongBao += "\n⚠ Đã gửi tin lên kênh nhưng chưa gắn được vào cột chat của đơn: " + ex.Message;
                }
            }
            if (!daGhiMeta)
            {
                if (!string.IsNullOrEmpty(teamInternal)) d.HoiThoaiMeta = TraoDoi.ThemHoiThoai(d.HoiThoaiMeta, chuoi);
                return (chuoi, thongBao, d);
            }
            DonTeams sau = null;
            try { sau = await TaiLaiMotDon(siteId, listId, d.Id); }
            catch (Exception) { }
            if (sau == null)
            {
                if (!string.IsNullOrEmpty(teamInternal)) d.HoiThoaiMeta = TraoDoi.ThemHoiThoai(d.HoiThoaiMeta, chuoi);
                sau = d;
            }
            return (chuoi, thongBao, sau);
        }

        private Dictionary<string, string> BangTenNguoi()
        {
            var ten = new Dictionary<string, string>();
            foreach (var kv in _danhBaDu) ten[kv.Key] = kv.Value;
            return ten;
        }

        /// <summary>Đọc lại một đơn từ Teams, thay vào danh sách đang có (ghi dang_lam.json). Không thấy → null.</summary>
        private async Task<DonTeams> TaiLaiMotDon(string siteId, string listId, string id)
        {
            string json = await GraphTeams.TaiMotDon(siteId, listId, id, CancellationToken.None);
            var ten = BangTenNguoi();
            DonTeams sau = PhanTichTeams.DocDon(json, _cots, PhanTichTeams.KhopCot(_cots), x => x != null && ten.TryGetValue(x, out string t) ? t : "#" + x).FirstOrDefault();
            if (sau == null || _tab?[6] != listId) return sau;
            if (_tabDon != null) sau.WebUrl = PhanTichTeams.UrlTeamsMoDon(_tabDon, _tab[2], sau.Id, sau.WebUrl, sau.Title);
            int vt = _don.FindIndex(x => x.Id == id);
            if (vt >= 0) _don[vt] = sau; else _don.Add(sau);
            GhiDangLam();
            return sau;
        }

        /// <summary>Một ô của form: tên cột + hộp giá trị gọn (bấm để sửa) hoặc ô nhập đang mở.</summary>
        private FrameworkElement OTruong(DonTeams d, CotList c, bool choSua, bool dangSua)
        {
            var p = new StackPanel { Margin = new Thickness(0, 0, 12, 10) };
            p.Children.Add(new TextBlock { Text = c.TieuDe, FontWeight = FontWeights.SemiBold, FontSize = 11, Foreground = KieuTeams.ChuPhu, TextWrapping = TextWrapping.Wrap, Margin = new Thickness(0, 0, 0, 4) });
            bool suaDuoc = choSua && c.SuaDuoc;

            if (dangSua && suaDuoc)
            {
                object cu = SuaDon.GiaTriForm(c, d.Tho.TryGetValue(c.Ten, out object tho) ? tho : null);
                var (oNhap, doc) = TaoONhap(c, cu);
                p.Children.Add(oNhap);
                var nut = new StackPanel { Orientation = Orientation.Horizontal, Margin = new Thickness(0, 6, 0, 0) };
                nut.Children.Add(KieuTeams.NutIcon("Lưu", Ic.Check, _mau, (s, e) => LuuMotCot(d, c, cu, doc), coIcon: 13));
                nut.Children.Add(KieuTeams.NutIcon("Huỷ", Ic.Close, _mau, (s, e) => HienChiTiet(d), chinh: false, coIcon: 13));
                p.Children.Add(nut);
                Dispatcher.BeginInvoke(new Action(() => (oNhap as Control ?? FindFirstControl(oNhap))?.Focus()));
                return p;
            }

            string gt = c.Ten == "Title" ? d.Title : d.TatCa.FirstOrDefault(kv => kv.Key == c.TieuDe).Value ?? "";
            FrameworkElement giaTri;
            if (gt.Length == 0)
                giaTri = new TextBlock { Text = suaDuoc ? "Nhập giá trị…" : "—", Foreground = KieuTeams.Mau("#9AA5B1"), FontSize = 11.5 };
            else if (c.Loai == "personOrGroup" || c.Loai == "choice")
            {
                var w = new WrapPanel();
                foreach (string x in BangDon.TachNhan(gt)) w.Children.Add(Nhan(x, c, 360));
                giaTri = w;
            }
            else giaTri = new TextBlock { Text = gt, TextWrapping = TextWrapping.Wrap, FontSize = 12, Foreground = KieuTeams.ChuChinh, FontWeight = c.Ten == "Title" ? FontWeights.SemiBold : FontWeights.Normal };

            var vung = new Border
            {
                Child = giaTri,
                Padding = new Thickness(8, 5, 8, 5),
                CornerRadius = new CornerRadius(5),
                Background = KieuTeams.Mau("#F8FAFC"),
                BorderBrush = KieuTeams.Mau("#E2E8F0"),
                BorderThickness = new Thickness(1),
            };
            if (!suaDuoc) { p.Children.Add(vung); return p; }
            vung.Cursor = Cursors.Hand;
            vung.ToolTip = "Bấm để sửa " + c.TieuDe;
            vung.MouseEnter += (s, e) => { vung.Background = KieuTeams.Mau("#EEF2FF"); vung.BorderBrush = KieuTeams.Mau("#A5B4FC"); };
            vung.MouseLeave += (s, e) => { vung.Background = KieuTeams.Mau("#F8FAFC"); vung.BorderBrush = KieuTeams.Mau("#E2E8F0"); };
            vung.MouseLeftButtonUp += (s, e) => HienChiTiet(d, null, c.Ten);
            p.Children.Add(vung);
            return p;
        }

        private static Control FindFirstControl(DependencyObject goc)
        {
            for (int i = 0; i < VisualTreeHelper.GetChildrenCount(goc); i++)
            {
                DependencyObject con = VisualTreeHelper.GetChild(goc, i);
                if (con is TextBox || con is ComboBox || con is DatePicker || con is CheckBox) return (Control)con;
                Control sau = FindFirstControl(con);
                if (sau != null) return sau;
            }
            return null;
        }

        /// <summary>✓ Lưu một ô: đọc ô nhập, không đổi thì đóng ô, sai thì báo, đúng thì gửi ngay cột đó lên Teams.</summary>
        private void LuuMotCot(DonTeams d, CotList c, object cu, Func<object> doc)
        {
            object moi;
            try { moi = doc(); }
            catch (FormatException ex) { BaoTrangThai(ex.Message); return; }
            if (SuaDon.GiongNhau(cu, moi)) { HienChiTiet(d); return; }
            string loi = SuaDon.KiemTra(c, moi);
            if (loi != null) { BaoTrangThai(loi); return; }
            GuiSua(d, new List<KeyValuePair<CotList, object>> { new KeyValuePair<CotList, object>(c, moi) });
        }

        /// <summary>Hàng nút thao tác trên thanh tóm tắt chi tiết đơn.</summary>
        private WrapPanel NutChiTiet(DonTeams d)
        {
            var nut = new WrapPanel { VerticalAlignment = VerticalAlignment.Center };
            bool dangChon = d.Id == CaiDatTeams.DonChon;
            nut.Children.Add(KieuTeams.NutIcon(dangChon ? "Bỏ đang làm" : "Đang làm", Ic.Pin, _mau, (s, e) =>
            {
                CaiDatTeams.DonChon = dangChon ? "" : d.Id;
                GhiDangLam();
                if (_loiGhi.Length > 0) MessageBox.Show(_loiGhi.TrimStart(' ', '—'), "Teams", MessageBoxButton.OK, MessageBoxImage.Warning);
                HienChiTiet(d);
            }, chinh: !dangChon, coIcon: 13.5));
            nut.Children.Add(KieuTeams.NutIcon("Tạo MT AI", Ic.FolderPlus, _mau, (s, e) => TaoMoiTruongAi(new List<DonTeams> { d }), chinh: false, coIcon: 13.5)
                .Also(b => b.ToolTip = "Tạo thư mục đơn + ai\\goc, tải tệp đính kèm / chat, gộp 番号.PDF (không gọi AI)"));
            nut.Children.Add(KieuTeams.NutIcon("Phòng AI", Ic.Sparkle, _mau, (s, e) => MoPhongAi(d), chinh: false, coIcon: 13.5));
            if (!string.IsNullOrWhiteSpace(CaiDatTeams.ThuMucGoc))
                nut.Children.Add(KieuTeams.NutIcon("Thư mục", Ic.Folder, _mau, (s, e) =>
                {
                    string tm = PhongTiepNhan.ThuMucDon(CaiDatTeams.ThuMucGoc, d.Title);
                    if (tm == null) return;
                    if (!Directory.Exists(tm)) Directory.CreateDirectory(tm);
                    MoNgoai(tm);
                }, chinh: false, coIcon: 13.5).Also(b => b.ToolTip = "Mở thư mục của đơn trong Explorer"));
            if (_cots.Any(c => c.SuaDuoc) && !string.IsNullOrEmpty(d.ETag))
                nut.Children.Add(KieuTeams.NutIcon("Sửa nhiều ô", Ic.Edit, _mau, (s, e) => HienSua(d), chinh: false, coIcon: 13.5));
            nut.Children.Add(KieuTeams.NutIcon("Làm mới", Ic.Refresh, _mau, (s, e) => CapNhatChiTietNen(imLang: false), chinh: false, coIcon: 13.5)
                .Also(b => b.ToolTip = "Kiểm tra ngay thông tin đơn, tệp đính kèm và chat mới từ Teams"));
            if (!string.IsNullOrEmpty(d.WebUrl))
                nut.Children.Add(KieuTeams.NutIcon("Mở trên Teams", Ic.External, _mau, async (s, e) =>
                {
                    if (_tabDon == null && _tab != null)
                        try { _tabDon = await GraphTeams.TabDon(_tab[0], _tab[2], _tab[4], _tab[7], CancellationToken.None); }
                        catch (InvalidOperationException) { }
                    MoNgoai(PhanTichTeams.UrlTeamsMoDon(_tabDon, _tab?[2], d.Id, d.WebUrl, d.Title));
                }, chinh: dangChon, coIcon: 13.5));
            return nut;
        }

        // ---------- Sửa đơn ----------

        private string TenNguoi(string id) => _danhBaDu.FirstOrDefault(kv => kv.Key == id).Value ?? "#" + id;

        private string HienGiaTri(CotList c, object v)
        {
            if (c.Loai == "personOrGroup")
                return v is List<string> ids && ids.Count > 0 ? string.Join(", ", ids.Select(TenNguoi)) : "(trống)";
            switch (v)
            {
                case null: return "(trống)";
                case List<string> ds: return ds.Count == 0 ? "(trống)" : string.Join(", ", ds);
                case DateTime t: return t.ToString(t.TimeOfDay == TimeSpan.Zero ? "dd/MM/yyyy" : "dd/MM/yyyy HH:mm");
                case bool b: return b ? "Có" : "Không";
                case double n: return n.ToString(System.Globalization.CultureInfo.InvariantCulture);
                default: return v.ToString().Length == 0 ? "(trống)" : v.ToString();
            }
        }

        /// <summary>Ô nhập theo loại cột + hàm đọc lại giá trị (ném FormatException kèm lời báo khi nhập sai).</summary>
        private (FrameworkElement O, Func<object> Doc) TaoONhap(CotList c, object cu)
        {
            switch (c.Loai)
            {
                case "personOrGroup":
                    return ONguoi(c, cu as List<string> ?? new List<string>());
                case "boolean":
                {
                    var cb = new CheckBox { IsChecked = cu is bool b && b, VerticalAlignment = VerticalAlignment.Center };
                    return (cb, () => cb.IsChecked == true);
                }
                case "choice" when c.ChonNhieu:
                {
                    var p = new WrapPanel();
                    var dang = cu as List<string> ?? new List<string>();
                    var o = c.LuaChon.Concat(dang.Where(x => !c.LuaChon.Contains(x)))
                                     .Select(x => new CheckBox { Content = x, IsChecked = dang.Contains(x), Margin = new Thickness(0, 2, 10, 2) }).ToList();
                    o.ForEach(x => p.Children.Add(x));
                    return (p, () => o.Where(x => x.IsChecked == true).Select(x => (string)x.Content).ToList());
                }
                case "choice":
                {
                    var cb = new ComboBox { IsEditable = false };
                    cb.Items.Add("");
                    foreach (string x in c.LuaChon) cb.Items.Add(x);
                    if (cu is string s && s.Length > 0 && !c.LuaChon.Contains(s)) cb.Items.Add(s);
                    cb.SelectedItem = cu as string ?? "";
                    return (cb, () => cb.SelectedItem as string ?? "");
                }
                case "dateTime":
                {
                    var t = cu as DateTime?;
                    var dp = new DatePicker { SelectedDate = t?.Date, SelectedDateFormat = DatePickerFormat.Short };
                    if (!c.CoGio) return (dp, () => dp.SelectedDate?.Date);
                    var gio = new TextBox { Text = t?.ToString("HH:mm") ?? "", Width = 56, Margin = new Thickness(6, 0, 0, 0), VerticalContentAlignment = VerticalAlignment.Center, ToolTip = "Giờ, dạng HH:mm" };
                    var p = new StackPanel { Orientation = Orientation.Horizontal };
                    p.Children.Add(dp);
                    p.Children.Add(gio);
                    return (p, () =>
                    {
                        if (dp.SelectedDate == null) return null;
                        if (!SuaDon.DocGio(gio.Text, out TimeSpan g)) throw new FormatException(c.TieuDe + ": giờ phải dạng HH:mm (vd 08:30)");
                        return dp.SelectedDate.Value.Date + g;
                    });
                }
                case "number":
                {
                    var tb = new TextBox { Text = (cu as double?)?.ToString(System.Globalization.CultureInfo.InvariantCulture) ?? "" };
                    return (tb, () => SuaDon.DocSo(tb.Text, out double? so) ? (object)so : throw new FormatException(c.TieuDe + ": phải là số"));
                }
                default:
                {
                    var tb = new TextBox { Text = cu as string ?? "", TextWrapping = TextWrapping.Wrap, AcceptsReturn = c.NhieuDong, MinHeight = c.NhieuDong ? 60 : 0,
                                           VerticalScrollBarVisibility = ScrollBarVisibility.Auto, MaxHeight = 200 };
                    return (tb, () => tb.Text);
                }
            }
        }

        /// <summary>
        /// Chọn nhân viên: ô gõ tên để lọc (bỏ dấu) + danh sách tích chọn; người đang giao xếp đầu.
        /// Cột 1 người: tích người mới thì bỏ người cũ.
        /// </summary>
        private (FrameworkElement O, Func<object> Doc) ONguoi(CotList c, List<string> dang)
        {
            var ds = dang.Select(id => new KeyValuePair<string, string>(id, TenNguoi(id)))
                         .Concat(_danhBa.Where(kv => !dang.Contains(kv.Key))).ToList();
            var hop = ds.Select(kv => new CheckBox { Content = kv.Value, Tag = kv.Key, IsChecked = dang.Contains(kv.Key), Margin = new Thickness(0, 1, 0, 1) }).ToList();
            var tom = new TextBlock { TextWrapping = TextWrapping.Wrap, FontWeight = FontWeights.SemiBold, Margin = new Thickness(0, 0, 0, 3) };
            void CapNhatTom()
            {
                var chon = hop.Where(h => h.IsChecked == true).Select(h => (string)h.Content).ToList();
                tom.Text = chon.Count == 0 ? "(chưa giao ai)" : string.Join(", ", chon);
            }
            foreach (CheckBox h in hop)
            {
                h.Checked += (s, e) => { if (!c.ChonNhieu) foreach (CheckBox k in hop) if (k != h) k.IsChecked = false; CapNhatTom(); };
                h.Unchecked += (s, e) => CapNhatTom();
            }
            CapNhatTom();

            var loc = new TextBox { ToolTip = "Gõ tên để lọc", Margin = new Thickness(0, 0, 0, 3) };
            loc.TextChanged += (s, e) =>
            {
                string k = PhanTichTeams.BoDau(loc.Text);
                foreach (CheckBox h in hop)
                    h.Visibility = k.Length == 0 || h.IsChecked == true || PhanTichTeams.BoDau((string)h.Content).Contains(k) ? Visibility.Visible : Visibility.Collapsed;
            };
            var dsPanel = new StackPanel();
            hop.ForEach(h => dsPanel.Children.Add(h));
            var p = new StackPanel();
            p.Children.Add(tom);
            var hangLoc = new DockPanel();
            var nhan = new TextBlock { Text = "🔍 ", VerticalAlignment = VerticalAlignment.Center };
            DockPanel.SetDock(nhan, Dock.Left);
            hangLoc.Children.Add(nhan);
            hangLoc.Children.Add(loc);
            p.Children.Add(hangLoc);
            p.Children.Add(new Border
            {
                BorderBrush = KieuTeams.Mau("#D0D5DD"), BorderThickness = new Thickness(1), Padding = new Thickness(4, 2, 4, 2),
                Child = new ScrollViewer { Content = dsPanel, MaxHeight = 150, VerticalScrollBarVisibility = ScrollBarVisibility.Auto },
            });
            return (p, () => hop.Where(h => h.IsChecked == true).Select(h => (string)h.Tag).ToList());
        }

        private void HienSua(DonTeams d)
        {
            DauTrang("Sửa: " + d.Title, "Chi tiết đơn", () => HienChiTiet(d));
            var luoi = new Grid();
            luoi.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(0.38, GridUnitType.Star) });
            luoi.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(0.62, GridUnitType.Star) });
            var o = new List<(CotList Cot, object Cu, Func<object> Doc)>();
            int r = 0;
            foreach (CotList c in _cots)
            {
                luoi.RowDefinitions.Add(new RowDefinition { Height = GridLength.Auto });
                var ten = new TextBlock { Text = c.TieuDe, Foreground = KieuTeams.ChuPhu, TextWrapping = TextWrapping.Wrap, Margin = new Thickness(0, 5, 8, 5), VerticalAlignment = VerticalAlignment.Center };
                FrameworkElement oNhap;
                if (c.SuaDuoc)
                {
                    object cu = SuaDon.GiaTriForm(c, d.Tho.TryGetValue(c.Ten, out object tho) ? tho : null);
                    var (oN, doc) = TaoONhap(c, cu);
                    oNhap = oN;
                    o.Add((c, cu, doc));
                }
                else // người / tra cứu / chữ có định dạng: chỉ xem, sửa trên Teams
                    oNhap = new TextBlock { Text = (d.TatCa.FirstOrDefault(x => x.Key == c.TieuDe).Value ?? "") + "  (sửa trên Teams)", Foreground = KieuTeams.ChuPhu, TextWrapping = TextWrapping.Wrap };
                oNhap.Margin = new Thickness(0, 3, 0, 3);
                Grid.SetRow(ten, r);
                Grid.SetRow(oNhap, r);
                Grid.SetColumn(oNhap, 1);
                luoi.Children.Add(ten);
                luoi.Children.Add(oNhap);
                r++;
            }
            _noiDung.Children.Add(KieuTeams.The(luoi));

            var nut = new WrapPanel();
            nut.Children.Add(KieuTeams.Nut("💾 Lưu lên Teams", _mau, (s, e) => LuuSua(d, o)));
            nut.Children.Add(KieuTeams.Nut("Huỷ", _mau, (s, e) => HienChiTiet(d), chinh: false));
            _noiDung.Children.Add(nut);
            BaoTrangThai("Sửa xong bấm Lưu — chỉ các ô đã đổi được gửi lên Teams.");
        }

        private void LuuSua(DonTeams d, List<(CotList Cot, object Cu, Func<object> Doc)> o)
        {
            List<(CotList Cot, object Cu, object Moi)> doi;
            try { doi = o.Select(x => (x.Cot, x.Cu, Moi: x.Doc())).Where(x => !SuaDon.GiongNhau(x.Cu, x.Moi)).ToList(); }
            catch (FormatException ex) { BaoTrangThai(ex.Message); return; }
            if (doi.Count == 0) { BaoTrangThai("Chưa có ô nào thay đổi."); return; }
            string loi = doi.Select(x => SuaDon.KiemTra(x.Cot, x.Moi)).FirstOrDefault(x => x != null);
            if (loi != null) { BaoTrangThai(loi); return; }

            string ds = string.Join("\n", doi.Select(x => "• " + x.Cot.TieuDe + ": " + HienGiaTri(x.Cot, x.Cu) + "  →  " + HienGiaTri(x.Cot, x.Moi)));
            if (MessageBox.Show("Lưu " + doi.Count + " thay đổi của đơn " + d.Title + " lên Teams?\n\n" + ds, "Sửa đơn",
                                MessageBoxButton.OKCancel, MessageBoxImage.Question) != MessageBoxResult.OK) return;

            GuiSua(d, doi.Select(x => new KeyValuePair<CotList, object>(x.Cot, x.Moi)).ToList());
        }

        /// <summary>
        /// Gửi các cột đổi lên Teams (kèm eTag chống ghi đè), rồi tải lại đúng đơn đó (~0,3 s, không tải cả danh sách)
        /// và hiện lại chi tiết. Người khác vừa sửa đơn → không ghi, vẫn tải bản mới để sửa tiếp.
        /// </summary>
        private void GuiSua(DonTeams d, List<KeyValuePair<CotList, object>> doi)
        {
            string siteId = _tab[5], listId = _tab[6];
            Chay(async () =>
            {
                string body = SuaDon.Body(await GiaiMaNguoi(doi));
                BaoTrangThai("Đang lưu lên Teams…");
                string thongBao = "Đã lưu " + string.Join(", ", doi.Select(x => x.Key.TieuDe)) + " lên Teams (" + DateTime.Now.ToString("HH:mm") + ").";
                try { await GraphTeams.SuaDon(siteId, listId, d.Id, d.ETag, body, CancellationToken.None); }
                catch (DonDaDoiException ex) { thongBao = ex.Message; } // vẫn tải lại bên dưới để có bản mới
                BaoTrangThai("Đang tải lại đơn…");
                string json = await GraphTeams.TaiMotDon(siteId, listId, d.Id, CancellationToken.None);
                if (_tab?[6] != listId) return;
                var ten = BangTenNguoi();
                DonTeams sau = PhanTichTeams.DocDon(json, _cots, PhanTichTeams.KhopCot(_cots),
                                                    id => id != null && ten.TryGetValue(id, out string t) ? t : "#" + id).FirstOrDefault();
                if (sau == null) { VeDon(); return; }
                if (_tabDon != null) sau.WebUrl = PhanTichTeams.UrlTeamsMoDon(_tabDon, _tab[2], sau.Id, sau.WebUrl, sau.Title);
                int vt = _don.FindIndex(x => x.Id == d.Id);
                if (vt >= 0) _don[vt] = sau; else _don.Add(sau);
                GhiDangLam();
                HienChiTiet(sau, thongBao);
            });
        }

        private static void MoNgoai(string duongDan)
        {
            if (string.IsNullOrEmpty(duongDan)) return;
            if (duongDan.StartsWith("https://teams.microsoft.com/l/", StringComparison.OrdinalIgnoreCase))
                try { Process.Start(new ProcessStartInfo("msteams://" + duongDan.Substring("https://".Length)) { UseShellExecute = true }); return; }
                catch { }
            try { Process.Start(new ProcessStartInfo(duongDan) { UseShellExecute = true }); }
            catch { }
        }
    }
}
