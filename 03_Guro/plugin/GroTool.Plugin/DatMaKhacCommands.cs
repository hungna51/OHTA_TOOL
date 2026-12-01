using System.Collections.Generic;
#if ZWCAD
using ZwSoft.ZwCAD.ApplicationServices;
using ZwSoft.ZwCAD.DatabaseServices;
using ZwSoft.ZwCAD.Runtime;
#else
using Autodesk.AutoCAD.ApplicationServices;
using Autodesk.AutoCAD.DatabaseServices;
using Autodesk.AutoCAD.Runtime;
#endif
using ZwCadPlugin.CadServices;

[assembly: CommandClass(typeof(ZwCadPlugin.DatMaKhacCommands))]

namespace ZwCadPlugin
{
    public class DatMaKhacCommands
    {
        [LispFunction("GRO_NET_DAT_MK")]
        public static object LispDatMk(ResultBuffer rb)
        {
            Document doc = Application.DocumentManager.MdiActiveDocument;
            if (doc == null) return null;
            try
            {
                var dong = new List<string>();
                if (rb != null)
                    foreach (TypedValue tv in rb)
                        if (tv.Value is string s) dong.Add(s);
                return DatMaKhacCad.Chay(doc, dong);
            }
            catch (System.Exception ex)
            {
                ZwCadPlugin.OhtaBugBridge.Log("GRO/DatMaKhacCommands", ex);
                doc.Editor?.WriteMessage("\n[GRO .NET] Loi dat ma khac vao hinh: " + ex.Message);
                return "!!! Loi dat ma khac vao hinh (.NET): " + ex.Message + " - move thu cong.";
            }
        }
    }
}
