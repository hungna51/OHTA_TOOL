using System.Windows;
using AiTool.ViewModels;
using AiTool.Views;

namespace AiTool
{
    public class AiOhtaTab
    {
        public static FrameworkElement TaoGiaoDien(string tieuDe, string moTa, string mauNhan, string thuMucModule)
        {
            return new AiTabControl(new AiHubViewModel(tieuDe, moTa, mauNhan, thuMucModule));
        }
    }
}
