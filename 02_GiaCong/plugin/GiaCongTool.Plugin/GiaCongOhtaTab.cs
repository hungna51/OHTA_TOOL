using System.Windows;
using GiaCongTool.Views;

namespace GiaCongTool
{
    public class GiaCongOhtaTab
    {
        public static FrameworkElement TaoGiaoDien(string tieuDe, string moTa, string mauNhan, string thuMucModule)
        {
            return new GiaCongTab(tieuDe, moTa, mauNhan, thuMucModule);
        }
    }
}
