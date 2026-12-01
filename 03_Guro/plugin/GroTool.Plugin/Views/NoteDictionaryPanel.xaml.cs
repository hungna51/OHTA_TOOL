using System;
using System.Collections.ObjectModel;
using System.ComponentModel;
using System.Linq;
using System.Threading.Tasks;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Data;
using System.Windows.Input;
using ZwCadPlugin.Core;
using ZwCadPlugin.Models;

namespace ZwCadPlugin.Views
{
    public partial class NoteDictionaryPanel : UserControl
    {
        private ObservableCollection<NoteDictionaryItem> _items;
        private ICollectionView _view;

        private bool _daMo;

        public bool DaMo => _daMo;

        public NoteDictionaryPanel()
        {
            InitializeComponent();
            LoadData();
            Loaded += Panel_Loaded;
        }

        private Window Chu => Window.GetWindow(this);

        private void Panel_Loaded(object sender, RoutedEventArgs e)
        {
            if (_daMo) return;
            _daMo = true;
            TxtSheetUrl.Text = JapanNoteTranslator.GetSheetUrl();
            ChkAutoUpload.IsChecked = JapanNoteTranslator.GetAutoUpload();
            HienNgayCapNhat();
            TxtTim.Focus();
        }

        private void HienNgayCapNhat()
        {
            string ngay = JapanNoteTranslator.NgayCapNhat();
            LblCapNhat.Text = "Tự cập nhật mỗi ngày · lần cuối: " + (string.IsNullOrEmpty(ngay) ? "chưa tải lần nào" : ngay);
        }

        private void LoadData()
        {
            var rawList = JapanNoteTranslator.GetItems();
            _items = new ObservableCollection<NoteDictionaryItem>(rawList);
            DgrDictionary.ItemsSource = _items;
            _view = CollectionViewSource.GetDefaultView(_items);
            _view.Filter = KhopTim;
            CapNhatThongKe();
        }

        private void CapNhatThongKe()
        {
            int tong = _items?.Count ?? 0;
            int hien = _view?.Cast<object>().Count() ?? tong;
            LblStatus.Text = $"Tổng cộng: {tong} từ khóa" + (hien != tong ? $" (đang lọc: {hien})" : "") +
                             " — bấm đúp một dòng để sửa hoặc xóa.";
        }

        private async void DongBoSheet_Click(object sender, RoutedEventArgs e)
        {
            await ThucHienDongBoAsync(hienThongBao: true);
        }

        private async void DayLenSheet_Click(object sender, RoutedEventArgs e)
        {
            await ThucHienDayLenAsync(hienThongBao: true);
        }

        private async Task ThucHienDayLenAsync(bool hienThongBao)
        {
            var validItems = _items.Where(x => !string.IsNullOrWhiteSpace(x?.Japanese)).ToList();
            if (validItems.Count == 0)
            {
                if (hienThongBao)
                    MessageBox.Show(Chu, "Không có từ khóa nào để tải lên!", "Thông báo", MessageBoxButton.OK, MessageBoxImage.Warning);
                return;
            }

            BtnUpload.IsEnabled = false;
            string oldText = BtnUpload.Content?.ToString();
            BtnUpload.Content = "⏳ Đang đẩy...";
            LblStatus.Text = "Đang tải dữ liệu lên Google Sheet...";

            try
            {
                string url = TxtSheetUrl.Text?.Trim();
                if (string.IsNullOrWhiteSpace(url))
                    url = JapanNoteTranslator.DefaultGoogleScriptUrl;

                var kq = await JapanNoteTranslator.UploadToGoogleSheetAsync(validItems, url);
                if (kq.Message == "NEED_SETUP")
                {
                    MessageBox.Show(Chu, "Vui lòng dán đường link Google Apps Script Web App (dạng https://script.google.com/macros/s/.../exec) vào ô trên!", "Thông báo", MessageBoxButton.OK, MessageBoxImage.Warning);
                    TxtSheetUrl.Focus();
                    return;
                }

                if (kq.Success)
                {
                    LblStatus.Text = kq.Message;
                    if (hienThongBao)
                    {
                        MessageBox.Show(Chu, kq.Message, "Thành công", MessageBoxButton.OK, MessageBoxImage.Information);
                    }
                }
                else
                {
                    LblStatus.Text = kq.Message;
                    if (hienThongBao)
                    {
                        MessageBox.Show(Chu, kq.Message, "Lỗi khi tải lên", MessageBoxButton.OK, MessageBoxImage.Error);
                    }
                }
            }
            catch (Exception ex)
            {
                ZwCadPlugin.OhtaBugBridge.Log("GRO/NoteDictionaryPanel.xaml", ex);
                string loi = "Lỗi khi tải lên: " + ex.Message;
                LblStatus.Text = loi;
                if (hienThongBao)
                {
                    MessageBox.Show(Chu, loi, "Lỗi", MessageBoxButton.OK, MessageBoxImage.Error);
                }
            }
            finally
            {
                BtnUpload.Content = oldText ?? "⬆ Đẩy lên Sheet";
                BtnUpload.IsEnabled = true;
            }
        }

        private async Task ThucHienDongBoAsync(bool hienThongBao)
        {
            string url = TxtSheetUrl.Text?.Trim();
            if (string.IsNullOrWhiteSpace(url))
            {
                if (hienThongBao)
                    MessageBox.Show(Chu, "Vui lòng nhập đường link Google Sheet!", "Thông báo", MessageBoxButton.OK, MessageBoxImage.Warning);
                return;
            }

            BtnSync.IsEnabled = false;
            string oldText = BtnSync.Content?.ToString();
            BtnSync.Content = "⏳ Đang tải...";
            LblStatus.Text = "Đang kết nối và tải dữ liệu từ Google Sheet...";

            try
            {
                var kq = await JapanNoteTranslator.SyncFromGoogleSheetAsync(url);
                if (kq.Success)
                {
                    LoadData();
                    HienNgayCapNhat();
                    LblStatus.Text = kq.Message;
                    if (hienThongBao)
                    {
                        MessageBox.Show(Chu, kq.Message, "Đồng bộ thành công", MessageBoxButton.OK, MessageBoxImage.Information);
                    }
                }
                else
                {
                    LblStatus.Text = kq.Message;
                    if (hienThongBao)
                    {
                        MessageBox.Show(Chu, kq.Message, "Lỗi đồng bộ", MessageBoxButton.OK, MessageBoxImage.Error);
                    }
                }
            }
            catch (Exception ex)
            {
                ZwCadPlugin.OhtaBugBridge.Log("GRO/NoteDictionaryPanel.xaml", ex);
                string loi = $"Lỗi kết nối Google Sheet: {ex.Message}";
                LblStatus.Text = loi;
                if (hienThongBao)
                {
                    MessageBox.Show(Chu, loi, "Lỗi", MessageBoxButton.OK, MessageBoxImage.Error);
                }
            }
            finally
            {
                BtnSync.Content = oldText ?? "⬇ Tải từ Sheet";
                BtnSync.IsEnabled = true;
            }
        }

        private void AutoUpload_Changed(object sender, RoutedEventArgs e)
        {
            if (ChkAutoUpload != null)
            {
                JapanNoteTranslator.SetAutoUpload(ChkAutoUpload.IsChecked == true);
            }
        }

        private bool KhopTim(object o)
        {
            string tim = TxtTim?.Text?.Trim();
            if (string.IsNullOrEmpty(tim) || !(o is NoteDictionaryItem it)) return true;
            string chu = ((it.Japanese ?? "") + " " + (it.Vietnamese ?? "")).ToLowerInvariant();
            return tim.ToLowerInvariant().Split(new[] { ' ' }, StringSplitOptions.RemoveEmptyEntries).All(chu.Contains);
        }

        private void TxtTim_TextChanged(object sender, TextChangedEventArgs e)
        {
            _view?.Refresh();
            CapNhatThongKe();
        }

        public void ThemTu()
        {
            var w = new NoteTuWindow(null, null, false) { Owner = Chu };
            if (w.ShowDialog() != true || w.KetQua != NoteTuWindow.KetThuc.Luu) return;

            var existing = _items.FirstOrDefault(x => string.Equals(x.Japanese, w.Japanese, StringComparison.OrdinalIgnoreCase));
            if (existing != null)
            {
                existing.Vietnamese = w.Vietnamese;
            }
            else
            {
                existing = new NoteDictionaryItem { Japanese = w.Japanese, Vietnamese = w.Vietnamese };
                _items.Add(existing);
            }
            _view?.Refresh();
            DgrDictionary.SelectedItem = existing;
            DgrDictionary.ScrollIntoView(existing);
            CapNhatThongKe();
        }

        private void Dgr_MouseDoubleClick(object sender, MouseButtonEventArgs e)
        {
            if (!(DgrDictionary.SelectedItem is NoteDictionaryItem item)) return;
            var w = new NoteTuWindow(item.Japanese, item.Vietnamese, true) { Owner = Chu };
            if (w.ShowDialog() != true) return;
            if (w.KetQua == NoteTuWindow.KetThuc.Xoa)
            {
                _items.Remove(item);
            }
            else if (w.KetQua == NoteTuWindow.KetThuc.Luu)
            {
                item.Japanese = w.Japanese;
                item.Vietnamese = w.Vietnamese;
            }
            _view?.Refresh();
            CapNhatThongKe();
        }

        public void KhoiPhuc()
        {
            var res = MessageBox.Show(Chu,
                "Bạn có chắc muốn khôi phục từ điển về danh mục chuẩn ban đầu?\nCác từ khóa tự thêm sẽ bị đặt lại.",
                "Xác nhận",
                MessageBoxButton.YesNo,
                MessageBoxImage.Question);

            if (res == MessageBoxResult.Yes)
            {
                JapanNoteTranslator.ResetToDefaults();
                LoadData();
            }
        }

        public async Task LuuAsync()
        {
            if (!_daMo) return;

            JapanNoteTranslator.SetSheetUrl(TxtSheetUrl.Text?.Trim());
            JapanNoteTranslator.SetAutoUpload(ChkAutoUpload.IsChecked == true);

            var validItems = _items.Where(x => !string.IsNullOrWhiteSpace(x.Japanese)).ToList();
            JapanNoteTranslator.SaveItems(validItems);

            if (ChkAutoUpload.IsChecked == true && validItems.Count > 0)
            {
                string scriptUrl = JapanNoteTranslator.GetScriptUrl();
                string sheetUrl = TxtSheetUrl.Text?.Trim();
                if (!string.IsNullOrWhiteSpace(scriptUrl) || (!string.IsNullOrWhiteSpace(sheetUrl) && sheetUrl.Contains("script.google.com")))
                {
                    try
                    {
                        await JapanNoteTranslator.UploadToGoogleSheetAsync(validItems);
                    }
                    catch { }
                }
            }
        }
    }
}
