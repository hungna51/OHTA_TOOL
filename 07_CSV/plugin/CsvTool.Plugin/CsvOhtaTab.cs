using System.Windows;
using CsvTool.ViewModels;
using CsvTool.Views;

namespace CsvTool
{
    public class CsvOhtaTab
    {
        public static FrameworkElement TaoGiaoDien(string tieuDe, string moTa, string mauNhan, string thuMucModule)
        {
            return new CsvTabControl(new CsvTabViewModel(tieuDe, moTa, mauNhan, thuMucModule));
        }
    }
}
