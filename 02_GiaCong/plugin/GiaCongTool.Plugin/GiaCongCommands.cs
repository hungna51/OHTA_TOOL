using System;
using System.IO;
#if ZWCAD
using ZwSoft.ZwCAD.ApplicationServices;
using ZwSoft.ZwCAD.DatabaseServices;
using ZwSoft.ZwCAD.EditorInput;
using ZwSoft.ZwCAD.Geometry;
using ZwSoft.ZwCAD.Runtime;
using CadApplication = ZwSoft.ZwCAD.ApplicationServices.Application;
#else
using Autodesk.AutoCAD.ApplicationServices;
using Autodesk.AutoCAD.DatabaseServices;
using Autodesk.AutoCAD.EditorInput;
using Autodesk.AutoCAD.Geometry;
using Autodesk.AutoCAD.Runtime;
using CadApplication = Autodesk.AutoCAD.ApplicationServices.Application;
#endif

[assembly: CommandClass(typeof(GiaCongTool.GiaCongCommands))]

namespace GiaCongTool
{
    public class GiaCongCommands
    {
        public static string DxfCho { get; set; }
        public static Action<string, bool> BaoKetQua { get; set; }

        public static void GuiChen(string dxf)
        {
            Document doc = CadApplication.DocumentManager.MdiActiveDocument;
            if (doc == null)
            {
                BaoKetQua?.Invoke("Chưa mở bản vẽ nào.", true);
                return;
            }
            DxfCho = dxf;
            doc.SendStringToExecute("\x03\x03OHTAGCCHEN ", true, false, false);
        }

        [CommandMethod("OHTAGCCHEN")]
        public void Chen()
        {
            Document doc = CadApplication.DocumentManager.MdiActiveDocument;
            string dxf = DxfCho;
            DxfCho = null;
            if (doc == null || dxf == null || !File.Exists(dxf))
                return;
            Editor ed = doc.Editor;
            try
            {
                PromptPointResult p = ed.GetPoint("\n[Gia cong] Diem dat goc duoi trai hinh: ");
                if (p.Status != PromptStatus.OK)
                {
                    BaoKetQua?.Invoke("Đã huỷ chèn.", true);
                    return;
                }
                Point3d diem = p.Value.TransformBy(ed.CurrentUserCoordinateSystem);
                using (doc.LockDocument())
                using (var nguon = new Database(false, true))
                {
                    nguon.DxfIn(dxf, null);
                    doc.Database.Insert(Matrix3d.Displacement(diem - Point3d.Origin), nguon, false);
                }
                ed.Regen();
                BaoKetQua?.Invoke("Đã chèn " + Path.GetFileNameWithoutExtension(dxf) + ".", false);
            }
            catch (System.Exception ex)
            {
                ed.WriteMessage("\n[Gia cong] Khong chen duoc: " + ex.Message);
                BaoKetQua?.Invoke("Không chèn được: " + ex.Message, true);
            }
            finally
            {
                try { Directory.Delete(Path.GetDirectoryName(dxf), true); } catch (IOException) { } catch (UnauthorizedAccessException) { }
            }
        }
    }
}
