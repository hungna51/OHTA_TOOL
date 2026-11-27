using System.Windows.Controls;
using AiTool.ViewModels;

namespace AiTool.Views
{
    public partial class AiTabControl : UserControl
    {
        public AiTabControl(AiHubViewModel vm)
        {
            InitializeComponent();
            DataContext = vm;
        }

        /// <summary>CuonHo của OHTATOOL gọi bằng phản chiếu để lăn chuột trên PaletteSet.</summary>
        public void ScrollByMouseWheel(int wheelDelta)
        {
            if (KhungCuon == null || wheelDelta == 0) return;
            KhungCuon.ScrollToVerticalOffset(KhungCuon.VerticalOffset - wheelDelta / 120.0 * 48.0);
        }
    }
}
