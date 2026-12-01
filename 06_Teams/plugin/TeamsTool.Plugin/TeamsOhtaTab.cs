using System.Windows;
using TeamsTool.Views;

namespace TeamsTool
{
    public class TeamsOhtaTab
    {
        public static FrameworkElement TaoGiaoDien(string tieuDe, string moTa, string mauNhan, string thuMucModule) =>
            new DangLamControl(tieuDe, moTa, mauNhan, thuMucModule);
    }
}
