using System;
using System.Collections.Generic;
using System.IO;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Input;
using System.Windows.Media;
using GiaCongTool.Core;
using GiaCongTool.Services;

namespace GiaCongTool.Views
{
    public sealed class VeTuMauWindow : Window
    {
        private static readonly Dictionary<string, string> Fname = new Dictionary<string, string>
        {
            { "N", "" }, { "M", "SS400" }, { "T", "" }, { "Q", "1" }, { "Z", "" },
        };
        private static bool _chiHinh;

        private readonly MauBienDang _mau;
        private readonly ChayVePy _ve;
        private readonly List<KeyValuePair<OThamSo, TextBox>> _o = new List<KeyValuePair<OThamSo, TextBox>>();
        private readonly Dictionary<string, TextBox> _oFname = new Dictionary<string, TextBox>();
        private readonly CheckBox _chiHinhO = new CheckBox { Content = "Chỉ hình (bỏ F-name + Khung_IN)", Margin = new Thickness(0, 8, 0, 0) };
        private readonly TextBlock _loi = new TextBlock { Foreground = Brushes.Firebrick, TextWrapping = TextWrapping.Wrap, Margin = new Thickness(0, 8, 0, 0) };

        public VeTuMauWindow(MauBienDang mau, ChayVePy ve, ImageSource anh, Brush mauNhan)
        {
            _mau = mau;
            _ve = ve;
            Title = "Vẽ từ mẫu — " + mau.Ten;
            SizeToContent = SizeToContent.WidthAndHeight;
            ResizeMode = ResizeMode.NoResize;
            WindowStartupLocation = WindowStartupLocation.CenterOwner;
            ShowInTaskbar = false;

            var goc = new StackPanel { Orientation = Orientation.Horizontal, Margin = new Thickness(12) };
            var trai = new StackPanel { Width = 300, Margin = new Thickness(0, 0, 12, 0) };
            if (anh != null)
                trai.Children.Add(new Image { Source = anh, MaxHeight = 260, Stretch = Stretch.Uniform });
            trai.Children.Add(new TextBlock { Text = mau.MoTa, TextWrapping = TextWrapping.Wrap, Foreground = Brushes.DimGray, Margin = new Thickness(0, 6, 0, 0) });
            goc.Children.Add(trai);

            var phai = new StackPanel { Width = 330 };
            phai.Children.Add(TieuDe("Thông số mẫu", mauNhan));
            foreach (OThamSo o in mau.ThamSo)
            {
                var tb = new TextBox { Text = o.GiaTri, ToolTip = o.YNghia + (o.LaDanhSach ? " — vd: 70, 230" : "") };
                _o.Add(new KeyValuePair<OThamSo, TextBox>(o, tb));
                phai.Children.Add(Hang(o.Ten, o.YNghia, tb));
            }
            phai.Children.Add(TieuDe("F-name", mauNhan));
            foreach (var kv in new[] { ("N", "Bango"), ("M", "Vật liệu"), ("T", "Độ dày"), ("Q", "Số lượng"), ("Z", "Bề mặt (để trống nếu không có)") })
            {
                var tb = new TextBox { Text = Fname[kv.Item1] };
                _oFname[kv.Item1] = tb;
                phai.Children.Add(Hang(kv.Item1, kv.Item2, tb));
            }
            _chiHinhO.IsChecked = _chiHinh;
            phai.Children.Add(_chiHinhO);
            phai.Children.Add(_loi);

            var nut = new StackPanel { Orientation = Orientation.Horizontal, HorizontalAlignment = HorizontalAlignment.Right, Margin = new Thickness(0, 10, 0, 0) };
            var nutVe = new Button { Content = "Vẽ", Width = 80, IsDefault = true, Margin = new Thickness(0, 0, 6, 0), Background = mauNhan, Foreground = Brushes.White };
            var dong = new Button { Content = "Đóng", Width = 80, IsCancel = true };
            nutVe.Click += (s, e) => Ve();
            nut.Children.Add(nutVe);
            nut.Children.Add(dong);
            phai.Children.Add(nut);
            goc.Children.Add(phai);
            Content = goc;
        }

        public string Dxf { get; private set; }
        public string KetQua { get; private set; }
        public bool CoCanhBao { get; private set; }

        private void Ve()
        {
            foreach (var kv in _o)
                kv.Key.GiaTri = kv.Value.Text;
            foreach (var kv in _oFname)
                Fname[kv.Key] = kv.Value.Text;
            _chiHinh = _chiHinhO.IsChecked == true;

            string bango = Fname["N"].Trim();
            if (bango.Length == 0 || bango.IndexOfAny(Path.GetInvalidFileNameChars()) >= 0)
            {
                _loi.Text = "Nhập bango (N) hợp lệ.";
                return;
            }
            if (!MauVe.DocSo(Fname["T"], out double t) || t <= 0)
            {
                _loi.Text = "Nhập độ dày T là số > 0.";
                return;
            }

            string thuMuc = Path.Combine(Path.GetTempPath(), "ohta_giacong", Guid.NewGuid().ToString("N"));
            Mouse.OverrideCursor = Cursors.Wait;
            try
            {
                Directory.CreateDirectory(thuMuc);
                string viec = Path.Combine(thuMuc, "viec.json");
                File.WriteAllText(viec, MauVe.TaoViec(_ve.MoiTruong, thuMuc, _ve.ThuVien, _mau, bango, t,
                    MauVe.DongFname(bango, Fname["M"], Fname["T"], Fname["Q"], Fname["Z"]), _chiHinh));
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
            finally
            {
                Mouse.OverrideCursor = null;
            }
        }

        private static TextBlock TieuDe(string s, Brush mau) =>
            new TextBlock { Text = s, FontWeight = FontWeights.SemiBold, Foreground = mau, Margin = new Thickness(0, 6, 0, 4) };

        private static Grid Hang(string ten, string yNghia, TextBox o)
        {
            var g = new Grid { Margin = new Thickness(0, 2, 0, 2) };
            g.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(150) });
            g.ColumnDefinitions.Add(new ColumnDefinition());
            var nhan = new TextBlock { Text = ten + " — " + yNghia, TextTrimming = TextTrimming.CharacterEllipsis, ToolTip = yNghia, VerticalAlignment = VerticalAlignment.Center };
            Grid.SetColumn(o, 1);
            g.Children.Add(nhan);
            g.Children.Add(o);
            return g;
        }
    }
}
