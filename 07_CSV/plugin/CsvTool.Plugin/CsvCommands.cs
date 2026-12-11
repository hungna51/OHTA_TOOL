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

        [CommandMethod("CSVKIEMTRALAI")]
        public void KiemTraLai() => Chay((vm, doc) => vm.KiemTraLai(doc));

        [CommandMethod("CSVXUATA")]
        public void XuatA() => Chay((vm, doc) => vm.XuatNgay(true, false));

        [CommandMethod("CSVXUATPDF")]
        public void XuatPdf() => Chay((vm, doc) => vm.XuatNgay(false, true));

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

        internal static bool ThoatSauXong;

        [CommandMethod("OHTA_XUAT_DON_TEP", CommandFlags.Session)]
        public void XuatDonTep()
        {
            Document cu = CadApplication.DocumentManager.MdiActiveDocument;
            if (cu == null) return;
            PromptResult f = cu.Editor.GetString(new PromptStringOptions("\n[CSV] File ban ve S: ") { AllowSpaces = true });
            if (f.Status != PromptStatus.OK) return;
            PromptResult c = cu.Editor.GetString(new PromptStringOptions("\n[CSV] Cong ty (Enter = cong ty da luu): ") { AllowSpaces = true });
            string tep = f.StringResult.Trim().Trim('"'), cty = c.Status == PromptStatus.OK ? c.StringResult : "";
            string tepEnv = System.Environment.GetEnvironmentVariable("OHTA_XUAT_DON_TEP"), ctyEnv = System.Environment.GetEnvironmentVariable("OHTA_XUAT_DON_CONG_TY");
            if (!string.IsNullOrWhiteSpace(tepEnv)) { tep = tepEnv.Trim(); cty = ctyEnv ?? ""; }
            ThoatSauXong = true;
            Document doc;
            try { doc = CadApplication.DocumentManager.Open(tep, true); }
            catch (System.Exception ex)
            {
                try
                {
                    var kq = new Core.KetQuaXuatDon { Xong = true, BatDau = System.DateTime.Now.ToString("s", System.Globalization.CultureInfo.InvariantCulture) };
                    kq.Loi.Add("Không mở được " + tep + ": " + ex.Message);
                    Core.XuatDon.Ghi(Core.XuatDon.DuongKetQua(System.IO.Path.GetDirectoryName(tep)), kq);
                }
                catch (System.Exception) { }
                DongVaThoat();
                return;
            }
            CadApplication.DocumentManager.MdiActiveDocument = doc;
            _docXuat = doc;
            doc.SendStringToExecute("OHTA_XUAT_DON\n" + cty.Replace("\n", " ") + "\n", true, false, true);
        }

        private static Document _docXuat;

        [System.Runtime.InteropServices.DllImport("user32.dll")]
        private static extern bool ShowWindow(System.IntPtr hWnd, int nCmdShow);

        internal static void DongVaThoat()
        {
            void Ranh(object s, System.EventArgs e)
            {
                CadApplication.Idle -= Ranh;
                if (_docXuat != null) try { _docXuat.CloseAndDiscard(); } catch (System.Exception) { }
                _docXuat = null;
                bool conCuaNguoi = System.Linq.Enumerable.Any(System.Linq.Enumerable.Cast<Document>(CadApplication.DocumentManager), d => d.IsNamedDrawing);
                if (conCuaNguoi)
                {
                    ThoatSauXong = false;
                    try { ShowWindow(CadApplication.MainWindow.Handle, 9); } catch (System.Exception) { }
                    return;
                }
                try { CadApplication.Quit(); } catch (System.Exception) { }
            }
            CadApplication.Idle += Ranh;
        }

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
