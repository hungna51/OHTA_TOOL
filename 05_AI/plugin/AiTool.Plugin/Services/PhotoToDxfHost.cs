using System;
using System.Globalization;
using System.IO;
using System.Runtime.InteropServices;
using System.Windows;
using System.Windows.Input;
using System.Windows.Interop;
using System.Windows.Media;
using System.Windows.Media.Imaging;
using AiTool.ViewModels;
using AiTool.Views;

namespace AiTool.Services
{
    /// <summary>
    /// Quản lý cửa sổ nổi Photo to DXF (modeless giống KtWindow): icon P2D riêng trên Taskbar,
    /// Ghim nổi trên CAD, nhớ vị trí/kích thước, bấm X chỉ ẩn cửa sổ để hàng chờ tiếp tục chạy ngầm.
    /// </summary>
    public static class PhotoToDxfHost
    {
        private const string AppUserModelIdP2D = "OhtaTool.AiTool.PhotoToDxfWindow";
        private static PhotoToDxfViewModel _vm;
        private static PhotoToDxfWindow _win;
        private static ImageSource _iconP2D;
        private static Rect? _viTri;
        private static bool _dangThoatCad;
        private static bool _daMocThoat;

        public static PhotoToDxfViewModel LayHoacTaoVm(string mauNhan = "#5B3FD1", string thuMucModule = null)
        {
            if (_vm != null) return _vm;
            string tm = thuMucModule;
            if (string.IsNullOrWhiteSpace(tm))
            {
                string dllDir = Path.GetDirectoryName(typeof(PhotoToDxfHost).Assembly.Location);
                tm = Directory.GetParent(dllDir)?.Parent?.FullName ?? "";
            }
            _vm = new PhotoToDxfViewModel(mauNhan, tm);
            if (!_daMocThoat)
            {
                _daMocThoat = true;
                AppDomain.CurrentDomain.ProcessExit += (s, e) => DongKhiThoatCad();
            }
            return _vm;
        }

        public static void MoCuaSo(string mauNhan = "#5B3FD1", string thuMucModule = null)
        {
            PhotoToDxfViewModel vm = LayHoacTaoVm(mauNhan, thuMucModule);
            if (_win == null)
            {
                _win = TaoCuaSo(vm);
            }
            if (!_win.IsVisible)
            {
                _win.Show();
            }
            if (_win.WindowState == WindowState.Minimized)
            {
                _win.WindowState = WindowState.Normal;
            }
            _win.Activate();
            vm.CuaSoDangMo = true;
        }

        public static void DongKhiThoatCad()
        {
            _dangThoatCad = true;
            try { _vm?.HuyTatCaKhiThoatCad(); } catch (Exception) { }
            if (_win == null) return;
            try
            {
                LuuViTri(_win);
                PhotoToDxfWindow w = _win;
                _win = null;
                w.Dispatcher?.Invoke(() => w.Close());
            }
            catch (Exception) { _win = null; }
        }

        private static PhotoToDxfWindow TaoCuaSo(PhotoToDxfViewModel vm)
        {
            var w = new PhotoToDxfWindow(vm);
            w.Icon = _iconP2D ?? (_iconP2D = TaoIconP2D());
            Rect? r = _viTri ?? DocViTriReg();
            if (r.HasValue)
            {
                w.WindowStartupLocation = WindowStartupLocation.Manual;
                w.Left = r.Value.Left;
                w.Top = r.Value.Top;
                w.Width = r.Value.Width;
                w.Height = r.Value.Height;
            }
            w.SourceInitialized += (s, e) =>
            {
                try { DatAppUserModelId(new WindowInteropHelper(w).Handle, AppUserModelIdP2D); } catch (Exception) { }
            };
            w.Closing += (s, e) =>
            {
                LuuViTri(w);
                if (!_dangThoatCad)
                {
                    e.Cancel = true;
                    w.Hide();
                    vm.CuaSoDangMo = false;
                }
            };
            w.Closed += (s, e) =>
            {
                LuuViTri(w);
                vm.CuaSoDangMo = false;
                if (_win == w) _win = null;
            };
            try { System.Windows.Forms.Integration.ElementHost.EnableModelessKeyboardInterop(w); } catch (Exception) { }
            return w;
        }

        private static void LuuViTri(Window w)
        {
            if (w == null) return;
            try
            {
                Rect r = w.WindowState == WindowState.Normal ? new Rect(w.Left, w.Top, w.Width, w.Height) : w.RestoreBounds;
                if (double.IsNaN(r.Left) || double.IsNaN(r.Top) || double.IsInfinity(r.Left) || double.IsInfinity(r.Top)) return;
                if (r.Width < 400 || r.Height < 300) return;
                _viTri = r;
                using (var k = Microsoft.Win32.Registry.CurrentUser.CreateSubKey(@"Software\OFT_Lisp\OhtaTool\AI"))
                {
                    k?.SetValue("win_left", r.Left.ToString("0", CultureInfo.InvariantCulture));
                    k?.SetValue("win_top", r.Top.ToString("0", CultureInfo.InvariantCulture));
                    k?.SetValue("win_w", r.Width.ToString("0", CultureInfo.InvariantCulture));
                    k?.SetValue("win_h", r.Height.ToString("0", CultureInfo.InvariantCulture));
                }
            }
            catch (Exception) { }
        }

        private static Rect? DocViTriReg()
        {
            try
            {
                using (var k = Microsoft.Win32.Registry.CurrentUser.OpenSubKey(@"Software\OFT_Lisp\OhtaTool\AI"))
                {
                    if (k == null) return null;
                    if (double.TryParse(k.GetValue("win_left") as string, NumberStyles.Float, CultureInfo.InvariantCulture, out double l) &&
                        double.TryParse(k.GetValue("win_top") as string, NumberStyles.Float, CultureInfo.InvariantCulture, out double t) &&
                        double.TryParse(k.GetValue("win_w") as string, NumberStyles.Float, CultureInfo.InvariantCulture, out double w) &&
                        double.TryParse(k.GetValue("win_h") as string, NumberStyles.Float, CultureInfo.InvariantCulture, out double h) &&
                        w >= 480 && h >= 380)
                    {
                        double sw = SystemParameters.VirtualScreenWidth, sh = SystemParameters.VirtualScreenHeight;
                        double sl = SystemParameters.VirtualScreenLeft, st = SystemParameters.VirtualScreenTop;
                        if (l >= sl - 100 && l < sl + sw - 80 && t >= st - 40 && t < st + sh - 80)
                            return new Rect(l, t, w, h);
                    }
                }
            }
            catch (Exception) { }
            return null;
        }

        private static ImageSource TaoIconP2D()
        {
            var dv = new DrawingVisual();
            using (DrawingContext dc = dv.RenderOpen())
            {
                var nen = new SolidColorBrush(Color.FromRgb(0x5B, 0x3F, 0xD1));
                var vien = new SolidColorBrush(Color.FromRgb(0x43, 0x2B, 0xA8));
                dc.DrawRoundedRectangle(nen, new Pen(vien, 2.0), new Rect(2, 2, 60, 60), 12, 12);

                var tf = new Typeface(new FontFamily("Segoe UI"), FontStyles.Normal, FontWeights.Bold, FontStretches.Normal);
                var ft = new FormattedText("P2D", CultureInfo.InvariantCulture, FlowDirection.LeftToRight, tf, 24, Brushes.White, 1.0);
                dc.DrawText(ft, new Point((64 - ft.Width) / 2.0, (64 - ft.Height) / 2.0));
            }
            var bmp = new RenderTargetBitmap(64, 64, 96, 96, PixelFormats.Pbgra32);
            bmp.Render(dv);
            bmp.Freeze();
            return bmp;
        }

        private static void DatAppUserModelId(IntPtr hwnd, string appId)
        {
            if (hwnd == IntPtr.Zero || string.IsNullOrEmpty(appId)) return;
            IPropertyStore store = null;
            var pv = new PropVariant();
            try
            {
                Guid iid = typeof(IPropertyStore).GUID;
                if (SHGetPropertyStoreForWindow(hwnd, ref iid, out store) != 0 || store == null) return;
                var key = new PropertyKey(new Guid("9F4C2855-9F79-4B39-A8D0-E1D42DE1D5F3"), 5);
                pv.vt = 31;
                pv.pwszVal = Marshal.StringToCoTaskMemUni(appId);
                store.SetValue(ref key, ref pv);
                store.Commit();
            }
            catch (Exception) { }
            finally
            {
                try { PropVariantClear(ref pv); } catch (Exception) { }
                if (store != null) { try { Marshal.ReleaseComObject(store); } catch (Exception) { } }
            }
        }

        [DllImport("shell32.dll")]
        private static extern int SHGetPropertyStoreForWindow(IntPtr hwnd, ref Guid iid, [MarshalAs(UnmanagedType.Interface)] out IPropertyStore propertyStore);

        [DllImport("ole32.dll")]
        private static extern int PropVariantClear(ref PropVariant pvar);

        [StructLayout(LayoutKind.Sequential, Pack = 4)]
        private struct PropertyKey
        {
            public Guid fmtid;
            public uint pid;
            public PropertyKey(Guid fmtid, uint pid) { this.fmtid = fmtid; this.pid = pid; }
        }

        [StructLayout(LayoutKind.Explicit)]
        private struct PropVariant
        {
            [FieldOffset(0)] public ushort vt;
            [FieldOffset(8)] public IntPtr pwszVal;
        }

        [ComImport]
        [Guid("886D8EEB-8CF2-4446-8D02-CDBA1DBDCF99")]
        [InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
        private interface IPropertyStore
        {
            [PreserveSig] int GetCount(out uint cProps);
            [PreserveSig] int GetAt(uint iProp, out PropertyKey pkey);
            [PreserveSig] int GetValue(ref PropertyKey key, out PropVariant pv);
            [PreserveSig] int SetValue(ref PropertyKey key, ref PropVariant pv);
            [PreserveSig] int Commit();
        }
    }
}
