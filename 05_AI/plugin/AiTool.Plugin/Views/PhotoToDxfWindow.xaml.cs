using System;
using System.Diagnostics;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Input;
using AiTool.ViewModels;

namespace AiTool.Views
{
    public partial class PhotoToDxfWindow : Window
    {
        private readonly PhotoToDxfViewModel _vm;

        public PhotoToDxfWindow(PhotoToDxfViewModel vm)
        {
            InitializeComponent();
            _vm = vm;
            DataContext = vm;

            vm.PropertyChanged += (s, e) =>
            {
                if (e.PropertyName == nameof(PhotoToDxfViewModel.DangNhap) && vm.DangNhap)
                    Dispatcher.BeginInvoke(new Action(() =>
                    {
                        OGhiChu.Focus();
                        OGhiChu.CaretIndex = OGhiChu.Text.Length;
                    }), System.Windows.Threading.DispatcherPriority.Input);
                else if (e.PropertyName == nameof(PhotoToDxfViewModel.DangMoTinhChinh) && vm.DangMoTinhChinh)
                    Dispatcher.BeginInvoke(new Action(() =>
                    {
                        OGoiYTinhChinh.Focus();
                        OGoiYTinhChinh.CaretIndex = OGoiYTinhChinh.Text.Length;
                    }), System.Windows.Threading.DispatcherPriority.Input);
            };

            vm.YeuCauFocusCode += () => Dispatcher.BeginInvoke(new Action(() =>
            {
                OCodePy.BringIntoView();
                OCodePy.Focus();
            }), System.Windows.Threading.DispatcherPriority.Input);

            PreviewKeyDown += (s, e) =>
            {
                if (e.Key == Key.V && Keyboard.Modifiers == ModifierKeys.Control && !(e.OriginalSource is TextBox))
                {
                    _vm.Dan();
                    e.Handled = true;
                }
            };

            Drop += (s, e) =>
            {
                if (e.Data.GetData(DataFormats.FileDrop) is string[] files && files.Length > 0)
                    _vm.NhanNhieu(files);
            };
        }

        private void NutThemMenu_Click(object sender, RoutedEventArgs e)
        {
            if (!(sender is Button btn) || btn.ContextMenu == null) return;
            btn.ContextMenu.PlacementTarget = btn;
            btn.ContextMenu.DataContext = _vm;
            btn.ContextMenu.IsOpen = true;
        }

        private void MoAnhGoc(object sender, MouseButtonEventArgs e) => MoTep((_vm.DongChon?.L)?.Anh);
        private void MoAnhVe(object sender, MouseButtonEventArgs e) => MoTep((_vm.DongChon?.L)?.Xem);

        private static void MoTep(string f)
        {
            if (string.IsNullOrEmpty(f)) return;
            try { Process.Start(new ProcessStartInfo(f) { UseShellExecute = true }); }
            catch (Exception) { }
        }
    }
}
