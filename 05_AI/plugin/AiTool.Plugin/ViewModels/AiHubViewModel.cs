using System;
using System.ComponentModel;
using System.Windows.Input;
using System.Windows.Media;
using AiTool.Services;

namespace AiTool.ViewModels
{
    /// <summary>
    /// ViewModel cho Tab "AI" trên bảng OHTA TOOL: danh sách các tính năng AI (hiện tại là Photo to DXF),
    /// đồng bộ live trạng thái hàng chờ từ PhotoToDxfViewModel.
    /// </summary>
    public sealed class AiHubViewModel : INotifyPropertyChanged
    {
        public AiHubViewModel(string tieuDe, string moTa, string mauNhan, string thuMucModule)
        {
            TieuDe = string.IsNullOrWhiteSpace(tieuDe) ? "AI" : tieuDe;
            MoTa = string.IsNullOrWhiteSpace(moTa) ? "Trung tâm công cụ AI cho CAD" : moTa;
            MauNhan = string.IsNullOrWhiteSpace(mauNhan) ? "#5B3FD1" : mauNhan;

            P2D = PhotoToDxfHost.LayHoacTaoVm(MauNhan, thuMucModule);
            P2D.PropertyChanged += (s, e) =>
            {
                if (e.PropertyName == nameof(PhotoToDxfViewModel.TrangThaiHub) ||
                    e.PropertyName == nameof(PhotoToDxfViewModel.DangChayHub) ||
                    e.PropertyName == nameof(PhotoToDxfViewModel.CoMoiXongHub))
                {
                    OnChanged(nameof(P2DTrangThai));
                    OnChanged(nameof(P2DDangChay));
                    OnChanged(nameof(P2DCoMoiXong));
                    OnChanged(nameof(P2DNenTrangThai));
                    OnChanged(nameof(P2DChuTrangThai));
                }
            };

            MoPhotoToDxfCmd = new Lenh(() => PhotoToDxfHost.MoCuaSo(MauNhan, thuMucModule));
            ThuNhanhCmd = P2D.ThuNhanhCmd;
        }

        public PhotoToDxfViewModel P2D { get; }
        public string TieuDe { get; }
        public string MoTa { get; }
        public string MauNhan { get; }

        public Brush AccentBrush
        {
            get
            {
                try { return new SolidColorBrush((Color)ColorConverter.ConvertFromString(MauNhan)); }
                catch (Exception) { return new SolidColorBrush(Color.FromRgb(0x5B, 0x3F, 0xD1)); }
            }
        }

        public ICommand MoPhotoToDxfCmd { get; }
        public ICommand ThuNhanhCmd { get; }

        public string P2DTrangThai => P2D.TrangThaiHub;
        public bool P2DDangChay => P2D.DangChayHub;
        public bool P2DCoMoiXong => P2D.CoMoiXongHub;

        public Brush P2DNenTrangThai =>
            P2DDangChay ? Brush(0xFE, 0xF3, 0xC7) :
            P2DCoMoiXong ? Brush(0xDC, 0xFC, 0xE7) :
            Brush(0xEC, 0xFD, 0xF5);

        public Brush P2DChuTrangThai =>
            P2DDangChay ? Brush(0x92, 0x40, 0x0E) :
            P2DCoMoiXong ? Brush(0x16, 0x65, 0x34) :
            Brush(0x04, 0x78, 0x57);

        private static Brush Brush(byte r, byte g, byte b)
        {
            var br = new SolidColorBrush(Color.FromRgb(r, g, b));
            br.Freeze();
            return br;
        }

        public event PropertyChangedEventHandler PropertyChanged;
        private void OnChanged(string p) => PropertyChanged?.Invoke(this, new PropertyChangedEventArgs(p));
    }
}
