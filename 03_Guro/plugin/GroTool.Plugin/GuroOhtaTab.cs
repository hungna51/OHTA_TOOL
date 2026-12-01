using System;
#if ZWCAD
using ZwSoft.ZwCAD.ApplicationServices;
using ZwSoft.ZwCAD.DatabaseServices;
using ZwSoft.ZwCAD.Runtime;
#else
using Autodesk.AutoCAD.ApplicationServices;
using Autodesk.AutoCAD.DatabaseServices;
using Autodesk.AutoCAD.Runtime;
#endif
using ZwCadPlugin.ViewModels;
using ZwCadPlugin.Views;

[assembly: CommandClass(typeof(ZwCadPlugin.GuroOhtaTab))]

namespace ZwCadPlugin
{
    public class GuroOhtaTab
    {
        public static System.Windows.FrameworkElement TaoGiaoDien(string tieuDe, string moTa, string mauNhan, string thuMucModule)
        {
            return new GuroTabControl(new GuroTabViewModel(tieuDe, moTa, mauNhan, thuMucModule));
        }

        [LispFunction("GRO_NET_LAYER_BAN_VE")]
        public static ResultBuffer LayerBanVe(ResultBuffer rb)
        {
            Document doc = Application.DocumentManager.MdiActiveDocument;
            var kq = new ResultBuffer();
            foreach (string t in LayerTheoBanVe.Lay(doc))
                kq.Add(new TypedValue((int)LispDataType.Text, t ?? ""));
            return kq;
        }

        [LispFunction("GRO_NET_CP932")]
        public static object Cp932(ResultBuffer rb)
        {
            int[] b = new int[2];
            int i = 0;
            if (rb != null)
                foreach (TypedValue tv in rb)
                {
                    if (i >= 2) break;
                    try { b[i++] = Convert.ToInt32(tv.Value); } catch { return null; }
                }
            int u = ZwCadPlugin.Core.GroText.Cp932SangUnicode(b[0], b[1]);
            if (u < 0) return null;
            var kq = new ResultBuffer();
            kq.Add(new TypedValue((int)LispDataType.ListBegin));
            kq.Add(new TypedValue((int)LispDataType.Int32, u));
            kq.Add(new TypedValue((int)LispDataType.ListEnd));
            return kq;
        }
    }

    public static class LayerTheoBanVe
    {
        public const int Khung = 0, Vung = 1, Goc = 2;
        private const string Khoa = "GRO_LAYER_BAN_VE";

        public static string[] Lay(Document doc)
        {
            if (doc?.UserData == null) return new string[3];
            return doc.UserData[Khoa] is string[] ds && ds.Length == 3 ? (string[])ds.Clone() : new string[3];
        }

        public static void Dat(Document doc, int viTri, string ten)
        {
            if (doc?.UserData == null) return;
            string[] ds = Lay(doc);
            ds[viTri] = ten;
            doc.UserData[Khoa] = ds;
        }
    }
}
