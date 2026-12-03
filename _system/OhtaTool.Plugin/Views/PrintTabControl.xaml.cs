using System.Windows.Controls;
using OhtaTool.Plugin.ViewModels;

namespace OhtaTool.Plugin.Views
{
    public partial class PrintTabControl : UserControl
    {
        public PrintTabControl(PrintTabViewModel vm)
        {
            InitializeComponent();
            DataContext = vm;
        }
    }
}
