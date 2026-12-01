using System.Windows;

namespace ZwCadPlugin.Views
{
    public partial class NoteDictionaryWindow : Window
    {
        public NoteDictionaryWindow()
        {
            InitializeComponent();
        }

        private void Huy_Click(object sender, RoutedEventArgs e) => Close();

        private void ThemTu_Click(object sender, RoutedEventArgs e) => Panel.ThemTu();

        private void KhoiPhuc_Click(object sender, RoutedEventArgs e) => Panel.KhoiPhuc();

        private async void Luu_Click(object sender, RoutedEventArgs e)
        {
            await Panel.LuuAsync();
            Close();
        }
    }
}
