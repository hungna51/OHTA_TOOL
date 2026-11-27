using System;
using System.IO;
using AiTool.CadServices;
using AiTool.Services;
using AiTool.ViewModels;
#if ZWCAD
using ZwSoft.ZwCAD.ApplicationServices;
using ZwSoft.ZwCAD.EditorInput;
using ZwSoft.ZwCAD.Runtime;
using CadApplication = ZwSoft.ZwCAD.ApplicationServices.Application;
#else
using Autodesk.AutoCAD.ApplicationServices;
using Autodesk.AutoCAD.EditorInput;
using Autodesk.AutoCAD.Runtime;
using CadApplication = Autodesk.AutoCAD.ApplicationServices.Application;
#endif

[assembly: CommandClass(typeof(AiTool.AiCommands))]

namespace AiTool
{
    /// <summary>Lệnh của tab AI &amp; cửa sổ Photo to DXF. Dòng lệnh viết không dấu (ZWCAD không chắc hiện được dấu).</summary>
    public class AiCommands
    {
        /// <summary>Mở nhanh cửa sổ nổi Photo to DXF.</summary>
        [CommandMethod("P2D")]
        public void MoPhotoToDxf() => PhotoToDxfHost.MoCuaSo();

        [CommandMethod("OHTAP2D")]
        public void MoOhtaPhotoToDxf() => PhotoToDxfHost.MoCuaSo();

        /// <summary>Chèn DXF của lần thử đang chọn: bấm điểm = góc dưới trái biên dạng.</summary>
        [CommandMethod("OHTADXFCHEN")]
        public void ChenVaoBanVe()
        {
            Document doc = CadApplication.DocumentManager.MdiActiveDocument;
            if (doc == null) return;
            Editor ed = doc.Editor;
            string dxf = PhotoToDxfViewModel.HienTai?.DxfDangChon;
            if (dxf == null || !File.Exists(dxf))
            {
                ed.WriteMessage("\n[DXF] Chua co DXF: mo Photo to DXF (lenh P2D) va chon mot lan thu da ve xong.");
                return;
            }
            PromptPointResult p = ed.GetPoint("\n[DXF] Diem dat goc duoi trai bien dang: ");
            if (p.Status != PromptStatus.OK) return;
            try
            {
                ChenDxf.Chen(doc, dxf, p.Value.TransformBy(ed.CurrentUserCoordinateSystem));
                ed.Regen();
                PhotoToDxfViewModel.HienTai?.DanhDauDaChen(dxf);
                ed.WriteMessage("\n[DXF] Da chen " + Path.GetFileName(dxf) + " - tu them F-name.");
            }
            catch (System.Exception ex)
            {
                ed.WriteMessage("\n[DXF] Khong chen duoc: " + ex.Message);
            }
        }
    }
}
