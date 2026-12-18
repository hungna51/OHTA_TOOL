using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Threading.Tasks;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Media;
using System.Windows.Media.Imaging;
using GiaCongTool.Core;
using GiaCongTool.Services;

namespace GiaCongTool.Views
{
    public sealed class GiaCongTab : DockPanel
    {
        private readonly ChayVePy _ve;
        private readonly Brush _mau;
        private readonly TextBlock _trangThai = new TextBlock { TextWrapping = TextWrapping.Wrap, Margin = new Thickness(8, 4, 8, 6) };
        private readonly StackPanel _luoi = new StackPanel { Margin = new Thickness(6, 0, 6, 6) };

        public GiaCongTab(string tieuDe, string moTa, string mauNhan, string thuMucModule)
        {
            _ve = new ChayVePy(thuMucModule);
            _mau = DocMau(mauNhan);

            var dau = new StackPanel { Margin = new Thickness(8, 8, 8, 2) };
            dau.Children.Add(new TextBlock { Text = tieuDe, FontSize = 16, FontWeight = FontWeights.SemiBold, Foreground = _mau });
            dau.Children.Add(new TextBlock { Text = "Bấm một mẫu biên dạng để nhập thông số + F-name rồi vẽ.", TextWrapping = TextWrapping.Wrap, Foreground = Brushes.DimGray });
            SetDock(dau, Dock.Top);
            Children.Add(dau);
            SetDock(_trangThai, Dock.Bottom);
            Children.Add(_trangThai);
            Children.Add(new ScrollViewer { Content = _luoi, VerticalScrollBarVisibility = ScrollBarVisibility.Auto });

            GiaCongCommands.BaoKetQua = (s, loi) => Dispatcher.BeginInvoke(new Action(() =>
            {
                if (!loi && _trangThai.Foreground == Brushes.DarkOrange)
                    Bao(s + " " + _trangThai.Text, Brushes.DarkOrange);
                else
                    Bao(s, loi ? Brushes.DarkOrange : Brushes.SeaGreen);
            }));
            Bao("Đang kiểm Python + ezdxf…", Brushes.DimGray);
            Task.Run(() =>
            {
                string loi = _ve.Kiem();
                List<MauBienDang> mau = null;
                if (loi == null)
                {
                    try { mau = MauVe.DocThuVien(_ve.ThuVienJson()); }
                    catch (Exception ex) { loi = ex.Message; }
                }
                Dispatcher.BeginInvoke(new Action(() => HienMau(mau, loi)));
            });
        }

        private void HienMau(List<MauBienDang> mau, string loi)
        {
            if (loi != null)
            {
                Bao(loi, Brushes.Firebrick);
                return;
            }
            foreach (var nhom in mau.GroupBy(m => m.Nhom))
            {
                _luoi.Children.Add(new TextBlock { Text = MauVe.TenNhom(nhom.Key), FontWeight = FontWeights.SemiBold, Margin = new Thickness(2, 8, 0, 4) });
                var hang = new WrapPanel();
                foreach (MauBienDang m in nhom)
                    hang.Children.Add(TheMau(m));
                _luoi.Children.Add(hang);
            }
            Bao(mau.Count + " mẫu biên dạng.", Brushes.DimGray);
        }

        private Button TheMau(MauBienDang m)
        {
            var noi = new StackPanel { Width = 120 };
            ImageSource anh = DocAnh(m.Anh);
            if (anh != null)
                noi.Children.Add(new Image { Source = anh, Height = 80, Stretch = Stretch.Uniform });
            noi.Children.Add(new TextBlock { Text = m.Ten, HorizontalAlignment = HorizontalAlignment.Center, FontWeight = FontWeights.SemiBold });
            var nut = new Button
            {
                Content = noi,
                Margin = new Thickness(3),
                Padding = new Thickness(4),
                Background = Brushes.White,
                BorderBrush = _mau,
                ToolTip = m.MoTa,
            };
            nut.Click += (s, e) =>
            {
                if (m.Nhom == "tam_vat")
                {
                    GiaCongCommands.GuiMoVat();
                    return;
                }
                if (m.Nhom == "tam_cuon")
                {
                    var hopCuon = new TamCuonWindow(_ve, m.Ten == "cuon_1phan");
                    if (GiaCongCommands.MoHopThoai(hopCuon) == true)
                    {
                        if (hopCuon.Xuat3D != null)
                        {
                            Bao("Pick điểm trên CAD để chèn khối 3D.", Brushes.SeaGreen);
                            GiaCongCommands.GuiChen3D(hopCuon.Xuat3D);
                        }
                        else
                        {
                            Bao(hopCuon.KetQua, hopCuon.CoCanhBao ? Brushes.DarkOrange : Brushes.SeaGreen);
                            GiaCongCommands.GuiChen(hopCuon.Dxf);
                        }
                    }
                    return;
                }
                var hop = new VeTuMauWindow(m, _ve, DocAnh(m.Anh), _mau);
                if (GiaCongCommands.MoHopThoai(hop) == true)
                {
                    Bao(hop.KetQua, hop.CoCanhBao ? Brushes.DarkOrange : Brushes.SeaGreen);
                    GiaCongCommands.GuiChen(hop.Dxf);
                }
            };
            return nut;
        }

        private void Bao(string s, Brush mau)
        {
            _trangThai.Text = s;
            _trangThai.Foreground = mau;
        }

        internal static ImageSource DocAnh(string tep)
        {
            if (string.IsNullOrEmpty(tep) || !File.Exists(tep))
                return null;
            try
            {
                var bmp = new BitmapImage();
                bmp.BeginInit();
                bmp.CacheOption = BitmapCacheOption.OnLoad;
                bmp.UriSource = new Uri(Path.GetFullPath(tep));
                bmp.EndInit();
                bmp.Freeze();
                return bmp;
            }
            catch (Exception)
            {
                return null;
            }
        }

        private static Brush DocMau(string mau)
        {
            try { return (Brush)new BrushConverter().ConvertFromString(mau); }
            catch (Exception) { return Brushes.SteelBlue; }
        }
    }
}
