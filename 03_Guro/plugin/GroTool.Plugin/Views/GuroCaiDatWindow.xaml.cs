using System;
using System.Windows;
using System.Windows.Controls;
using ZwCadPlugin.CadServices;
using ZwCadPlugin.ViewModels;

namespace ZwCadPlugin.Views
{
    public partial class GuroCaiDatWindow : Window
    {
        private readonly GuroCaiDatViewModel _vm;

        public bool DaLuu { get; private set; }

        public GuroCaiDatWindow(GuroCaiDatViewModel vm)
        {
            InitializeComponent();
            _vm = vm;
            DataContext = vm;
        }

        private void Tabs_SelectionChanged(object sender, SelectionChangedEventArgs e)
        {
            if (!ReferenceEquals(e.OriginalSource, Tabs)) return;
            var hien = Tabs.SelectedIndex == 1 ? Visibility.Visible : Visibility.Collapsed;
            BtnKhoiPhuc.Visibility = hien;
            BtnThemTu.Visibility = hien;
        }

        private void Huy_Click(object sender, RoutedEventArgs e) => Close();

        private void ThemTu_Click(object sender, RoutedEventArgs e) => PanelGhiChu.ThemTu();

        private void KhoiPhuc_Click(object sender, RoutedEventArgs e) => PanelGhiChu.KhoiPhuc();

        private async void Ok_Click(object sender, RoutedEventArgs e)
        {
            if (!_vm.DuocLuu) return;
            try
            {
                GroRegistry.GhiCaiDat(_vm.KetQua());
                await PanelGhiChu.LuuAsync();
                DaLuu = true;
                Close();
            }
            catch (Exception ex)
            {
                ZwCadPlugin.OhtaBugBridge.Log("GRO/GuroCaiDatWindow.xaml", ex);
                MessageBox.Show(this, "Không lưu được cài đặt:\n" + ex.Message, Title,
                                MessageBoxButton.OK, MessageBoxImage.Error);
            }
        }
    }
}
