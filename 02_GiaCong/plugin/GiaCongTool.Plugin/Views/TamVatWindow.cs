using System;
using System.Collections.Generic;
using System.Globalization;
using System.IO;
using System.Linq;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Controls.Primitives;
using System.Windows.Media;
using System.Windows.Shapes;
using GiaCongTool.Core;
using GiaCongTool.Services;

namespace GiaCongTool.Views
{
    public sealed class TamVatWindow : Window
    {
        private static readonly Brush NenToi = Br("#0B0D10");
        private static readonly Brush NenPanel = Br("#1C1D21");
        private static readonly Brush NenO = Br("#121316");
        private static readonly Brush Vien = Br("#353840");
        private static readonly Brush Cam = Br("#E08A3C");
        private static readonly Brush Vang = Br("#FFD84D");
        private static readonly Brush Do = Br("#FF6B6B");
        private static readonly Brush XanhDuong = Br("#4FC3FF");
        private static readonly Brush Trang = Br("#F8FAFC");
        private static readonly Brush XamNhat = Br("#9CA3AF");

        private readonly ChayVePy _ve;
        private readonly VatThongSo _v = new VatThongSo();
        private readonly List<FnameVatLieu> _catalog;
        private readonly Dictionary<string, double> _bangTThuc;
        private readonly VungBanVeVat _vung;

        private readonly TextBox _tbA = OText("200");
        private readonly TextBox _tbB = OText("100");
        private readonly TextBox _tbGoc = OText("60");
        private readonly CheckBox _chkDaGiac = new CheckBox { Content = "Đa giác tuỳ chỉnh (nhập toạ độ đỉnh)", Foreground = Br("#CBD5E1"), Margin = new Thickness(0, 6, 0, 2) };
        private readonly TextBox _tbDinh = OText("0,0; 220,0; 180,120; 0,120");
        private readonly StackPanel _panelDaGiac = new StackPanel { Visibility = Visibility.Collapsed };
        private readonly Button _btnMatTruoc = NutCheDo("Mặt trước (オモテ)");
        private readonly Button _btnMatSau = NutCheDo("Mặt sau (ウラ)");
        private readonly CheckBox _chkKegaki = new CheckBox { Content = "Khắc 3-KEGAKI tại vị trí k", Foreground = Br("#CBD5E1"), IsChecked = true, Margin = new Thickness(0, 6, 0, 0) };
        private readonly CheckBox _chkGuro = new CheckBox { Content = "Đơn Guro (45° t6→5.4 / t9→8.4)", Foreground = Br("#CBD5E1"), Margin = new Thickness(0, 4, 0, 0) };

        private readonly TextBox _tbN = OText("");
        private readonly ComboBox _cbM = OCombo(true);
        private readonly ComboBox _cbT = OCombo(true);
        private readonly TextBox _tbTThuc = OText("6");
        private readonly TextBox _tbQ = OText("1");
        private readonly ComboBox _cbZ = OCombo(true);
        private readonly CheckBox _chkChiHinh = new CheckBox { Content = "Chỉ hình (bỏ F-name + Khung_IN)", Foreground = Br("#CBD5E1"), Margin = new Thickness(0, 6, 0, 0) };

        private readonly TextBlock _tbK = new TextBlock { FontSize = 15, FontWeight = FontWeights.Bold, Foreground = Vang, Margin = new Thickness(0, 4, 0, 0) };
        private readonly TextBlock _tbCanhChon = new TextBlock { FontSize = 11.5, Foreground = XanhDuong, Margin = new Thickness(0, 2, 0, 0), TextWrapping = TextWrapping.Wrap };
        private readonly TextBlock _tbDieuKien = new TextBlock { TextWrapping = TextWrapping.Wrap, FontSize = 11.5 };
        private readonly Border _boxDieuKien = new Border { BorderThickness = new Thickness(1), CornerRadius = new CornerRadius(4), Padding = new Thickness(7, 5, 7, 5), Margin = new Thickness(0, 6, 0, 0) };
        private readonly TextBlock _loi = new TextBlock { Foreground = Br("#FCA5A5"), TextWrapping = TextWrapping.Wrap, Margin = new Thickness(0, 4, 0, 0) };
        private readonly Canvas _cvXemTruoc = new Canvas { Width = 520, Height = 520, ClipToBounds = true };

        private bool _dangCapNhat;

        public string Dxf { get; private set; }
        public string KetQua { get; private set; }
        public bool CoCanhBao { get; private set; }
        public bool ChonVung { get; private set; }
        public bool TrinhBayVung { get; private set; }
        public VatThongSo ThongSoKetQua => _v;
        public VungBanVeVat VungDaChon => _vung;
        public List<string> FnameKetQua { get; private set; }
        public bool ChiHinhKetQua => _chkChiHinh.IsChecked == true;

        public TamVatWindow(ChayVePy ve, VungBanVeVat vung = null)
        {
            _ve = ve;
            _vung = vung;
            _catalog = MauVe.DocCatalogFname(ve.GocOhta);
            _bangTThuc = MauVe.DocBangTThuc(ve.GocOhta);

            Title = "Tấm gia công vát (開先) — VK-2000";
            Width = 940;
            Height = 690;
            ResizeMode = ResizeMode.NoResize;
            WindowStartupLocation = WindowStartupLocation.CenterScreen;
            Background = NenToi;
            Foreground = Trang;

            NapGiaTriBanDau();

            var goc = new Grid { Margin = new Thickness(10) };
            goc.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(370) });
            goc.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });

            var trai = TaoPanelTrai();
            Grid.SetColumn(trai, 0);
            goc.Children.Add(trai);

            var phai = TaoPanelPhai();
            Grid.SetColumn(phai, 1);
            goc.Children.Add(phai);

            Content = goc;
            CapNhatXemTruoc();
        }

        private void NapGiaTriBanDau()
        {
            _tbN.Text = GiaCongCommands.TenBanVeMacDinh();
            foreach (var item in _catalog)
                _cbM.Items.Add(item.M);
            _cbM.Text = "SS400";
            NapTTheoVatLieu("SS400");
            _cbT.Text = "6.0";
            _tbTThuc.Text = "6";
            _cbZ.Text = "SS400";

            if (_vung != null)
            {
                if (_vung.Dinh.Count >= 3)
                {
                    _chkDaGiac.IsChecked = true;
                    _panelDaGiac.Visibility = Visibility.Visible;
                    double minX = _vung.Dinh.Min(p => p.X);
                    double minY = _vung.Dinh.Min(p => p.Y);
                    _tbDinh.Text = string.Join("; ", _vung.Dinh.Select(p =>
                        Math.Round(p.X - minX, 2).ToString(CultureInfo.InvariantCulture) + "," +
                        Math.Round(p.Y - minY, 2).ToString(CultureInfo.InvariantCulture)));
                    _v.DatDaGiac(_vung.Dinh);
                }
                if (_vung.Rong > 0) _tbA.Text = Math.Round(_vung.Rong, 2).ToString(CultureInfo.InvariantCulture);
                if (_vung.Cao > 0) _tbB.Text = Math.Round(_vung.Cao, 2).ToString(CultureInfo.InvariantCulture);
                if (!string.IsNullOrWhiteSpace(_vung.N)) _tbN.Text = _vung.N;
                if (!string.IsNullOrWhiteSpace(_vung.M)) _cbM.Text = _vung.M;
                if (!string.IsNullOrWhiteSpace(_vung.T))
                {
                    _cbT.Text = _vung.T;
                    _tbTThuc.Text = _vung.T;
                }
                if (!string.IsNullOrWhiteSpace(_vung.Q)) _tbQ.Text = _vung.Q;
                if (!string.IsNullOrWhiteSpace(_vung.Z)) _cbZ.Text = _vung.Z;
            }
        }

        private UIElement TaoPanelTrai()
        {
            var khung = new Border { Background = NenPanel, BorderBrush = Vien, BorderThickness = new Thickness(1), CornerRadius = new CornerRadius(6), Padding = new Thickness(10), Margin = new Thickness(0, 0, 8, 0) };
            var dock = new DockPanel();

            var chan = new StackPanel { Margin = new Thickness(0, 6, 0, 0) };
            chan.Children.Add(_loi);
            var hangNut = new UniformGrid { Columns = 2, Margin = new Thickness(0, 6, 0, 0) };
            var btnVe = new Button { Content = "Vẽ & Chèn (Pick điểm)", Height = 32, Background = Cam, Foreground = Brushes.White, FontWeight = FontWeights.SemiBold, BorderThickness = new Thickness(0), Margin = new Thickness(0, 0, 4, 0), Cursor = System.Windows.Input.Cursors.Hand };
            btnVe.Click += (s, e) => XuatDxf();
            var btnTrinhBay = new Button
            {
                Content = "Trình bày vào vùng",
                Height = 32,
                Background = _vung != null ? Br("#2563EB") : Br("#2B2E36"),
                Foreground = _vung != null ? Brushes.White : XamNhat,
                IsEnabled = _vung != null,
                FontWeight = FontWeights.SemiBold,
                BorderThickness = new Thickness(0),
                Margin = new Thickness(4, 0, 0, 0),
                Cursor = System.Windows.Input.Cursors.Hand
            };
            btnTrinhBay.Click += (s, e) => XuatVaoVung();
            hangNut.Children.Add(btnVe);
            hangNut.Children.Add(btnTrinhBay);
            chan.Children.Add(hangNut);
            DockPanel.SetDock(chan, Dock.Bottom);
            dock.Children.Add(chan);

            var cuon = new ScrollViewer { VerticalScrollBarVisibility = ScrollBarVisibility.Auto };
            var noi = new StackPanel();

            var btnChonVung = new Button
            {
                Content = _vung == null ? "⬚ Chọn vùng bản vẽ trên CAD" : $"⬚ Đã chọn vùng ({Math.Round(_vung.Rong, 1)} × {Math.Round(_vung.Cao, 1)}) — Chọn lại",
                Height = 30,
                Background = Br("#1E293B"),
                Foreground = XanhDuong,
                BorderBrush = XanhDuong,
                BorderThickness = new Thickness(1),
                FontWeight = FontWeights.SemiBold,
                Margin = new Thickness(0, 0, 0, 8),
                Cursor = System.Windows.Input.Cursors.Hand
            };
            btnChonVung.Click += (s, e) => { ChonVung = true; DialogResult = false; };
            noi.Children.Add(btnChonVung);

            noi.Children.Add(TieuDeMuc("1. Biên dạng & Góc vát"));
            var luoiKT = new UniformGrid { Columns = 3 };
            luoiKT.Children.Add(OO("A dài (mm)", _tbA));
            luoiKT.Children.Add(OO("B rộng (mm)", _tbB));
            luoiKT.Children.Add(OO("Góc x (°)", _tbGoc));
            noi.Children.Add(luoiKT);

            var gocNhanh = new UniformGrid { Columns = 3, Margin = new Thickness(0, 4, 0, 0) };
            foreach (double g in new[] { 35.0, 45.0, 60.0 })
            {
                var bg = NutCheDo(g.ToString(CultureInfo.InvariantCulture) + "°");
                bg.Margin = new Thickness(0, 0, 4, 0);
                bg.Click += (s, e) => { _tbGoc.Text = g.ToString(CultureInfo.InvariantCulture); };
                gocNhanh.Children.Add(bg);
            }
            noi.Children.Add(gocNhanh);

            noi.Children.Add(_chkDaGiac);
            _panelDaGiac.Children.Add(OO("Đỉnh đa giác (x,y; x,y; ...)", _tbDinh));
            noi.Children.Add(_panelDaGiac);

            noi.Children.Add(TieuDeMuc("2. Mặt vát & Đường khắc (chọn cạnh trên hình →)"));
            var luoiMat = new UniformGrid { Columns = 2, Margin = new Thickness(0, 2, 0, 0) };
            _btnMatTruoc.Click += (s, e) => { _v.MatTruoc = true; _chkKegaki.IsChecked = true; CapNhatXemTruoc(); };
            _btnMatSau.Click += (s, e) => { _v.MatTruoc = false; _chkKegaki.IsChecked = false; CapNhatXemTruoc(); };
            luoiMat.Children.Add(_btnMatTruoc);
            luoiMat.Children.Add(_btnMatSau);
            noi.Children.Add(luoiMat);

            noi.Children.Add(_chkKegaki);
            noi.Children.Add(_chkGuro);
            noi.Children.Add(_tbK);
            noi.Children.Add(_tbCanhChon);

            _boxDieuKien.Child = _tbDieuKien;
            noi.Children.Add(_boxDieuKien);

            noi.Children.Add(TieuDeMuc("3. F-NAME"));
            noi.Children.Add(OO("N= (Tên tấm)", _tbN));
            var luoiMZ = new UniformGrid { Columns = 2 };
            luoiMZ.Children.Add(OO("M= (Vật liệu)", _cbM));
            luoiMZ.Children.Add(OO("Z= (Vật liệu Z)", _cbZ));
            noi.Children.Add(luoiMZ);
            var luoiTQ = new UniformGrid { Columns = 3 };
            luoiTQ.Children.Add(OO("T= (Dày)", _cbT));
            luoiTQ.Children.Add(OO("T thực", _tbTThuc));
            luoiTQ.Children.Add(OO("Q= (SL)", _tbQ));
            noi.Children.Add(luoiTQ);
            noi.Children.Add(_chkChiHinh);

            _tbA.TextChanged += (s, e) => CapNhatXemTruoc();
            _tbB.TextChanged += (s, e) => CapNhatXemTruoc();
            _tbGoc.TextChanged += (s, e) => CapNhatXemTruoc();
            _tbTThuc.TextChanged += (s, e) => CapNhatXemTruoc();
            _tbDinh.TextChanged += (s, e) => CapNhatXemTruoc();
            _chkDaGiac.Checked += (s, e) => { _panelDaGiac.Visibility = Visibility.Visible; _tbA.IsEnabled = false; _tbB.IsEnabled = false; CapNhatXemTruoc(); };
            _chkDaGiac.Unchecked += (s, e) => { _panelDaGiac.Visibility = Visibility.Collapsed; _tbA.IsEnabled = true; _tbB.IsEnabled = true; CapNhatXemTruoc(); };
            _chkKegaki.Checked += (s, e) => CapNhatXemTruoc();
            _chkKegaki.Unchecked += (s, e) => CapNhatXemTruoc();
            _chkGuro.Checked += (s, e) => CapNhatXemTruoc();
            _chkGuro.Unchecked += (s, e) => CapNhatXemTruoc();
            _cbM.SelectionChanged += (s, e) => { if (!_dangCapNhat && _cbM.SelectedItem is string m) NapTTheoVatLieu(m); };
            _cbT.SelectionChanged += (s, e) => CapNhatTThucTuT();
            _cbT.KeyUp += (s, e) => CapNhatTThucTuT();

            cuon.Content = noi;
            dock.Children.Add(cuon);
            khung.Child = dock;
            return khung;
        }

        private UIElement TaoPanelPhai()
        {
            var khung = new Border { Background = NenO, BorderBrush = Vien, BorderThickness = new Thickness(1), CornerRadius = new CornerRadius(6), Padding = new Thickness(10) };
            var dock = new DockPanel();
            var tieuDe = new TextBlock { Text = "Xem trước — kích trực tiếp vào các cạnh trên hình để bật/tắt vát", Foreground = XamNhat, FontWeight = FontWeights.SemiBold, Margin = new Thickness(0, 0, 0, 6) };
            DockPanel.SetDock(tieuDe, Dock.Top);
            dock.Children.Add(tieuDe);
            dock.Children.Add(new Viewbox { Child = _cvXemTruoc, Stretch = Stretch.Uniform });
            khung.Child = dock;
            return khung;
        }

        private void NapTTheoVatLieu(string m)
        {
            _dangCapNhat = true;
            try
            {
                _cbT.Items.Clear();
                var item = _catalog.FirstOrDefault(x => string.Equals(x.M, m, StringComparison.OrdinalIgnoreCase));
                if (item != null)
                {
                    foreach (string t in item.TList)
                        _cbT.Items.Add(t);
                    if (!string.IsNullOrWhiteSpace(item.Z))
                        _cbZ.Text = item.Z;
                }
            }
            finally { _dangCapNhat = false; }
        }

        private void CapNhatTThucTuT()
        {
            if (So(_cbT.Text, out double t))
            {
                string key = t.ToString("0.##", CultureInfo.InvariantCulture);
                double tt = _bangTThuc.TryGetValue(key, out double v) ? v : t;
                _tbTThuc.Text = tt.ToString("0.##", CultureInfo.InvariantCulture);
            }
            CapNhatXemTruoc();
        }

        private bool DocThongSo()
        {
            if (_chkDaGiac.IsChecked == true)
            {
                var pts = VatThongSo.ParseDinh(_tbDinh.Text);
                if (pts.Count < 3) { _loi.Text = "Đa giác cần ít nhất 3 đỉnh (x,y; ...)."; return false; }
                _v.DatDaGiac(pts);
            }
            else
            {
                if (!So(_tbA.Text, out double a) || a <= 0) { _loi.Text = "A phải > 0."; return false; }
                if (!So(_tbB.Text, out double b) || b <= 0) { _loi.Text = "B phải > 0."; return false; }
                _v.DatChuNhat(a, b);
            }

            if (!So(_tbGoc.Text, out double goc) || goc <= 0 || goc >= 90) { _loi.Text = "Góc vát phải trong (0, 90)°."; return false; }
            if (!So(_cbT.Text, out double t) || t <= 0) { _loi.Text = "Độ dày T phải > 0."; return false; }
            double tThuc = So(_tbTThuc.Text, out double tt) && tt > 0 ? tt : t;

            _v.GocVat = goc;
            _v.T = t;
            _v.TThuc = tThuc;
            _v.LaDonGuro = _chkGuro.IsChecked == true;
            _v.KhacKegaki = _chkKegaki.IsChecked == true;
            _loi.Text = "";
            return true;
        }

        private void CapNhatXemTruoc()
        {
            ToNut(_btnMatTruoc, _v.MatTruoc);
            ToNut(_btnMatSau, !_v.MatTruoc);

            _cvXemTruoc.Children.Clear();
            if (!DocThongSo())
                return;

            double k = _v.TinhK();
            _tbK.Text = string.Format(CultureInfo.InvariantCulture, "k = {0:0.00} mm", k);
            _tbCanhChon.Text = "Đang vát " + _v.CanhChon.Count + " cạnh: " +
                string.Join(", ", _v.CanhChon.OrderBy(i => i).Select(i => "#" + (i + 1) + " (" + Math.Round(_v.ChieuDaiCanh(i), 1) + ")"));

            var dk = VatQuyChuan.KiemDieuKien(_v);
            _boxDieuKien.Background = dk.Dat ? Br("#0F291E") : Br("#2D1618");
            _boxDieuKien.BorderBrush = dk.Dat ? Br("#10B981") : Do;
            _tbDieuKien.Foreground = dk.Dat ? Br("#6EE7B7") : Br("#FCA5A5");
            _tbDieuKien.Text = dk.TomTat;

            VePreview2D(k);
        }

        private void VePreview2D(double k)
        {
            var pts = _v.LayDinhHienTai();
            double minX = pts.Min(p => p.X), maxX = pts.Max(p => p.X);
            double minY = pts.Min(p => p.Y), maxY = pts.Max(p => p.Y);
            double a = Math.Max(maxX - minX, 1);
            double b = Math.Max(maxY - minY, 1);
            double scale = 270.0 / Math.Max(a, b);
            double w = a * scale;
            double h = b * scale;
            double ox = (520.0 - w) * 0.5;
            double oy = 40.0 + (280.0 - h) * 0.5;

            Func<Diem2D, Point> map = p => new Point(ox + (p.X - minX) * scale, oy + h - (p.Y - minY) * scale);

            var poly = new Polygon
            {
                Stroke = Trang,
                StrokeThickness = 1.6,
                Points = new PointCollection(pts.Select(map))
            };
            _cvXemTruoc.Children.Add(poly);

            for (int i = 0; i < pts.Count; i++)
            {
                Point p1 = map(pts[i]);
                Point p2 = map(pts[(i + 1) % pts.Count]);
                bool coK = VatThongSo.TinhDoanKegaki(pts, i, k, out Diem2D kd1, out Diem2D kd2);
                Point kp1 = coK ? map(kd1) : p1;
                Point kp2 = coK ? map(kd2) : p2;
                VeCanhTuongTac(i, p1, p2, kp1, kp2, _v.ChieuDaiCanh(i), k, coK);
            }

            ThemChu(ox + w * 0.5 - 55, oy + h * 0.5 - 10, (_v.MatTruoc ? "オモテ面" : "ウラ面") + "  " + _v.GocVat.ToString("0.#", CultureInfo.InvariantCulture) + "°", XanhDuong, 12);
            ThemChu(ox + w * 0.5 - 25, oy + h + 10, "A = " + Math.Round(a, 1).ToString(CultureInfo.InvariantCulture), XamNhat, 11);
            ThemChu(ox + w + 8, oy + h * 0.5 - 8, "B = " + Math.Round(b, 1).ToString(CultureInfo.InvariantCulture), XamNhat, 11);

            double tThuc = _v.TinhTThucHieuDung();
            double mcY = 390;
            double mcScale = Math.Min(65.0 / Math.Max(tThuc, 1.0), 160.0 / Math.Max(k + 25.0, 1.0));
            double mcK = k * mcScale;
            double mcT = tThuc * mcScale;
            double mcW = mcK + 70.0;
            double mcX = (520.0 - mcW) * 0.5;
            var mcPoly = new Polygon
            {
                Stroke = Trang,
                StrokeThickness = 1.8,
                Fill = Br("#1E293B"),
                Points = new PointCollection
                {
                    new Point(mcX, mcY + mcT),
                    new Point(mcX + mcW, mcY + mcT),
                    new Point(mcX + mcW, mcY),
                    new Point(mcX + mcK, mcY),
                }
            };
            _cvXemTruoc.Children.Add(mcPoly);
            ThemChu(mcX, mcY - 20, string.Format(CultureInfo.InvariantCulture, "Mặt cắt: t={0:0.##}  x={1:0.#}°  k={2:0.00}", tThuc, _v.GocVat, k), Vang, 11.5);
        }

        private void VeCanhTuongTac(int idx, Point p1, Point p2, Point kp1, Point kp2, double lenMm, double k, bool coK)
        {
            bool chon = _v.CoCanh(idx);
            var vien = new Line
            {
                X1 = p1.X,
                Y1 = p1.Y,
                X2 = p2.X,
                Y2 = p2.Y,
                Stroke = chon ? Cam : Brushes.Transparent,
                StrokeThickness = chon ? 4.5 : 1.0
            };
            _cvXemTruoc.Children.Add(vien);

            if (chon && _v.KhacKegaki && k > 0 && coK)
            {
                _cvXemTruoc.Children.Add(new Line
                {
                    X1 = kp1.X,
                    Y1 = kp1.Y,
                    X2 = kp2.X,
                    Y2 = kp2.Y,
                    Stroke = Vang,
                    StrokeThickness = 1.5,
                    StrokeDashArray = new DoubleCollection { 5, 3 }
                });
            }

            var hit = new Line
            {
                X1 = p1.X,
                Y1 = p1.Y,
                X2 = p2.X,
                Y2 = p2.Y,
                Stroke = Brushes.Transparent,
                StrokeThickness = 16,
                Cursor = System.Windows.Input.Cursors.Hand,
                ToolTip = string.Format(CultureInfo.InvariantCulture, "Cạnh #{0} (L={1:0.#} mm) — bấm để bật/tắt vát", idx + 1, lenMm)
            };
            hit.MouseEnter += (s, e) => { if (!_v.CoCanh(idx)) { vien.Stroke = XanhDuong; vien.StrokeThickness = 3; } };
            hit.MouseLeave += (s, e) => { if (!_v.CoCanh(idx)) { vien.Stroke = Brushes.Transparent; vien.StrokeThickness = 1; } };
            hit.MouseLeftButtonDown += (s, e) => { _v.BatTatCanh(idx); CapNhatXemTruoc(); };
            _cvXemTruoc.Children.Add(hit);
        }

        private void ThemChu(double x, double y, string text, Brush mau, double size)
        {
            var tb = new TextBlock { Text = text, Foreground = mau, FontSize = size, FontWeight = FontWeights.SemiBold };
            Canvas.SetLeft(tb, x);
            Canvas.SetTop(tb, y);
            _cvXemTruoc.Children.Add(tb);
        }

        private List<string> LayFname()
        {
            string n = string.IsNullOrWhiteSpace(_tbN.Text) ? GiaCongCommands.TenBanVeMacDinh() : _tbN.Text.Trim();
            string m = string.IsNullOrWhiteSpace(_cbM.Text) ? "SS400" : _cbM.Text.Trim();
            string t = string.IsNullOrWhiteSpace(_cbT.Text) ? "6.0" : _cbT.Text.Trim();
            string q = string.IsNullOrWhiteSpace(_tbQ.Text) ? "1" : _tbQ.Text.Trim();
            var dong = MauVe.DongFname(n, m, t, q, _cbZ.Text ?? "");
            dong.Add("V=k");
            return dong;
        }

        private void XuatDxf()
        {
            if (!DocThongSo())
                return;
            try
            {
                string thuMucTam = System.IO.Path.Combine(System.IO.Path.GetTempPath(), "ohta_giacong", Guid.NewGuid().ToString("N"));
                Directory.CreateDirectory(thuMucTam);
                string bango = string.IsNullOrWhiteSpace(_tbN.Text) ? "vat" : _tbN.Text.Trim();
                string tepViec = System.IO.Path.Combine(thuMucTam, "viec.json");
                string jsonViec = VatQuyChuan.TaoViecVat(_ve.MoiTruong, thuMucTam, _ve.ThuVien, bango, _v, LayFname(), ChiHinhKetQua);
                File.WriteAllText(tepViec, jsonViec);
                KetQuaVe kq = MauVe.DocKetQua(_ve.Ve(tepViec));
                if (!string.IsNullOrEmpty(kq.Loi))
                {
                    _loi.Text = kq.Loi;
                    return;
                }
                Dxf = kq.Tep;
                CoCanhBao = kq.CanhBao.Count > 0;
                KetQua = kq.CanhBao.Count > 0 ? "Cảnh báo: " + string.Join(", ", kq.CanhBao) : "Đã vẽ tấm vát " + bango + ".";
                DialogResult = true;
            }
            catch (Exception ex)
            {
                _loi.Text = ex.Message;
            }
        }

        private void XuatVaoVung()
        {
            if (!DocThongSo() || _vung == null)
                return;
            FnameKetQua = LayFname();
            TrinhBayVung = true;
            DialogResult = true;
        }

        private static bool So(string s, out double v) =>
            double.TryParse((s ?? "").Trim().Replace(',', '.'), NumberStyles.Float, CultureInfo.InvariantCulture, out v);

        private static Brush Br(string hex) => (Brush)new BrushConverter().ConvertFromString(hex);

        private static TextBlock TieuDeMuc(string t) =>
            new TextBlock { Text = t, Foreground = Cam, FontWeight = FontWeights.SemiBold, Margin = new Thickness(0, 8, 0, 4) };

        private static StackPanel OO(string nhan, Control ctrl)
        {
            var p = new StackPanel { Margin = new Thickness(0, 0, 4, 4) };
            p.Children.Add(new TextBlock { Text = nhan, Foreground = XamNhat, FontSize = 11 });
            p.Children.Add(ctrl);
            return p;
        }

        private static TextBox OText(string giaTri) =>
            new TextBox { Text = giaTri, Background = NenO, Foreground = Trang, BorderBrush = Vien, Padding = new Thickness(5, 3, 5, 3), Margin = new Thickness(0, 2, 0, 0) };

        private static ComboBox OCombo(bool editable) =>
            new ComboBox { IsEditable = editable, Background = NenO, Foreground = Trang, BorderBrush = Vien, Margin = new Thickness(0, 2, 0, 0) };

        private static Button NutCheDo(string nhan) =>
            new Button { Content = nhan, Height = 26, Background = NenO, Foreground = Trang, BorderBrush = Vien, BorderThickness = new Thickness(1), Margin = new Thickness(0, 0, 3, 0), Cursor = System.Windows.Input.Cursors.Hand };

        private static void ToNut(Button b, bool chon)
        {
            b.Background = chon ? Cam : NenO;
            b.Foreground = chon ? Brushes.White : Trang;
            b.BorderBrush = chon ? Cam : Vien;
        }
    }
}
