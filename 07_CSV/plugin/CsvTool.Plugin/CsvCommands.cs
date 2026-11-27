using CsvTool.ViewModels;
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

[assembly: CommandClass(typeof(CsvTool.CsvCommands))]

namespace CsvTool
{
    /// <summary>
    /// CSVTHIETLAP: lệnh CSV gọi để mở tab Home. CSVQUETVUNG / CSVQUETTOAN: 2 nút quét gọi,
    /// chạy trong ngữ cảnh lệnh để chọn vùng và hỏi số trên dòng lệnh được.
    /// Phân tích hình học bằng C#, kết quả lưu vào data CSV, không thay đổi bản vẽ.
    /// </summary>
    public class CsvCommands
    {
        [CommandMethod("CSVTHIETLAP", CommandFlags.UsePickSet)]
        public void ThietLap()
        {
            Chay((vm, doc) => vm.MoThietLap(doc));
        }

        [CommandMethod("CSVQUETVUNG", CommandFlags.UsePickSet)]
        public void QuetVung() => Chay((vm, doc) => vm.QuetTuLenh(doc, false));

        [CommandMethod("CSVQUETTOAN", CommandFlags.UsePickSet)]
        public void QuetToan() => Chay((vm, doc) => vm.QuetTuLenh(doc, true));

        [CommandMethod("CSVXUATA")]
        public void XuatA() => Chay((vm, doc) => vm.XuatNgay(true, false));

        [CommandMethod("CSVXUATPDF")]
        public void XuatPdf() => Chay((vm, doc) => vm.XuatNgay(false, true));

        /// <summary>
        /// Chạy tự động (OhtaTeams mở bản vẽ S trong CAD ẩn rồi gửi lệnh này): hỏi 1 dòng công ty (Enter = công ty đã lưu),
        /// rồi quét toàn bản vẽ → &lt;đơn&gt;.csv có giá → file A → PDF, không hỏi gì thêm. Kết quả ở ai\xuat_don.json.
        /// Chưa mở tab CSV vẫn chạy được: dựng ViewModel không giao diện.
        /// </summary>
        [CommandMethod("OHTA_XUAT_DON")]
        public void XuatDon()
        {
            Document doc = CadApplication.DocumentManager.MdiActiveDocument;
            if (doc == null) return;
            var o = new PromptStringOptions("\n[CSV] Cong ty (Enter = cong ty da luu): ") { AllowSpaces = true };
            PromptResult r = doc.Editor.GetString(o);
            if (r.Status != PromptStatus.OK) return;
            CsvTabViewModel vm = CsvTabViewModel.HienTai ?? new CsvTabViewModel("CSV", "", null, null);
            try { vm.XuatDonTuDong(doc, r.StringResult); }
            catch (System.Exception ex) { doc.Editor.WriteMessage("\n[CSV] Loi xuat don: " + ex.Message); }
        }

        /// <summary>Lệnh nội bộ, OHTA_XUAT_DON xếp sau OHTA_CSV_PDF: báo PDF đã in xong để ghi "xong" vào xuat_don.json.</summary>
        [CommandMethod("OHTA_XUAT_DON_KET")]
        public void XuatDonKet() => CsvTabViewModel.HienTai?.XongPdfTuDong();

        private static void Chay(System.Action<CsvTabViewModel, Document> viec)
        {
            Document doc = CadApplication.DocumentManager.MdiActiveDocument;
            if (doc == null) return;
            CsvTabViewModel vm = CsvTabViewModel.HienTai;
            if (vm == null)
            {
                doc.Editor.WriteMessage("\n[CSV] Mo tab CSV tren bang OHTA truoc (lenh CSV).");
                return;
            }
            try { viec(vm, doc); }
            catch (System.Exception ex) { doc.Editor.WriteMessage("\n[CSV] Loi doc ban ve: " + ex.Message); }
        }
    }
}
