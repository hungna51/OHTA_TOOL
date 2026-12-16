using System;
using System.Collections.Generic;
using System.Globalization;
using System.IO;
using System.Runtime.InteropServices;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Interop;
using System.Windows.Media;
using GiaCongTool.Core;
using Microsoft.Win32;

namespace GiaCongTool.Views
{
    public sealed class DieuKienCuonWindow : Window
    {
        private readonly string _gocOhta;
        private readonly bool _laAdmin;
        private readonly List<Tuple<TextBox, TextBox, TextBox, TextBox>> _hang = new List<Tuple<TextBox, TextBox, TextBox, TextBox>>();
        private readonly StackPanel _dsMayNho = new StackPanel();
        private TextBox _tbMayLonL;
        private readonly TextBlock _loi = new TextBlock { Foreground = Br("#FCA5A5"), TextWrapping = TextWrapping.Wrap, Margin = new Thickness(0, 6, 0, 0) };

        public DieuKienCuonWindow(string gocOhta, BangDieuKienCuon hienTai)
        {
            _gocOhta = gocOhta;
            _laAdmin = LaMayAdmin();
            BangKetQua = hienTai;

            Title = "Cài đặt điều kiện cuộn";
            Width = 570;
            SizeToContent = SizeToContent.Height;
            ResizeMode = ResizeMode.NoResize;
            WindowStartupLocation = WindowStartupLocation.CenterScreen;
            ShowInTaskbar = true;
            Background = Br("#141518");
            SourceInitialized += (s, e) => BatThanhTieuDeDen();

            DungGiaoDien(hienTai);
        }

        public BangDieuKienCuon BangKetQua { get; private set; }

        public static bool LaMayAdmin()
        {
            try
            {
                using (RegistryKey key = Registry.CurrentUser.OpenSubKey(@"Software\OFT_Lisp\OhtaTool\Fname", false))
                {
                    if (key?.GetValue("ApprovalIsAdmin") is int v && v == 1)
                        return true;
                }
            }
            catch { }
            try
            {
                string kevPy = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),
                    "OHTA_TOOL", "kev", ".venv", "Scripts", "python.exe");
                return File.Exists(kevPy);
            }
            catch { return false; }
        }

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

        private void DungGiaoDien(BangDieuKienCuon b)
        {
            var goc = new StackPanel { Margin = new Thickness(14) };

            goc.Children.Add(new TextBlock
            {
                Text = _laAdmin
                    ? "Nhập giới hạn gia công cho từng cỡ tôn. Nếu tấm vượt giới hạn, nút Vẽ 2D sẽ bị khóa."
                    : "Chế độ chỉ xem — chỉ máy Admin mới có quyền thay đổi điều kiện cuộn.",
                Foreground = _laAdmin ? Br("#9CA3AF") : Br("#FDE68A"),
                FontSize = 12,
                TextWrapping = TextWrapping.Wrap,
                Margin = new Thickness(0, 0, 0, 10),
            });

            var khungNho = KhungNhom("1. Máy nhỏ (áp dụng theo độ dày T)", _dsMayNho);
            NapMayNho(b);
            if (_laAdmin)
            {
                var hangThem = new StackPanel { Orientation = Orientation.Horizontal, Margin = new Thickness(0, 8, 0, 0) };
                hangThem.Children.Add(NutPhu("+ Thêm dòng", () => ThemDongMayNho(new MucDieuKienCuon { TMax = 12, RMin = 120, RMax = 300, LMax = 300 })));
                hangThem.Children.Add(NutPhu("− Xoá dòng cuối", () =>
                {
                    if (_hang.Count > 1)
                    {
                        _hang.RemoveAt(_hang.Count - 1);
                        _dsMayNho.Children.RemoveAt(_dsMayNho.Children.Count - 1);
                    }
                }));
                ((StackPanel)khungNho.Child).Children.Add(hangThem);
            }
            goc.Children.Add(khungNho);

            var hangLon = new StackPanel { Orientation = Orientation.Horizontal };
            hangLon.Children.Add(Chu("Khi R trong lớn hơn máy nhỏ  →   Chiều dài Y phải nhỏ hơn"));
            _tbMayLonL = OSo(b.MayLonLMax, 68);
            hangLon.Children.Add(_tbMayLonL);
            hangLon.Children.Add(Chu("mm"));
            goc.Children.Add(KhungNhom("2. Máy lớn", hangLon));

            goc.Children.Add(_loi);

            var nut = new StackPanel { Orientation = Orientation.Horizontal, HorizontalAlignment = HorizontalAlignment.Right, Margin = new Thickness(0, 10, 0, 0) };
            if (_laAdmin)
            {
                nut.Children.Add(NutPhu("↺ Mặc định", () =>
                {
                    var md = BangDieuKienCuon.MacDinh();
                    NapMayNho(md);
                    _tbMayLonL.Text = md.MayLonLMax.ToString(CultureInfo.InvariantCulture);
                }));
                var btnLuu = new Button { Content = "Lưu cài đặt", Padding = new Thickness(14, 5, 14, 5), Margin = new Thickness(0, 0, 6, 0), Background = Br("#C46A1D"), BorderBrush = Br("#C46A1D"), Foreground = Brushes.White, FontWeight = FontWeights.SemiBold, IsDefault = true };
                btnLuu.Click += (s, e) => Luu();
                nut.Children.Add(btnLuu);
            }
            nut.Children.Add(new Button { Content = "Đóng", IsCancel = true, Padding = new Thickness(12, 5, 12, 5), Background = Br("#26282E"), Foreground = Br("#F8FAFC"), BorderBrush = Br("#353840") });
            goc.Children.Add(nut);
            Content = goc;
        }

        private void NapMayNho(BangDieuKienCuon b)
        {
            _hang.Clear();
            _dsMayNho.Children.Clear();
            foreach (MucDieuKienCuon m in b.MayNho)
                ThemDongMayNho(m);
        }

        private void ThemDongMayNho(MucDieuKienCuon m)
        {
            var row = new StackPanel { Orientation = Orientation.Horizontal, Margin = new Thickness(0, 3, 0, 3) };
            TextBox tMax = OSo(m.TMax, 48), rMin = OSo(m.RMin, 52), rMax = OSo(m.RMax, 52), lMax = OSo(m.LMax, 62);
            row.Children.Add(Chu("T ≤"));
            row.Children.Add(tMax);
            row.Children.Add(Chu("mm   |   R trong từ"));
            row.Children.Add(rMin);
            row.Children.Add(Chu("~"));
            row.Children.Add(rMax);
            row.Children.Add(Chu("mm   |   Dài Y <"));
            row.Children.Add(lMax);
            row.Children.Add(Chu("mm"));
            _hang.Add(Tuple.Create(tMax, rMin, rMax, lMax));
            _dsMayNho.Children.Add(row);
        }

        private void Luu()
        {
            var moi = new BangDieuKienCuon();
            foreach (var h in _hang)
            {
                if (!MauVe.DocSo(h.Item1.Text, out double tMax) || tMax <= 0 ||
                    !MauVe.DocSo(h.Item2.Text, out double rMin) || rMin <= 0 ||
                    !MauVe.DocSo(h.Item3.Text, out double rMax) || rMax < rMin ||
                    !MauVe.DocSo(h.Item4.Text, out double lMax) || lMax <= 0)
                {
                    _loi.Text = "Các số phải > 0 và R đến >= R từ.";
                    return;
                }
                moi.MayNho.Add(new MucDieuKienCuon { TMax = tMax, RMin = rMin, RMax = rMax, LMax = lMax });
            }
            if (!MauVe.DocSo(_tbMayLonL.Text, out double mayLonL) || mayLonL <= 0)
            {
                _loi.Text = "Chiều dài Y máy lớn phải > 0.";
                return;
            }
            moi.MayLonLMax = mayLonL;
            try
            {
                moi.LuuVaoThuMuc(_gocOhta);
                BangKetQua = moi;
                DialogResult = true;
            }
            catch (Exception ex) { _loi.Text = "Không lưu được: " + ex.Message; }
        }

        private static Border KhungNhom(string tieuDe, UIElement noiDung)
        {
            var sp = new StackPanel();
            sp.Children.Add(new TextBlock { Text = tieuDe, Foreground = Br("#E08A3C"), FontWeight = FontWeights.SemiBold, FontSize = 12.5, Margin = new Thickness(0, 0, 0, 8) });
            sp.Children.Add(noiDung);
            return new Border
            {
                Background = Br("#1C1D21"),
                BorderBrush = Br("#353840"),
                BorderThickness = new Thickness(1),
                CornerRadius = new CornerRadius(6),
                Padding = new Thickness(10),
                Margin = new Thickness(0, 0, 0, 10),
                Child = sp,
            };
        }

        private static TextBlock Chu(string s) => new TextBlock
        {
            Text = s,
            Foreground = Br("#D1D5DB"),
            FontSize = 12,
            VerticalAlignment = VerticalAlignment.Center,
            Margin = new Thickness(2, 0, 4, 0),
        };

        private TextBox OSo(double v, double w) => new TextBox
        {
            Text = v.ToString("0.##", CultureInfo.InvariantCulture),
            Width = w,
            IsReadOnly = !_laAdmin,
            Background = _laAdmin ? Br("#121316") : Br("#1B1D22"),
            Foreground = Br("#7DD3FC"),
            BorderBrush = Br("#353840"),
            HorizontalContentAlignment = HorizontalAlignment.Center,
            Padding = new Thickness(4, 3, 4, 3),
            Margin = new Thickness(2, 0, 4, 0),
        };

        private static Button NutPhu(string s, Action click)
        {
            var b = new Button { Content = s, Padding = new Thickness(8, 4, 8, 4), Margin = new Thickness(0, 0, 6, 0), Background = Br("#25272D"), Foreground = Br("#CBD5E1"), BorderBrush = Br("#353840"), FontSize = 11.5 };
            b.Click += (s2, e) => click();
            return b;
        }

        private static Brush Br(string hex) => (Brush)new BrushConverter().ConvertFromString(hex);
    }
}
