#if ZWCAD
using ZwSoft.ZwCAD.ApplicationServices;
using ZwSoft.ZwCAD.DatabaseServices;
using ZwSoft.ZwCAD.Geometry;
#else
using Autodesk.AutoCAD.ApplicationServices;
using Autodesk.AutoCAD.DatabaseServices;
using Autodesk.AutoCAD.Geometry;
#endif

namespace AiTool.CadServices
{
    public static class ChenDxf
    {
        public static void Chen(Document doc, string dxf, Point3d diemWcs)
        {
            using (doc.LockDocument())
            using (var nguon = new Database(false, true))
            {
                nguon.DxfIn(dxf, null);
                doc.Database.Insert(Matrix3d.Displacement(diemWcs - Point3d.Origin), nguon, false);
            }
        }
    }
}
