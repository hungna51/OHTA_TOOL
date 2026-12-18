using System;
using System.Collections.Generic;
using System.Globalization;
using System.IO;
using System.Linq;
using System.Runtime.InteropServices;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Input;
using System.Windows.Interop;
using System.Windows.Markup;
using System.Windows.Media;
using System.Windows.Media.Media3D;
using System.Windows.Shapes;
using GiaCongTool.Core;
using GiaCongTool.Services;

namespace GiaCongTool.Views
{
    public sealed class TamCuonWindow : Window
    {
        private static readonly Brush NenToi = Br("#0B0D10");
        private static readonly Brush NenPanel = Br("#1C1D21");
        private static readonly Brush NenO = Br("#121316");
        private static readonly Brush Vien = Br("#353840");
        private static readonly Brush Cam = Br("#E08A3C");
        private static readonly Brush Vang = Br("#FFD84D");
        private static readonly Brush Do = Br("#FF6B6B");
        private static readonly Brush XanhDuong = Br("#4FC3FF");
        private static readonly Brush Tim = Br("#C4B5FD");
        private static readonly Brush Trang = Br("#F8FAFC");
        private static readonly Brush XamNhat = Br("#9CA3AF");

        private readonly ChayVePy _ve;
        private readonly CuonThongSo _c = new CuonThongSo();
        private readonly List<FnameVatLieu> _catalog;
        private readonly Dictionary<string, double> _bangTThuc;
        private BangDieuKienCuon _bangDieuKien;
        private bool _cheDoHoanThanh;
        private string _sang;

        private double _yaw = -35;
        private double _pitch = 22;
        private double _zoom = 1.0;
        private double _panX;
        private double _panY;
        private int _doMin = 96;
        private int _cheDoKeo;
        private Point? _keoChuot;

        private readonly Viewport3D _vp3d = new Viewport3D { ClipToBounds = true };
        private readonly ModelVisual3D _khoiVisual = new ModelVisual3D();
        private readonly PerspectiveCamera _cam = new PerspectiveCamera { FieldOfView = 40 };
        private readonly Canvas _truc3DOverlay = new Canvas { IsHitTestVisible = false };
        private readonly Grid _khung3D = new Grid();
        private readonly Grid _khungChieu = new Grid { Margin = new Thickness(0, 6, 0, 0) };
        private readonly Canvas _cvZ = new Canvas { Width = 190, Height = 120, ClipToBounds = true };
        private readonly Canvas _cvY = new Canvas { Width = 190, Height = 120, ClipToBounds = true };
        private readonly Canvas _cvX = new Canvas { Width = 190, Height = 120, ClipToBounds = true };
        private readonly Canvas _cvHoanThanh = new Canvas { Width = 600, Height = 420, ClipToBounds = true, Visibility = Visibility.Collapsed };
        private readonly TextBlock _hd = new TextBlock { TextWrapping = TextWrapping.Wrap, Foreground = Br("#FDE68A"), FontSize = 12 };
        private readonly TextBlock _tbDieuKien = new TextBlock { TextWrapping = TextWrapping.Wrap, FontSize = 11.5 };
        private readonly Border _boxDieuKien = new Border { BorderThickness = new Thickness(1), CornerRadius = new CornerRadius(4), Padding = new Thickness(7, 5, 7, 5), Margin = new Thickness(0, 6, 0, 0) };
        private readonly TextBlock _loi = new TextBlock { Foreground = Br("#FCA5A5"), TextWrapping = TextWrapping.Wrap, Margin = new Thickness(0, 6, 0, 0) };
        private Button _btnVe2D;

        private readonly StackPanel _panelThongSo = new StackPanel();
        private readonly Button _btnToanPhan = NutCheDo("Cuộn toàn phần");
        private readonly Button _btnMotPhan = NutCheDo("Cuộn 1 phần");
        private readonly Button _btnXem3D = NutCheDo("3D + Hình chiếu");
        private readonly Button _btnXemDone = NutCheDo("Hoàn thành (DXF)");

        private readonly TextBox _tbN = OText("");
        private readonly ComboBox _cbM = OCombo(true);
        private readonly ComboBox _cbT = OCombo(true);
        private readonly TextBox _tbTThuc = OText("");
        private readonly TextBox _tbQ = OText("1");
        private readonly ComboBox _cbZ = OCombo(true);
        private readonly CheckBox _chkChiHinh = new CheckBox { Content = "Chỉ hình (bỏ F-name + Khung_IN)", Foreground = Br("#CBD5E1"), Margin = new Thickness(0, 8, 0, 0) };

        private TextBox _tbXTrai;

        public TamCuonWindow(ChayVePy ve, bool khoiTaoMotPhan = false)
        {
            _ve = ve;
            _catalog = MauVe.DocCatalogFname(ve.GocOhta);
            _bangTThuc = MauVe.DocBangTThuc(ve.GocOhta);
            _bangDieuKien = BangDieuKienCuon.DocTuThuMuc(ve.GocOhta);
            _tbN.Text = GiaCongCommands.TenBanVeMacDinh();
            _c.ToanPhan = !khoiTaoMotPhan;
            if (!_c.ToanPhan)
            {
                _c.R = 80;
                _c.Goc = 180;
            }

            Title = "Tấm cuốn — 3D & Hình chiếu";
            Width = 960;
            Height = 700;
            ResizeMode = ResizeMode.NoResize;
            WindowStartupLocation = WindowStartupLocation.CenterScreen;
            ShowInTaskbar = true;
            Background = Br("#141518");
            SourceInitialized += (s, e) => BatThanhTieuDeDen();

            DungGiaoDien();
            CapNhatCheDo();
            VeTatCa();
        }

        public string Dxf { get; private set; }
        public string KetQua { get; private set; }
        public bool CoCanhBao { get; private set; }
        public CuonThongSo Xuat3D { get; private set; }

        [DllImport("dwmapi.dll")]
        private static extern int DwmSetWindowAttribute(IntPtr hwnd, int attr, ref int attrValue, int attrSize);

        private void BatThanhTieuDeDen()
        {
            IntPtr hwnd = new WindowInteropHelper(this).Handle;
            if (hwnd == IntPtr.Zero) return;
            int val = 1;
            if (DwmSetWindowAttribute(hwnd, 20, ref val, sizeof(int)) != 0)
                DwmSetWindowAttribute(hwnd, 19, ref val, sizeof(int));
        }

        private void DungGiaoDien()
        {
            var goc = new DockPanel { Margin = new Thickness(10) };

            var thanhTren = new DockPanel { Margin = new Thickness(0, 0, 0, 8) };
            var nhomSub = new StackPanel { Orientation = Orientation.Horizontal };
            _btnToanPhan.Click += (s, e) => { _c.ToanPhan = true; _c.R = 250; _c.Goc = 360; _sang = null; CapNhatCheDo(); VeTatCa(); };
            _btnMotPhan.Click += (s, e) => { _c.ToanPhan = false; _c.R = 80; _c.Goc = 180; _sang = null; CapNhatCheDo(); VeTatCa(); };
            nhomSub.Children.Add(_btnToanPhan);
            nhomSub.Children.Add(_btnMotPhan);
            thanhTren.Children.Add(nhomSub);

            var btnReset = new Button
            {
                Content = "↺ Đặt lại",
                Background = Brushes.Transparent,
                Foreground = Br("#CBD5E1"),
                BorderBrush = Vien,
                Padding = new Thickness(10, 4, 10, 4),
                HorizontalAlignment = HorizontalAlignment.Right,
            };
            btnReset.Click += (s, e) =>
            {
                _c.R = _c.ToanPhan ? 250 : 80;
                _c.Goc = _c.ToanPhan ? 360 : 180;
                _c.Y = 300;
                _c.L1 = 200;
                _c.L2 = 0;
                _c.Huong = 1;
                _c.RTheoNgoai = false;
                _c.OmoteNgoai = false;
                _yaw = -35;
                _pitch = 22;
                _zoom = 1.0;
                _panX = 0;
                _panY = 0;
                _cbT.Text = "2.3";
                _sang = null;
                CapNhatCheDo();
                VeTatCa();
            };
            DockPanel.SetDock(btnReset, Dock.Right);
            thanhTren.Children.Add(btnReset);
            var iconCaiDat = new Canvas { Width = 14, Height = 14, Margin = new Thickness(0, 0, 5, 0) };
            iconCaiDat.Children.Add(new System.Windows.Shapes.Path
            {
                Data = Geometry.Parse("M12,15 A3,3 0 1,1 12,9 A3,3 0 1,1 12,15 M19.4,15 A1.65,1.65 0 0,0 19.73,16.82 L19.79,16.88 A2,2 0 1,1 16.96,19.71 L16.9,19.65 A1.65,1.65 0 0,0 15.08,19.32 A1.65,1.65 0 0,0 14,20.85 V21 A2,2 0 1,1 10,21 V20.91 A1.65,1.65 0 0,0 8.92,19.4 A1.65,1.65 0 0,0 7.1,19.73 L7.04,19.79 A2,2 0 1,1 4.21,16.96 L4.27,16.9 A1.65,1.65 0 0,0 4.6,15.08 A1.65,1.65 0 0,0 3.07,14 H3 A2,2 0 1,1 3,10 H3.09 A1.65,1.65 0 0,0 4.6,8.92 A1.65,1.65 0 0,0 4.27,7.1 L4.21,7.04 A2,2 0 1,1 7.04,4.21 L7.1,4.27 A1.65,1.65 0 0,0 8.92,4.6 H9 A1.65,1.65 0 0,0 10,3.09 V3 A2,2 0 1,1 14,3 V3.09 A1.65,1.65 0 0,0 15.08,4.6 A1.65,1.65 0 0,0 16.9,4.27 L16.96,4.21 A2,2 0 1,1 19.79,7.04 L19.73,7.1 A1.65,1.65 0 0,0 19.4,8.92 V9 A1.65,1.65 0 0,0 20.91,10 H21 A2,2 0 1,1 21,14 H20.91 A1.65,1.65 0 0,0 19.4,15 Z"),
                Stroke = Br("#CBD5E1"),
                StrokeThickness = 1.8,
                StrokeStartLineCap = PenLineCap.Round,
                StrokeEndLineCap = PenLineCap.Round,
                StrokeLineJoin = PenLineJoin.Round,
                RenderTransform = new ScaleTransform(14.0 / 24.0, 14.0 / 24.0),
            });
            var noiCaiDat = new StackPanel { Orientation = Orientation.Horizontal };
            noiCaiDat.Children.Add(iconCaiDat);
            noiCaiDat.Children.Add(new TextBlock { Text = "Cài đặt", VerticalAlignment = VerticalAlignment.Center });
            var btnCaiDat = new Button
            {
                Content = noiCaiDat,
                Background = Brushes.Transparent,
                Foreground = Br("#CBD5E1"),
                BorderBrush = Vien,
                Padding = new Thickness(9, 4, 9, 4),
                Margin = new Thickness(0, 0, 6, 0),
                HorizontalAlignment = HorizontalAlignment.Right,
            };
            btnCaiDat.Click += (s, e) =>
            {
                var hop = new DieuKienCuonWindow(_ve.GocOhta, _bangDieuKien);
                if (GiaCongCommands.MoHopThoai(hop) == true)
                {
                    _bangDieuKien = hop.BangKetQua;
                    CapNhatDieuKien();
                }
            };
            DockPanel.SetDock(btnCaiDat, Dock.Right);
            thanhTren.Children.Add(btnCaiDat);
            DockPanel.SetDock(thanhTren, Dock.Top);
            goc.Children.Add(thanhTren);

            var grid = new Grid();
            grid.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });
            grid.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(270) });

            var trai = new DockPanel { Margin = new Thickness(0, 0, 10, 0) };

            var thanhXem = new UniformGridCompat();
            _btnXem3D.Click += (s, e) => { _cheDoHoanThanh = false; CapNhatNutXem(); VeTatCa(); };
            _btnXemDone.Click += (s, e) => { _cheDoHoanThanh = true; CapNhatNutXem(); VeTatCa(); };
            thanhXem.Children.Add(_btnXem3D);
            thanhXem.Children.Add(_btnXemDone);
            DockPanel.SetDock(thanhXem, Dock.Top);
            trai.Children.Add(thanhXem);

            var hopHint = new Border
            {
                Background = Br("#282313"),
                BorderBrush = Br("#63541D"),
                BorderThickness = new Thickness(1),
                CornerRadius = new CornerRadius(5),
                Padding = new Thickness(8, 6, 8, 6),
                Margin = new Thickness(0, 6, 0, 0),
                Child = _hd,
            };
            DockPanel.SetDock(hopHint, Dock.Bottom);
            trai.Children.Add(hopHint);

            _khungChieu.ColumnDefinitions.Add(new ColumnDefinition());
            _khungChieu.ColumnDefinitions.Add(new ColumnDefinition());
            _khungChieu.ColumnDefinitions.Add(new ColumnDefinition());
            ThemOChieu(_khungChieu, 0, "Trục Z", "Nhìn từ trên", _cvZ);
            ThemOChieu(_khungChieu, 1, "Trục Y", "Mặt cắt cuộn", _cvY);
            ThemOChieu(_khungChieu, 2, "Trục X", "Nhìn dọc X", _cvX);
            DockPanel.SetDock(_khungChieu, Dock.Bottom);
            trai.Children.Add(_khungChieu);

            CauHinhViewport3D();
            var hopCanvas = new Border
            {
                Background = NenToi,
                BorderBrush = Vien,
                BorderThickness = new Thickness(1),
                CornerRadius = new CornerRadius(6),
            };
            var stackView = new Grid();
            var thanhGoc3D = new StackPanel
            {
                Orientation = Orientation.Horizontal,
                HorizontalAlignment = HorizontalAlignment.Right,
                VerticalAlignment = VerticalAlignment.Top,
                Margin = new Thickness(0, 6, 6, 0),
            };
            var lbMin = new TextBlock { Text = "Độ mịn:", Foreground = XamNhat, FontSize = 11, VerticalAlignment = VerticalAlignment.Center, Margin = new Thickness(0, 0, 4, 0) };
            var lbSoMin = new TextBlock { Text = _doMin.ToString(), Foreground = Trang, FontSize = 11, VerticalAlignment = VerticalAlignment.Center, Width = 26, Margin = new Thickness(4, 0, 8, 0) };
            var slMin = new Slider { Minimum = 24, Maximum = 240, Value = _doMin, Width = 80, VerticalAlignment = VerticalAlignment.Center, IsSnapToTickEnabled = true, TickFrequency = 12 };
            slMin.ValueChanged += (s, e) =>
            {
                _doMin = (int)slMin.Value;
                lbSoMin.Text = _doMin.ToString();
                VeTatCa();
            };
            var btnVeGoc = new Button
            {
                Content = "⌖ Về gốc",
                Background = Br("#1C1D21"),
                Foreground = Br("#CBD5E1"),
                BorderBrush = Vien,
                Padding = new Thickness(8, 3, 8, 3),
                FontSize = 11,
                Cursor = Cursors.Hand,
            };
            btnVeGoc.Click += (s, e) =>
            {
                _yaw = -35;
                _pitch = 22;
                _zoom = 1.0;
                _panX = 0;
                _panY = 0;
                CapNhatCamera();
            };
            thanhGoc3D.Children.Add(lbMin);
            thanhGoc3D.Children.Add(slMin);
            thanhGoc3D.Children.Add(lbSoMin);
            thanhGoc3D.Children.Add(btnVeGoc);
            _khung3D.Children.Add(_vp3d);
            _khung3D.Children.Add(_truc3DOverlay);
            _khung3D.Children.Add(thanhGoc3D);
            stackView.Children.Add(_khung3D);
            stackView.Children.Add(new Viewbox { Child = _cvHoanThanh, Stretch = Stretch.Uniform });
            hopCanvas.Child = stackView;
            trai.Children.Add(hopCanvas);

            var phai = new Border
            {
                Background = NenPanel,
                BorderBrush = Vien,
                BorderThickness = new Thickness(1),
                CornerRadius = new CornerRadius(6),
                Padding = new Thickness(10),
            };
            var phaiStack = new DockPanel();

            var nutHang = new StackPanel { Orientation = Orientation.Horizontal, HorizontalAlignment = HorizontalAlignment.Right, Margin = new Thickness(0, 10, 0, 0) };
            _btnVe2D = NutChinh("Vẽ 2D", "#C46A1D");
            _btnVe2D.Click += (s, e) => ThucHienVe2D();
            var btnXuat3D = NutChinh("Xuất 3D", "#2563EB");
            btnXuat3D.Click += (s, e) => ThucHienXuat3D();
            var btnDong = new Button { Content = "Đóng", IsCancel = true, Padding = new Thickness(12, 5, 12, 5), Background = Br("#26282E"), Foreground = Trang, BorderBrush = Vien };
            btnDong.Click += (s, e) => Close();
            nutHang.Children.Add(_btnVe2D);
            nutHang.Children.Add(btnXuat3D);
            nutHang.Children.Add(btnDong);
            DockPanel.SetDock(nutHang, Dock.Bottom);
            phaiStack.Children.Add(nutHang);

            var noiPhai = new StackPanel();
            noiPhai.Children.Add(_panelThongSo);
            noiPhai.Children.Add(TaoKhungFname());
            noiPhai.Children.Add(_chkChiHinh);
            _boxDieuKien.Child = _tbDieuKien;
            noiPhai.Children.Add(_boxDieuKien);
            noiPhai.Children.Add(_loi);
            phaiStack.Children.Add(new ScrollViewer { Content = noiPhai, VerticalScrollBarVisibility = ScrollBarVisibility.Auto });

            phai.Child = phaiStack;
            Grid.SetColumn(trai, 0);
            Grid.SetColumn(phai, 1);
            grid.Children.Add(trai);
            grid.Children.Add(phai);
            goc.Children.Add(grid);
            Content = goc;
            CapNhatNutXem();
        }

        private void CauHinhViewport3D()
        {
            _vp3d.Camera = _cam;
            var den = new Model3DGroup();
            den.Children.Add(new AmbientLight(Color.FromRgb(125, 130, 140)));
            den.Children.Add(new DirectionalLight(Color.FromRgb(220, 225, 235), new Vector3D(-0.5, -0.7, -0.8)));
            den.Children.Add(new DirectionalLight(Color.FromRgb(100, 115, 135), new Vector3D(0.6, 0.4, 0.5)));
            _vp3d.Children.Add(new ModelVisual3D { Content = den });
            _vp3d.Children.Add(_khoiVisual);

            _vp3d.IsHitTestVisible = false;
            _khung3D.Background = Brushes.Transparent;
            _khung3D.Cursor = Cursors.SizeAll;
            _khung3D.MouseDown += (s, e) =>
            {
                if (e.ChangedButton == MouseButton.Left) _cheDoKeo = 1;
                else if (e.ChangedButton == MouseButton.Middle) _cheDoKeo = 2;
                else return;
                _keoChuot = e.GetPosition(_khung3D);
                _khung3D.CaptureMouse();
            };
            _khung3D.MouseUp += (s, e) =>
            {
                if ((e.ChangedButton == MouseButton.Left && _cheDoKeo == 1) ||
                    (e.ChangedButton == MouseButton.Middle && _cheDoKeo == 2))
                {
                    _cheDoKeo = 0;
                    _keoChuot = null;
                    _khung3D.ReleaseMouseCapture();
                }
            };
            _khung3D.MouseMove += (s, e) =>
            {
                if (_keoChuot == null || _cheDoKeo == 0) return;
                Point pt = e.GetPosition(_khung3D);
                Vector d = pt - _keoChuot.Value;
                _keoChuot = pt;
                if (_cheDoKeo == 1)
                {
                    double span = _khoiVisual.Content == null ? 300 : Math.Max(Math.Max(_khoiVisual.Content.Bounds.SizeX, _khoiVisual.Content.Bounds.SizeY), 100);
                    double buoc = span * 0.004 * _zoom;
                    _panX -= d.X * buoc;
                    _panY += d.Y * buoc;
                }
                else
                {
                    _yaw += d.X * 0.6;
                    _pitch = Math.Max(-85, Math.Min(85, _pitch + d.Y * 0.6));
                }
                CapNhatCamera();
            };
            _khung3D.MouseWheel += (s, e) =>
            {
                _zoom = Math.Max(0.4, Math.Min(3.0, _zoom * (e.Delta > 0 ? 0.9 : 1.1)));
                CapNhatCamera();
            };
        }

        private void CapNhatCheDo()
        {
            _btnToanPhan.BorderBrush = _c.ToanPhan ? Cam : Vien;
            _btnToanPhan.Background = _c.ToanPhan ? Br("#3A2A1D") : Br("#25272D");
            _btnToanPhan.Foreground = _c.ToanPhan ? Br("#FFD3A3") : XamNhat;
            _btnMotPhan.BorderBrush = !_c.ToanPhan ? Cam : Vien;
            _btnMotPhan.Background = !_c.ToanPhan ? Br("#3A2A1D") : Br("#25272D");
            _btnMotPhan.Foreground = !_c.ToanPhan ? Br("#FFD3A3") : XamNhat;

            _panelThongSo.Children.Clear();
            _panelThongSo.Children.Add(TieuDeNhom(_c.ToanPhan ? "Cuộn toàn phần" : "Cuộn 1 phần"));
            var g = Luoi2Cot();

            ThemHangNutInOut(g, "Mặt đẹp (オモテ)", _c.OmoteNgoai, v => { _c.OmoteNgoai = v; _sang = "OM"; CapNhatCheDo(); VeTatCa(); });
            ThemHangNutInOut(g, "Triển khai theo R", _c.RTheoNgoai, v => { _c.RTheoNgoai = v; _sang = "CM"; CapNhatCheDo(); VeTatCa(); });

            if (!_c.ToanPhan)
            {
                var tbL1 = OText(_c.L1.ToString(CultureInfo.InvariantCulture));
                tbL1.TextChanged += (s, e) => { if (MauVe.DocSo(tbL1.Text, out double v)) { _c.L1 = Math.Max(v, 0); CapNhatXTrai(); VeTatCa(); } };
                ThemHang(g, "L1 (thẳng 1)", tbL1, "CL1");
            }

            var tbR = OText(_c.R.ToString(CultureInfo.InvariantCulture));
            tbR.TextChanged += (s, e) => { if (MauVe.DocSo(tbR.Text, out double v) && v > 0) { _c.R = v; CapNhatXTrai(); VeTatCa(); } };
            ThemHang(g, "R (bán kính)", tbR, "CR");

            var tbG = OText(_c.Goc.ToString(CultureInfo.InvariantCulture));
            tbG.TextChanged += (s, e) => { if (MauVe.DocSo(tbG.Text, out double v) && v > 0) { _c.Goc = Math.Min(v, _c.ToanPhan ? 360 : 350); CapNhatXTrai(); VeTatCa(); } };
            ThemHang(g, "Góc cuộn °", tbG, "CG");

            if (!_c.ToanPhan)
            {
                var cbH = OCombo(false);
                cbH.Items.Add("Cuộn lên (+)");
                cbH.Items.Add("Cuộn xuống (−)");
                cbH.SelectedIndex = _c.Huong >= 0 ? 0 : 1;
                cbH.SelectionChanged += (s, e) => { _c.Huong = cbH.SelectedIndex == 0 ? 1 : -1; VeTatCa(); };
                ThemHangControl(g, "Hướng cuộn", cbH);

                var tbL2 = OText(_c.L2.ToString(CultureInfo.InvariantCulture));
                tbL2.TextChanged += (s, e) => { if (MauVe.DocSo(tbL2.Text, out double v)) { _c.L2 = Math.Max(v, 0); CapNhatXTrai(); VeTatCa(); } };
                ThemHang(g, "L2 (thẳng 2)", tbL2, "CL2");
            }

            var tbY = OText(_c.Y.ToString(CultureInfo.InvariantCulture));
            tbY.TextChanged += (s, e) => { if (MauVe.DocSo(tbY.Text, out double v) && v > 0) { _c.Y = v; VeTatCa(); } };
            ThemHang(g, "Y (chiều rộng)", tbY, "Y");

            _tbXTrai = OText("");
            _tbXTrai.IsReadOnly = true;
            _tbXTrai.Background = Br("#1B1D22");
            _tbXTrai.Foreground = Br("#7DD3FC");
            ThemHang(g, "X trải phẳng", _tbXTrai, null);
            CapNhatXTrai();

            _panelThongSo.Children.Add(g);
            CapNhatGoiY();
        }

        private void CapNhatNutXem()
        {
            _btnXem3D.BorderBrush = !_cheDoHoanThanh ? Cam : Vien;
            _btnXem3D.Background = !_cheDoHoanThanh ? Br("#3A2A1D") : Br("#25272D");
            _btnXem3D.Foreground = !_cheDoHoanThanh ? Br("#FFD3A3") : XamNhat;
            _btnXemDone.BorderBrush = _cheDoHoanThanh ? Cam : Vien;
            _btnXemDone.Background = _cheDoHoanThanh ? Br("#3A2A1D") : Br("#25272D");
            _btnXemDone.Foreground = _cheDoHoanThanh ? Br("#FFD3A3") : XamNhat;

            _khung3D.Visibility = _cheDoHoanThanh ? Visibility.Collapsed : Visibility.Visible;
            _khungChieu.Visibility = _cheDoHoanThanh ? Visibility.Collapsed : Visibility.Visible;
            _cvHoanThanh.Visibility = _cheDoHoanThanh ? Visibility.Visible : Visibility.Collapsed;
        }

        private void NapDanhMucFname()
        {
            foreach (FnameVatLieu vl in _catalog)
            {
                if (vl.M.Contains("縞板") || vl.M.IndexOf("SIMA", StringComparison.OrdinalIgnoreCase) >= 0)
                    continue;
                _cbM.Items.Add(vl.M);
            }
            foreach (string z in _catalog.Where(v => !v.M.Contains("縞板") && v.M.IndexOf("SIMA", StringComparison.OrdinalIgnoreCase) < 0)
                                         .Select(v => v.Z).Where(z => z.Length > 0).Distinct())
                _cbZ.Items.Add(z);

            _cbM.SelectionChanged += (s, e) => ChonVatLieu(_cbM.SelectedItem as string);
            _cbM.AddHandler(System.Windows.Controls.Primitives.TextBoxBase.TextChangedEvent, new TextChangedEventHandler((s, e) => ChonVatLieu(_cbM.Text)));
            _cbT.SelectionChanged += (s, e) => { CapNhatXTrai(); VeTatCa(); };
            _cbT.AddHandler(System.Windows.Controls.Primitives.TextBoxBase.TextChangedEvent, new TextChangedEventHandler((s, e) => { CapNhatXTrai(); VeTatCa(); }));
            _cbT.GotFocus += (s, e) => { _sang = "T"; VeTatCa(); };

            if (_catalog.Any(v => v.M == "SPHC"))
                _cbM.SelectedItem = "SPHC";
            else if (_catalog.Count > 0)
                _cbM.SelectedIndex = 0;
            else
            {
                _cbM.Text = "SS400";
                _cbT.Text = "2.3";
            }
        }

        private void ChonVatLieu(string mTen)
        {
            FnameVatLieu vl = _catalog.FirstOrDefault(v => string.Equals(v.M, (mTen ?? "").Trim(), StringComparison.OrdinalIgnoreCase));
            if (vl == null) return;
            _cbZ.Text = vl.Z;
            string tCu = _cbT.Text;
            _cbT.Items.Clear();
            foreach (string t in vl.TList)
                _cbT.Items.Add(t);
            if (vl.TList.Contains(tCu))
                _cbT.Text = tCu;
            else if (vl.TList.Count > 0)
                _cbT.SelectedIndex = 0;
            CapNhatXTrai();
            VeTatCa();
        }

        private double LayTThuc()
        {
            if (!MauVe.DocSo(_cbT.Text, out double tDanhNghia) || tDanhNghia <= 0)
                return _c.T;
            FnameVatLieu vl = _catalog.FirstOrDefault(v => string.Equals(v.M, (_cbM.Text ?? "").Trim(), StringComparison.OrdinalIgnoreCase));
            if (vl != null && _bangTThuc.TryGetValue(vl.Loai + "|" + tDanhNghia.ToString("0.###", CultureInfo.InvariantCulture), out double tThuc))
                return tThuc;
            return tDanhNghia;
        }

        private void CapNhatXTrai()
        {
            _c.T = LayTThuc();
            if (_tbTThuc != null)
                _tbTThuc.Text = MauVe.DocSo(_cbT.Text, out double t) && t > 0
                    ? _c.T.ToString("0.###", CultureInfo.InvariantCulture)
                    : "";
            if (_tbXTrai != null)
                _tbXTrai.Text = MauVe.TinhChieuDaiCuon(_c).ToString("0.00", CultureInfo.InvariantCulture);
        }

        private UIElement TaoKhungFname()
        {
            NapDanhMucFname();
            var khung = new Border
            {
                Background = Br("#17191E"),
                BorderBrush = Vien,
                BorderThickness = new Thickness(1),
                CornerRadius = new CornerRadius(6),
                Padding = new Thickness(8),
                Margin = new Thickness(0, 8, 0, 0),
            };
            var sp = new StackPanel();

            var dau = new DockPanel { Margin = new Thickness(0, 0, 0, 6) };
            dau.Children.Add(new TextBlock { Text = "FNAME", Foreground = Trang, FontWeight = FontWeights.Bold, FontSize = 12.5, VerticalAlignment = VerticalAlignment.Center });
            var btnXoaTQ = NutNho("Xóa T/Q", () => { _cbT.Text = ""; _tbTThuc.Text = ""; _tbQ.Text = ""; });
            DockPanel.SetDock(btnXoaTQ, Dock.Right);
            dau.Children.Add(btnXoaTQ);
            sp.Children.Add(dau);

            var g = new Grid();
            g.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(30) });
            g.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });

            var rowN = new Grid();
            rowN.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });
            rowN.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });
            rowN.Children.Add(_tbN);
            var btnCong1 = NutNho("+1", () => TangBango());
            btnCong1.Margin = new Thickness(4, 0, 0, 0);
            btnCong1.MinWidth = 34;
            Grid.SetColumn(btnCong1, 1);
            rowN.Children.Add(btnCong1);
            ThemHangFn(g, "N=", rowN);

            ThemHangFn(g, "M=", _cbM);

            var rowT = new Grid();
            rowT.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });
            rowT.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });
            rowT.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(46) });
            rowT.Children.Add(_cbT);
            var lbTThuc = new TextBlock { Text = "T thực:", Foreground = Br("#60A5FA"), FontSize = 11.5, VerticalAlignment = VerticalAlignment.Center, Margin = new Thickness(6, 0, 4, 0) };
            Grid.SetColumn(lbTThuc, 1);
            rowT.Children.Add(lbTThuc);
            _tbTThuc.IsReadOnly = true;
            _tbTThuc.Background = Br("#1B1D22");
            _tbTThuc.Foreground = Br("#7DD3FC");
            _tbTThuc.HorizontalContentAlignment = HorizontalAlignment.Center;
            Grid.SetColumn(_tbTThuc, 2);
            rowT.Children.Add(_tbTThuc);
            ThemHangFn(g, "T=", rowT);

            var rowQ = new Grid();
            rowQ.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });
            rowQ.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });
            rowQ.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });
            rowQ.Children.Add(_tbQ);
            var btnTruQ = NutNho("−", () => DoiSoLuong(-1));
            btnTruQ.Margin = new Thickness(4, 0, 0, 0);
            btnTruQ.Width = 28;
            Grid.SetColumn(btnTruQ, 1);
            var btnCongQ = NutNho("+", () => DoiSoLuong(1));
            btnCongQ.Margin = new Thickness(3, 0, 0, 0);
            btnCongQ.Width = 28;
            Grid.SetColumn(btnCongQ, 2);
            rowQ.Children.Add(btnTruQ);
            rowQ.Children.Add(btnCongQ);
            ThemHangFn(g, "Q=", rowQ);

            ThemHangFn(g, "Z=", _cbZ);
            sp.Children.Add(g);
            khung.Child = sp;

            _chkChiHinh.Checked += (s, e) => VeTatCa();
            _chkChiHinh.Unchecked += (s, e) => VeTatCa();
            CapNhatXTrai();
            return khung;
        }

        private void TangBango()
        {
            string s = _tbN.Text.Trim();
            if (s.Length == 0) { _tbN.Text = "1"; return; }
            int i = s.Length - 1;
            while (i >= 0 && char.IsDigit(s[i])) i--;
            if (i < s.Length - 1 && int.TryParse(s.Substring(i + 1), out int so))
                _tbN.Text = s.Substring(0, i + 1) + (so + 1).ToString().PadLeft(s.Length - 1 - i, '0');
            else
                _tbN.Text = s + "-1";
        }

        private void DoiSoLuong(int delta)
        {
            int q = MauVe.DocSo(_tbQ.Text, out double d) ? (int)Math.Round(d) : 0;
            _tbQ.Text = Math.Max(1, q + delta).ToString(CultureInfo.InvariantCulture);
        }

        private static void ThemHangFn(Grid g, string nhan, UIElement ctl)
        {
            int r = g.RowDefinitions.Count;
            g.RowDefinitions.Add(new RowDefinition { Height = GridLength.Auto });
            var lb = new TextBlock { Text = nhan, Foreground = Br("#60A5FA"), FontWeight = FontWeights.SemiBold, VerticalAlignment = VerticalAlignment.Center, FontSize = 12, Margin = new Thickness(0, 3, 4, 3) };
            if (ctl is FrameworkElement fe) fe.Margin = new Thickness(0, 3, 0, 3);
            Grid.SetRow(lb, r);
            Grid.SetRow(ctl, r);
            Grid.SetColumn(ctl, 1);
            g.Children.Add(lb);
            g.Children.Add(ctl);
        }

        private static Button NutNho(string s, Action click)
        {
            var b = new Button { Content = s, Padding = new Thickness(7, 2, 7, 2), Background = Br("#25272D"), Foreground = Trang, BorderBrush = Vien, FontSize = 11.5, Cursor = Cursors.Hand };
            b.Click += (s2, e) => click();
            return b;
        }

        private void CapNhatGoiY()
        {
            switch (_sang)
            {
                case "OM": _hd.Text = "Mặt đẹp (オモテ面): In = mặt trong, Out = mặt ngoài — tách rời với chiều R triển khai."; break;
                case "CM": _hd.Text = "Triển khai theo R: chọn In nếu số R nhập là bán kính trong (内R), Out nếu là bán kính ngoài (外R)."; break;
                case "CR": _hd.Text = "Bán kính R: tự quy đổi 内R, 外Ø và chiều dài trải phẳng X theo độ dày T."; break;
                case "CG": _hd.Text = "Góc cuộn (°): 360° = ống kín, < 360° = cung tròn hoặc cuộn 1 phần."; break;
                case "Y": _hd.Text = "Y: chiều rộng tấm (chiều dài ống)."; break;
                case "T": _hd.Text = "T: độ dày tôn (mm), dùng tính đường trung hòa và khối 3D."; break;
                default: _hd.Text = "Kéo chuột trái trên khung 3D để xoay 360°, lăn chuột để zoom. Bấm 'Vẽ 2D' xuất bản vẽ xưởng hoặc 'Xuất 3D' thả khối vào CAD."; break;
            }
        }

        private void VeTatCa()
        {
            CapNhatGoiY();
            CapNhatDieuKien();
            if (_cheDoHoanThanh)
            {
                VeHoanThanh();
                return;
            }
            DungKhoi3D();
            VeTruc3D();
            Ve3HinhChieu();
        }

        private void CapNhatDieuKien()
        {
            string tb = MauVe.KiemDieuKienCuon(_c, out bool ok, _bangDieuKien);
            _tbDieuKien.Text = (ok ? "✓ " : "⚠ ") + tb;
            _tbDieuKien.Foreground = ok ? Br("#86EFAC") : Br("#FCA5A5");
            _boxDieuKien.Background = ok ? Br("#132A1B") : Br("#2C1618");
            _boxDieuKien.BorderBrush = ok ? Br("#22C55E") : Br("#EF4444");
            if (_btnVe2D != null)
            {
                _btnVe2D.IsEnabled = ok;
                _btnVe2D.Opacity = ok ? 1.0 : 0.45;
            }
        }

        private void DungKhoi3D()
        {
            List<Tuple<double, double>> mid = MauVe.TaoDuongTrungHoaCuon(_c, _doMin);
            double halfT = Math.Max(_c.T, 0.5) / 2.0;
            double y = Math.Max(_c.Y, 10);
            var mesh = new MeshGeometry3D();

            var ngoai = new List<Point3D>();
            var trong = new List<Point3D>();
            for (int i = 0; i < mid.Count; i++)
            {
                double dx = i < mid.Count - 1 ? mid[i + 1].Item1 - mid[i].Item1 : mid[i].Item1 - mid[i - 1].Item1;
                double dz = i < mid.Count - 1 ? mid[i + 1].Item2 - mid[i].Item2 : mid[i].Item2 - mid[i - 1].Item2;
                double len = Math.Sqrt(dx * dx + dz * dz);
                if (len < 1e-6) continue;
                double nx = -dz / len, nz = dx / len;
                ngoai.Add(new Point3D(mid[i].Item1 + nx * halfT, 0, mid[i].Item2 + nz * halfT));
                trong.Add(new Point3D(mid[i].Item1 - nx * halfT, 0, mid[i].Item2 - nz * halfT));
            }

            for (int i = 0; i < ngoai.Count - 1; i++)
            {
                ThemMat(mesh, ngoai[i], ngoai[i + 1], ngoai[i + 1] + new Vector3D(0, y, 0), ngoai[i] + new Vector3D(0, y, 0));
                ThemMat(mesh, trong[i + 1], trong[i], trong[i] + new Vector3D(0, y, 0), trong[i + 1] + new Vector3D(0, y, 0));
                ThemMat(mesh, trong[i], ngoai[i], ngoai[i + 1], trong[i + 1]);
                ThemMat(mesh, ngoai[i] + new Vector3D(0, y, 0), trong[i] + new Vector3D(0, y, 0), trong[i + 1] + new Vector3D(0, y, 0), ngoai[i + 1] + new Vector3D(0, y, 0));
            }
            if (!(_c.ToanPhan && _c.Goc >= 359.5) && ngoai.Count > 1)
            {
                ThemMat(mesh, ngoai[0], trong[0], trong[0] + new Vector3D(0, y, 0), ngoai[0] + new Vector3D(0, y, 0));
                int k = ngoai.Count - 1;
                ThemMat(mesh, trong[k], ngoai[k], ngoai[k] + new Vector3D(0, y, 0), trong[k] + new Vector3D(0, y, 0));
            }

            var mat = new MaterialGroup();
            mat.Children.Add(new DiffuseMaterial(Br("#94A3B8")));
            mat.Children.Add(new SpecularMaterial(Br("#E2E8F0"), 40));
            _khoiVisual.Content = new GeometryModel3D(mesh, mat) { BackMaterial = mat };
            CapNhatCamera();
        }

        private void CapNhatCamera()
        {
            if (_khoiVisual.Content == null) return;
            Rect3D b = _khoiVisual.Content.Bounds;
            double yr = _yaw * Math.PI / 180.0;
            double pr = _pitch * Math.PI / 180.0;
            var dir = new Vector3D(Math.Cos(pr) * Math.Cos(yr), Math.Cos(pr) * Math.Sin(yr), Math.Sin(pr));
            var look = -dir;
            var right = Vector3D.CrossProduct(look, new Vector3D(0, 0, 1));
            if (right.Length < 1e-6) right = new Vector3D(1, 0, 0);
            else right.Normalize();
            var camUp = Vector3D.CrossProduct(right, look);

            var tam = new Point3D(b.X + b.SizeX / 2, b.Y + b.SizeY / 2, b.Z + b.SizeZ / 2) + right * _panX + camUp * _panY;
            double span = Math.Max(Math.Max(b.SizeX, b.SizeY), Math.Max(b.SizeZ, 50));
            double dist = span * 3.2 * _zoom;
            _cam.Position = tam + dir * dist;
            _cam.LookDirection = -dir;
            _cam.UpDirection = new Vector3D(0, 0, 1);
            VeTruc3D();
        }

        private static void ThemMat(MeshGeometry3D m, Point3D a, Point3D b, Point3D c, Point3D d)
        {
            int idx = m.Positions.Count;
            m.Positions.Add(a); m.Positions.Add(b); m.Positions.Add(c); m.Positions.Add(d);
            m.TriangleIndices.Add(idx); m.TriangleIndices.Add(idx + 1); m.TriangleIndices.Add(idx + 2);
            m.TriangleIndices.Add(idx); m.TriangleIndices.Add(idx + 2); m.TriangleIndices.Add(idx + 3);
        }

        private void VeTruc3D()
        {
            _truc3DOverlay.Children.Clear();
            double ox = 36, oy = 250;
            double yr = _yaw * Math.PI / 180.0;
            double pr = _pitch * Math.PI / 180.0;
            var dir = new Vector3D(Math.Cos(pr) * Math.Cos(yr), Math.Cos(pr) * Math.Sin(yr), Math.Sin(pr));
            var look = -dir;
            var right = Vector3D.CrossProduct(look, new Vector3D(0, 0, 1));
            if (right.Length < 1e-6) right = new Vector3D(1, 0, 0);
            else right.Normalize();
            var camUp = Vector3D.CrossProduct(right, look);

            Action<Vector3D, string, Brush> veTruc = (v, ten, cl) =>
            {
                double dx = Vector3D.DotProduct(v, right) * 26;
                double dy = -Vector3D.DotProduct(v, camUp) * 26;
                VeMuiTen(_truc3DOverlay, ox, oy, ox + dx, oy + dy, cl, 1.5, false, true);
                ThemChu(_truc3DOverlay, ox + dx * 1.28, oy + dy * 1.28, ten, cl, 11, true);
            };
            veTruc(new Vector3D(1, 0, 0), "X", Br("#EF4444"));
            veTruc(new Vector3D(0, 1, 0), "Y", Br("#22C55E"));
            veTruc(new Vector3D(0, 0, 1), "Z", Br("#38BDF8"));

            var goiY = new TextBlock { Text = "Chuột trái: di chuyển · Chuột giữa: xoay 3D · Lăn: zoom", Foreground = XamNhat, FontSize = 10.5 };
            Canvas.SetLeft(goiY, 10);
            Canvas.SetTop(goiY, 8);
            _truc3DOverlay.Children.Add(goiY);
        }

        private void Ve3HinhChieu()
        {
            _cvZ.Children.Clear();
            _cvY.Children.Clear();
            _cvX.Children.Clear();

            List<Tuple<double, double>> pts = MauVe.TaoDuongTrungHoaCuon(_c, _doMin);
            double minX = pts.Min(p => p.Item1), maxX = pts.Max(p => p.Item1);
            double minZ = pts.Min(p => p.Item2), maxZ = pts.Max(p => p.Item2);
            double spanX = Math.Max(maxX - minX, 1), spanZ = Math.Max(maxZ - minZ, 1);
            double y = Math.Max(_c.Y, 1);

            double kZ = Math.Min((190 - 52) / spanX, (120 - 52) / y);
            double wZ = spanX * kZ, hZ = y * kZ;
            double x0Z = (190 - wZ) / 2, y0Z = (120 - hZ) / 2;
            _cvZ.Children.Add(HinhChuNhat(x0Z, y0Z, wZ, hZ, Trang, 1.2));
            if (_c.ToanPhan)
            {
                double wall = Math.Min(4, wZ * 0.12);
                VeDoan(_cvZ, x0Z + wall, y0Z, x0Z + wall, y0Z + hZ, Br("#CBD5E1"), 0.9, true);
                VeDoan(_cvZ, x0Z + wZ - wall, y0Z, x0Z + wZ - wall, y0Z + hZ, Br("#CBD5E1"), 0.9, true);
            }
            else if (_c.L1 > 0)
            {
                double lx = x0Z + ((0 - minX) / spanX) * wZ;
                VeDoan(_cvZ, lx, y0Z, lx, y0Z + hZ, Do, 1.0, true);
            }
            Brush clY = _sang == "Y" ? Vang : XanhDuong;
            VeDoan(_cvZ, x0Z, y0Z, x0Z - 16, y0Z, clY, 0.7, true);
            VeDoan(_cvZ, x0Z, y0Z + hZ, x0Z - 16, y0Z + hZ, clY, 0.7, true);
            VeMuiTen(_cvZ, x0Z - 12, y0Z, x0Z - 12, y0Z + hZ, clY, 0.9, true, true);
            ThemChu(_cvZ, x0Z - 24, y0Z + hZ / 2, y.ToString("0"), clY, 9.5, true);
            VeTruc2D(_cvZ, 12, 14, "X", Br("#EF4444"), "Y", Br("#22C55E"), 1);

            VeMatCatCuon(_cvY, pts, minX, spanX, maxZ, spanZ, 190, 120, 26, 7, 8.5, true);
            VeTruc2D(_cvY, 12, 108, "X", Br("#EF4444"), "Z", Br("#38BDF8"), -1);

            double kX = Math.Min((190 - 56) / y, (120 - 56) / spanZ);
            double wX = y * kX, hX = spanZ * kX;
            double x0X = (190 - wX) / 2, y0X = (120 - hX) / 2 - 4;
            double wallX = Math.Min(4, hX * 0.12);
            _cvX.Children.Add(HinhChuNhat(x0X, y0X, wX, hX, Trang, 1.2));
            VeDoan(_cvX, x0X, y0X + wallX, x0X + wX, y0X + wallX, Br("#CBD5E1"), 0.9, true);
            VeDoan(_cvX, x0X, y0X + hX - wallX, x0X + wX, y0X + hX - wallX, Br("#CBD5E1"), 0.9, true);
            VeDoan(_cvX, x0X, y0X + hX, x0X, y0X + hX + 18, clY, 0.7, true);
            VeDoan(_cvX, x0X + wX, y0X + hX, x0X + wX, y0X + hX + 18, clY, 0.7, true);
            VeMuiTen(_cvX, x0X, y0X + hX + 14, x0X + wX, y0X + hX + 14, clY, 0.9, true, true);
            ThemChu(_cvX, x0X + wX / 2, y0X + hX + 6, y.ToString("0"), clY, 9.5, true);
            VeTruc2D(_cvX, 12, 108, "Y", Br("#22C55E"), "Z", Br("#38BDF8"), -1);
        }

        private void VeHoanThanh()
        {
            _cvHoanThanh.Children.Clear();
            if (_chkChiHinh.IsChecked != true)
            {
                var khung = HinhChuNhat(18, 14, 564, 392, Br("#475569"), 0.9);
                khung.StrokeDashArray = new DoubleCollection { 6, 3 };
                _cvHoanThanh.Children.Add(khung);
                string fn = $"N={(_tbN.Text.Trim().Length > 0 ? _tbN.Text.Trim() : "101")}  M={_cbM.Text}  T={_cbT.Text}  Q={_tbQ.Text}";
                ThemChu(_cvHoanThanh, 460, 396, fn, XamNhat, 10, false);
            }

            List<Tuple<double, double>> pts = MauVe.TaoDuongTrungHoaCuon(_c, Math.Max(_doMin, 96));
            double minX = pts.Min(p => p.Item1), maxX = pts.Max(p => p.Item1);
            double minZ = pts.Min(p => p.Item2), maxZ = pts.Max(p => p.Item2);
            double spanX = Math.Max(maxX - minX, 1), spanZ = Math.Max(maxZ - minZ, 1);
            VeMatCatCuon(_cvHoanThanh, pts, minX, spanX, maxZ, spanZ, 600, 220, 42, 8, 11, false);

            double xTrai = MauVe.TinhChieuDaiCuon(_c);
            double rw = 360, rh = 86, rx = 120, ry = 250;
            _cvHoanThanh.Children.Add(HinhChuNhat(rx, ry, rw, rh, Trang, 1.4));
            if (!_c.ToanPhan)
            {
                double arc = 2 * Math.PI * MauVe.TinhRTb(_c) * (_c.Goc / 360.0);
                double x1 = rx + (_c.L1 / Math.Max(xTrai, 1)) * rw;
                double x2 = rx + ((_c.L1 + arc) / Math.Max(xTrai, 1)) * rw;
                if (_c.L1 > 0) VeDoan(_cvHoanThanh, x1, ry, x1, ry + rh, Do, 1.1, true);
                if (_c.L2 > 0) VeDoan(_cvHoanThanh, x2, ry, x2, ry + rh, Do, 1.1, true);
            }
            VeMuiTen(_cvHoanThanh, rx, ry + rh + 22, rx + rw, ry + rh + 22, XanhDuong, 1.0, true, true);
            ThemChu(_cvHoanThanh, rx + rw / 2, ry + rh + 12, "X = " + xTrai.ToString("0.0"), XanhDuong, 11, true);
            VeMuiTen(_cvHoanThanh, rx - 26, ry, rx - 26, ry + rh, XanhDuong, 1.0, true, true);
            ThemChu(_cvHoanThanh, rx - 52, ry + rh / 2, "Y = " + _c.Y.ToString("0"), XanhDuong, 11, true);
        }

        private void VeMatCatCuon(Canvas cv, List<Tuple<double, double>> pts, double minX, double spanX, double maxZ, double spanZ,
            double cw, double ch, double pad, double thickPx, double fontSize, bool nho)
        {
            double k = Math.Min((cw - pad * 2) / spanX, (ch - pad * 2) / spanZ);
            double ox = pad + (cw - pad * 2 - spanX * k) / 2 - minX * k;
            double oy = pad + (ch - pad * 2 - spanZ * k) / 2 + maxZ * k;
            Func<double, double, Point> P = (x, z) => new Point(ox + x * k, oy - z * k);
            bool kin = _c.ToanPhan && _c.Goc >= 359.5;

            var pc = new PointCollection(pts.Select(pt => P(pt.Item1, pt.Item2)));
            var geo = new StreamGeometry();
            using (StreamGeometryContext ctx = geo.Open())
            {
                ctx.BeginFigure(pc[0], false, kin);
                ctx.PolyLineTo(pc.Skip(1).ToList(), true, true);
            }
            cv.Children.Add(new System.Windows.Shapes.Path { Data = geo, Stroke = Trang, StrokeThickness = thickPx + 2.4 });
            cv.Children.Add(new System.Windows.Shapes.Path { Data = geo, Stroke = Br("#181C24"), StrokeThickness = thickPx });
            cv.Children.Add(new System.Windows.Shapes.Path { Data = geo, Stroke = Do, StrokeThickness = 1.2, StrokeDashArray = new DoubleCollection { 4, 2.5 } });

            double rTb = MauVe.TinhRTb(_c);
            double rIn = _c.RTheoNgoai ? Math.Max(_c.R - _c.T, 1) : _c.R;
            double rOut = _c.RTheoNgoai ? _c.R : _c.R + _c.T;
            Point pCen = _c.ToanPhan ? P(0, rTb) : P(0, _c.Huong >= 0 ? rTb : -rTb);
            Point pEdge = pc[Math.Max(1, (int)(pc.Count * (_c.ToanPhan ? 0.85 : 0.35)))];
            double radMidPx = (pEdge - pCen).Length;
            double radInPx = radMidPx - (thickPx / 2 + 0.8);
            double radOutPx = radMidPx + (thickPx / 2 + 0.8);

            double aIn = -55 * Math.PI / 180;
            Point pInPt = _c.ToanPhan
                ? new Point(pCen.X + radInPx * Math.Cos(aIn), pCen.Y + radInPx * Math.Sin(aIn))
                : pEdge - VecDonVi(pEdge - pCen) * (thickPx / 2 + 0.8);
            Brush clR = _sang == "CR" ? Vang : XanhDuong;
            VeMuiTen(cv, pCen.X, pCen.Y, pInPt.X, pInPt.Y, clR, 1.0, false, true);
            Point mIn = new Point((pCen.X + pInPt.X) / 2, (pCen.Y + pInPt.Y) / 2);
            Vector nIn = VecDonVi(new Vector(-(pInPt.Y - pCen.Y), pInPt.X - pCen.X));
            Point tIn = mIn - nIn * (fontSize * 0.75);
            double rotIn = Math.Atan2(pInPt.Y - pCen.Y, pInPt.X - pCen.X) * 180 / Math.PI;
            if (rotIn > 90) rotIn -= 180; if (rotIn < -90) rotIn += 180;
            ThemChuXoay(cv, tIn.X, tIn.Y, "内R" + rIn.ToString("0.#"), clR, fontSize, rotIn);

            if (kin)
            {
                double aDia = 35 * Math.PI / 180;
                Point dBR = new Point(pCen.X + radOutPx * Math.Cos(aDia), pCen.Y + radOutPx * Math.Sin(aDia));
                Point dTL = new Point(pCen.X - radOutPx * Math.Cos(aDia), pCen.Y - radOutPx * Math.Sin(aDia));
                double dxE = nho ? 10 : 18, dyE = nho ? 8 : 14, lenL = nho ? 34 : 64;
                Point dElb = new Point(dTL.X - dxE, dTL.Y - dyE);
                VeMuiTen(cv, dBR.X, dBR.Y, dTL.X, dTL.Y, Tim, 0.9, true, true);
                VeDoan(cv, dTL.X, dTL.Y, dElb.X, dElb.Y, Tim, 0.9, false);
                VeDoan(cv, dElb.X, dElb.Y, dElb.X - lenL, dElb.Y, Tim, 0.9, false);
                ThemChu(cv, dElb.X - lenL / 2, dElb.Y - 8, "外Ø" + (2 * rOut).ToString("0.#"), Tim, fontSize, true);
            }

            Brush clOm = _sang == "OM" ? Vang : Trang;
            if (!_c.OmoteNgoai)
            {
                double aOm = 135 * Math.PI / 180;
                Point pOm = _c.ToanPhan ? new Point(pCen.X + radInPx * Math.Cos(aOm), pCen.Y + radInPx * Math.Sin(aOm)) : pc[Math.Max(1, pc.Count / 4)];
                Point elb = new Point(pOm.X + (nho ? 8 : 12), pOm.Y - (nho ? 10 : 14));
                double len = nho ? 28 : 48;
                VeMuiTen(cv, elb.X, elb.Y, pOm.X, pOm.Y, clOm, 0.9, false, true);
                VeDoan(cv, elb.X, elb.Y, elb.X + len, elb.Y, clOm, 0.9, false);
                ThemChu(cv, elb.X + len / 2, elb.Y - 8, "オモテ面", clOm, fontSize - 0.5, true);
            }
            else
            {
                double aOm = 150 * Math.PI / 180;
                Point pOm = _c.ToanPhan ? new Point(pCen.X + radOutPx * Math.Cos(aOm), pCen.Y + radOutPx * Math.Sin(aOm)) : pc[Math.Max(1, pc.Count / 6)];
                Point elb = new Point(pOm.X - (nho ? 10 : 18), pOm.Y + (nho ? 12 : 20));
                double len = nho ? 32 : 56;
                VeMuiTen(cv, elb.X, elb.Y, pOm.X, pOm.Y, clOm, 0.9, false, true);
                VeDoan(cv, elb.X, elb.Y, elb.X - len, elb.Y, clOm, 0.9, false);
                ThemChu(cv, elb.X - len / 2, elb.Y - 8, "オモテ面", clOm, fontSize, true);
            }
        }

        private void ThucHienVe2D()
        {
            string bango = _tbN.Text.Trim();
            if (bango.Length == 0 || bango.IndexOfAny(System.IO.Path.GetInvalidFileNameChars()) >= 0)
            {
                _loi.Text = "Nhập bango (N) hợp lệ.";
                return;
            }
            if (!MauVe.DocSo(_cbT.Text, out double t) || t <= 0)
            {
                _loi.Text = "Nhập độ dày T là số > 0.";
                return;
            }
            _c.T = LayTThuc();
            var mau = new MauBienDang
            {
                Ten = "cuon",
                Nhom = "tam_cuon",
            };
            mau.ThamSo.Add(new OThamSo { Ten = "x", GiaTri = MauVe.TinhChieuDaiCuon(_c).ToString("0.##", CultureInfo.InvariantCulture) });
            mau.ThamSo.Add(new OThamSo { Ten = "y", GiaTri = _c.Y.ToString("0.##", CultureInfo.InvariantCulture) });
            mau.ThamSo.Add(new OThamSo { Ten = "r", TrongThamSo = true, GiaTri = _c.R.ToString("0.##", CultureInfo.InvariantCulture) });
            mau.ThamSo.Add(new OThamSo { Ten = "g", TrongThamSo = true, GiaTri = _c.Goc.ToString("0.##", CultureInfo.InvariantCulture) });
            mau.ThamSo.Add(new OThamSo { Ten = "m", TrongThamSo = true, GiaTri = _c.RTheoNgoai ? "1" : "0" });
            mau.ThamSo.Add(new OThamSo { Ten = "omote", TrongThamSo = true, GiaTri = _c.OmoteNgoai ? "1" : "0" });
            if (!_c.ToanPhan)
            {
                mau.ThamSo.Add(new OThamSo { Ten = "l1", TrongThamSo = true, GiaTri = _c.L1.ToString("0.##", CultureInfo.InvariantCulture) });
                mau.ThamSo.Add(new OThamSo { Ten = "l2", TrongThamSo = true, GiaTri = _c.L2.ToString("0.##", CultureInfo.InvariantCulture) });
                mau.ThamSo.Add(new OThamSo { Ten = "huong", TrongThamSo = true, GiaTri = _c.Huong.ToString(CultureInfo.InvariantCulture) });
            }

            string thuMuc = System.IO.Path.Combine(System.IO.Path.GetTempPath(), "ohta_giacong", Guid.NewGuid().ToString("N"));
            Mouse.OverrideCursor = Cursors.Wait;
            try
            {
                Directory.CreateDirectory(thuMuc);
                string viec = System.IO.Path.Combine(thuMuc, "viec.json");
                File.WriteAllText(viec, MauVe.TaoViec(_ve.MoiTruong, thuMuc, _ve.ThuVien, mau, bango, _c.T,
                    MauVe.DongFname(bango, _cbM.Text, _cbT.Text, _tbQ.Text, _cbZ.Text), _chkChiHinh.IsChecked == true));
                KetQuaVe kq = MauVe.DocKetQua(_ve.Ve(viec));
                if (kq.Loi != null || kq.Tep == null || !File.Exists(kq.Tep))
                {
                    _loi.Text = kq.Loi ?? "ve.py không ra tệp DXF.";
                    Directory.Delete(thuMuc, true);
                    return;
                }
                Dxf = kq.Tep;
                CoCanhBao = kq.CanhBao.Count > 0;
                KetQua = CoCanhBao ? "Cảnh báo: " + string.Join("; ", kq.CanhBao) : "Vẽ xong " + bango + " — pick điểm trên CAD.";
                DialogResult = true;
            }
            catch (Exception ex)
            {
                _loi.Text = ex.Message;
                try { Directory.Delete(thuMuc, true); } catch (Exception) { }
            }
            finally { Mouse.OverrideCursor = null; }
        }

        private void ThucHienXuat3D()
        {
            _c.T = LayTThuc();
            Xuat3D = new CuonThongSo
            {
                ToanPhan = _c.ToanPhan,
                R = _c.R,
                Goc = _c.Goc,
                Y = _c.Y,
                T = _c.T,
                RTheoNgoai = _c.RTheoNgoai,
                OmoteNgoai = _c.OmoteNgoai,
                L1 = _c.L1,
                L2 = _c.L2,
                Huong = _c.Huong,
            };
            DialogResult = true;
        }

        private void ThemHangNutInOut(Grid g, string nhan, bool giaTri, Action<bool> chon)
        {
            var p = new Grid();
            p.ColumnDefinitions.Add(new ColumnDefinition());
            p.ColumnDefinitions.Add(new ColumnDefinition());
            var bIn = NutInOut("In", !giaTri);
            var bOut = NutInOut("Out", giaTri);
            bIn.Click += (s, e) => chon(false);
            bOut.Click += (s, e) => chon(true);
            Grid.SetColumn(bOut, 1);
            p.Children.Add(bIn);
            p.Children.Add(bOut);
            ThemHangControl(g, nhan, p);
        }

        private void ThemHang(Grid g, string nhan, TextBox tb, string khoaSang)
        {
            if (khoaSang != null)
                tb.GotFocus += (s, e) => { _sang = khoaSang; VeTatCa(); };
            ThemHangControl(g, nhan, tb);
        }

        private static void ThemHangControl(Grid g, string nhan, UIElement ctl)
        {
            int r = g.RowDefinitions.Count;
            g.RowDefinitions.Add(new RowDefinition { Height = GridLength.Auto });
            var lb = new TextBlock { Text = nhan, Foreground = Br("#D1D5DB"), VerticalAlignment = VerticalAlignment.Center, FontSize = 12, Margin = new Thickness(0, 3, 6, 3) };
            if (ctl is FrameworkElement fe) fe.Margin = new Thickness(0, 3, 0, 3);
            Grid.SetRow(lb, r);
            Grid.SetRow(ctl, r);
            Grid.SetColumn(ctl, 1);
            g.Children.Add(lb);
            g.Children.Add(ctl);
        }

        private static void ThemOChieu(Grid g, int col, string tieuDe, string phu, Canvas cv)
        {
            var box = new Border { Background = NenToi, BorderBrush = Vien, BorderThickness = new Thickness(1), CornerRadius = new CornerRadius(5), Margin = new Thickness(col == 0 ? 0 : 4, 0, col == 2 ? 0 : 4, 0) };
            var sp = new DockPanel();
            var hd = new DockPanel { Background = Br("#17191E") };
            hd.Children.Add(new TextBlock { Text = tieuDe, Foreground = Trang, FontWeight = FontWeights.SemiBold, FontSize = 11, Margin = new Thickness(6, 3, 0, 3) });
            var lbPhu = new TextBlock { Text = phu, Foreground = XamNhat, FontSize = 10, HorizontalAlignment = HorizontalAlignment.Right, Margin = new Thickness(0, 3, 6, 3) };
            DockPanel.SetDock(lbPhu, Dock.Right);
            hd.Children.Add(lbPhu);
            DockPanel.SetDock(hd, Dock.Top);
            sp.Children.Add(hd);
            sp.Children.Add(new Viewbox { Child = cv, Stretch = Stretch.Uniform });
            box.Child = sp;
            Grid.SetColumn(box, col);
            g.Children.Add(box);
        }

        private static Vector VecDonVi(Vector v) => v.Length > 1e-6 ? v / v.Length : new Vector(1, 0);
        private static Brush Br(string hex) => (Brush)new BrushConverter().ConvertFromString(hex);
        private static TextBlock TieuDeNhom(string s) => new TextBlock { Text = s, Foreground = Cam, FontWeight = FontWeights.SemiBold, FontSize = 12, Margin = new Thickness(0, 8, 0, 4) };
        private static Grid Luoi2Cot()
        {
            var g = new Grid();
            g.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });
            g.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(105) });
            return g;
        }
        private static TextBox OText(string s) => new TextBox { Text = s, Background = NenO, Foreground = Trang, BorderBrush = Vien, Padding = new Thickness(5, 3, 5, 3), FontSize = 12 };
        private static readonly ControlTemplate DarkComboEditableTemplate = (ControlTemplate)XamlReader.Parse(
            "<ControlTemplate xmlns='http://schemas.microsoft.com/winfx/2006/xaml/presentation' xmlns:x='http://schemas.microsoft.com/winfx/2006/xaml' TargetType='ComboBox'>" +
            "<Grid>" +
            "<Border Background='#121316' BorderBrush='#353840' BorderThickness='1' CornerRadius='3'/>" +
            "<TextBox x:Name='PART_EditableTextBox' Margin='3,2,22,2' Background='#121316' Foreground='#F8FAFC' CaretBrush='#F8FAFC' BorderThickness='0' VerticalContentAlignment='Center'/>" +
            "<ToggleButton IsChecked='{Binding IsDropDownOpen, Mode=TwoWay, RelativeSource={RelativeSource TemplatedParent}}' ClickMode='Press' Focusable='False' Background='Transparent' BorderThickness='0' HorizontalAlignment='Right' Width='20'>" +
            "<ToggleButton.Template><ControlTemplate TargetType='ToggleButton'><Border Background='Transparent'><Path Data='M 0 0 L 4 4 L 8 0 Z' Fill='#CBD5E1' HorizontalAlignment='Center' VerticalAlignment='Center'/></Border></ControlTemplate></ToggleButton.Template>" +
            "</ToggleButton>" +
            "<Popup x:Name='PART_Popup' Placement='Bottom' IsOpen='{TemplateBinding IsDropDownOpen}' AllowsTransparency='True' Focusable='False' PopupAnimation='Slide'>" +
            "<Border MinWidth='{TemplateBinding ActualWidth}' MaxHeight='220' Background='#121316' BorderBrush='#353840' BorderThickness='1'>" +
            "<ScrollViewer SnapsToDevicePixels='True'><ItemsPresenter/></ScrollViewer>" +
            "</Border></Popup></Grid></ControlTemplate>");

        private static readonly ControlTemplate DarkComboReadonlyTemplate = (ControlTemplate)XamlReader.Parse(
            "<ControlTemplate xmlns='http://schemas.microsoft.com/winfx/2006/xaml/presentation' xmlns:x='http://schemas.microsoft.com/winfx/2006/xaml' TargetType='ComboBox'>" +
            "<Grid>" +
            "<ToggleButton IsChecked='{Binding IsDropDownOpen, Mode=TwoWay, RelativeSource={RelativeSource TemplatedParent}}' ClickMode='Press' Focusable='False'>" +
            "<ToggleButton.Template><ControlTemplate TargetType='ToggleButton'>" +
            "<Border Background='#121316' BorderBrush='#353840' BorderThickness='1' CornerRadius='3'>" +
            "<Path Data='M 0 0 L 4 4 L 8 0 Z' Fill='#CBD5E1' HorizontalAlignment='Right' VerticalAlignment='Center' Margin='0,0,7,0'/>" +
            "</Border></ControlTemplate></ToggleButton.Template></ToggleButton>" +
            "<ContentPresenter IsHitTestVisible='False' Content='{TemplateBinding SelectionBoxItem}' ContentTemplate='{TemplateBinding SelectionBoxItemTemplate}' Margin='6,3,22,3' VerticalAlignment='Center' HorizontalAlignment='Left'/>" +
            "<Popup x:Name='PART_Popup' Placement='Bottom' IsOpen='{TemplateBinding IsDropDownOpen}' AllowsTransparency='True' Focusable='False' PopupAnimation='Slide'>" +
            "<Border MinWidth='{TemplateBinding ActualWidth}' MaxHeight='220' Background='#121316' BorderBrush='#353840' BorderThickness='1'>" +
            "<ScrollViewer SnapsToDevicePixels='True'><ItemsPresenter/></ScrollViewer>" +
            "</Border></Popup></Grid></ControlTemplate>");

        private static ComboBox OCombo(bool editable)
        {
            var cb = new ComboBox
            {
                IsEditable = editable,
                Background = NenO,
                Foreground = Trang,
                BorderBrush = Vien,
                FontSize = 12,
                Template = editable ? DarkComboEditableTemplate : DarkComboReadonlyTemplate,
            };
            var itemStyle = new Style(typeof(ComboBoxItem));
            itemStyle.Setters.Add(new Setter(Control.BackgroundProperty, NenO));
            itemStyle.Setters.Add(new Setter(Control.ForegroundProperty, Trang));
            itemStyle.Setters.Add(new Setter(Control.PaddingProperty, new Thickness(6, 4, 6, 4)));
            var hover = new Trigger { Property = UIElement.IsMouseOverProperty, Value = true };
            hover.Setters.Add(new Setter(Control.BackgroundProperty, Br("#3A2A1D")));
            hover.Setters.Add(new Setter(Control.ForegroundProperty, Br("#FFD3A3")));
            itemStyle.Triggers.Add(hover);
            cb.ItemContainerStyle = itemStyle;
            return cb;
        }
        private static Button NutCheDo(string s) => new Button { Content = s, Padding = new Thickness(10, 4, 10, 4), Margin = new Thickness(0, 0, 6, 0), BorderThickness = new Thickness(1), FontSize = 12 };
        private static Button NutInOut(string s, bool bat) => new Button { Content = s, Padding = new Thickness(0, 3, 0, 3), Margin = new Thickness(1, 0, 1, 0), Background = bat ? Br("#3A2A1D") : NenO, BorderBrush = bat ? Cam : Vien, Foreground = bat ? Br("#FFD3A3") : XamNhat, FontSize = 12 };
        private static Button NutChinh(string s, string bg) => new Button { Content = s, Padding = new Thickness(12, 5, 12, 5), Margin = new Thickness(0, 0, 6, 0), Background = Br(bg), BorderBrush = Br(bg), Foreground = Brushes.White, FontWeight = FontWeights.SemiBold };

        private static Rectangle HinhChuNhat(double x, double y, double w, double h, Brush st, double sw)
        {
            var r = new Rectangle { Width = Math.Max(w, 1), Height = Math.Max(h, 1), Stroke = st, StrokeThickness = sw };
            Canvas.SetLeft(r, x); Canvas.SetTop(r, y);
            return r;
        }
        private static void VeDoan(Canvas cv, double x1, double y1, double x2, double y2, Brush cl, double w, bool dash)
        {
            var l = new Line { X1 = x1, Y1 = y1, X2 = x2, Y2 = y2, Stroke = cl, StrokeThickness = w };
            if (dash) l.StrokeDashArray = new DoubleCollection { 3, 2 };
            cv.Children.Add(l);
        }
        private static void VeMuiTen(Canvas cv, double x1, double y1, double x2, double y2, Brush cl, double w, bool dau, bool cuoi)
        {
            VeDoan(cv, x1, y1, x2, y2, cl, w, false);
            var u = VecDonVi(new Vector(x2 - x1, y2 - y1));
            var n = new Vector(-u.Y, u.X);
            if (cuoi) VeDauMui(cv, new Point(x2, y2), u, n, cl);
            if (dau) VeDauMui(cv, new Point(x1, y1), -u, n, cl);
        }
        private static void VeDauMui(Canvas cv, Point p, Vector u, Vector n, Brush cl)
        {
            var poly = new Polygon
            {
                Fill = cl,
                Points = new PointCollection { p, p - u * 6 + n * 2.5, p - u * 6 - n * 2.5 },
            };
            cv.Children.Add(poly);
        }
        private static void ThemChu(Canvas cv, double x, double y, string t, Brush cl, double sz, bool bold)
        {
            var tb = new TextBlock { Text = t, Foreground = cl, FontSize = sz, FontWeight = bold ? FontWeights.SemiBold : FontWeights.Normal };
            Canvas.SetLeft(tb, x - t.Length * sz * 0.27);
            Canvas.SetTop(tb, y - sz * 0.65);
            cv.Children.Add(tb);
        }
        private static void ThemChuXoay(Canvas cv, double x, double y, string t, Brush cl, double sz, double deg)
        {
            var tb = new TextBlock
            {
                Text = t,
                Foreground = cl,
                FontSize = sz,
                FontWeight = FontWeights.SemiBold,
                RenderTransformOrigin = new Point(0.5, 0.5),
                RenderTransform = new RotateTransform(deg),
            };
            tb.Measure(new Size(double.PositiveInfinity, double.PositiveInfinity));
            Canvas.SetLeft(tb, x - tb.DesiredSize.Width / 2);
            Canvas.SetTop(tb, y - tb.DesiredSize.Height / 2);
            cv.Children.Add(tb);
        }
        private static void VeTruc2D(Canvas cv, double ox, double oy, string h, Brush ch, string v, Brush c, int vDir)
        {
            VeMuiTen(cv, ox, oy, ox + 14, oy, ch, 1.2, false, true);
            ThemChu(cv, ox + 20, oy, h, ch, 9, true);
            VeMuiTen(cv, ox, oy, ox, oy + vDir * 14, c, 1.2, false, true);
            ThemChu(cv, ox, oy + vDir * 20, v, c, 9, true);
        }

        private sealed class UniformGridCompat : Grid
        {
            public UniformGridCompat()
            {
                Margin = new Thickness(0, 0, 0, 6);
                ColumnDefinitions.Add(new ColumnDefinition());
                ColumnDefinitions.Add(new ColumnDefinition());
            }
            protected override void OnVisualChildrenChanged(DependencyObject visualAdded, DependencyObject visualRemoved)
            {
                base.OnVisualChildrenChanged(visualAdded, visualRemoved);
                for (int i = 0; i < Children.Count; i++) SetColumn(Children[i], i);
            }
        }
    }
}
