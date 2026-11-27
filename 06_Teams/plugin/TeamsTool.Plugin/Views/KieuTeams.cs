using System;
using System.Collections.Generic;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Input;
using System.Windows.Media;

namespace TeamsTool.Views
{
    /// <summary>
    /// Bộ vector SVG nét phác tay kiểu Koboyo (viewBox="0 0 24 24", rules/05-icon-va-ui.md) — dùng chung cho OhtaTeams và tab CAD.
    /// </summary>
    internal static class Ic
    {
        public const string Refresh = "M19.5,11.5 C19.3,7.3 15.9,4.2 11.7,4.3 C8.7,4.4 6.1,6.1 4.9,8.7 M4.5,4.9 L4.7,9.0 L8.8,8.7 M4.6,12.8 C5.0,16.9 8.4,19.8 12.5,19.7 C15.5,19.6 18.1,17.8 19.2,15.1 M19.5,19.1 L19.3,15.0 L15.2,15.3";
        public const string Search = "M10.6,4.5 C14.0,4.5 16.7,7.2 16.7,10.6 C16.7,14.0 14.0,16.7 10.6,16.7 C7.2,16.7 4.5,14.0 4.5,10.6 C4.5,7.2 7.2,4.5 10.6,4.5 Z M15.1,15.1 L19.8,19.8";
        public const string Columns = "M4.2,5.3 C4.2,4.4 4.9,3.8 5.8,3.8 L18.2,3.8 C19.1,3.8 19.8,4.4 19.8,5.3 L19.8,18.7 C19.8,19.6 19.1,20.2 18.2,20.2 L5.8,20.2 C4.9,20.2 4.2,19.6 4.2,18.7 Z M9.4,4.0 L9.4,20.0 M14.6,4.0 L14.6,20.0";
        public const string Sparkle = "M12.0,3.2 L13.7,9.5 L20.1,11.2 L13.7,12.9 L12.0,19.3 L10.3,12.9 L3.9,11.2 L10.3,9.5 Z M18.4,16.5 L19.1,18.4 L21.0,19.1 L19.1,19.8 L18.4,21.7 L17.7,19.8 L15.8,19.1 L17.7,18.4 Z";
        public const string Folder = "M3.4,7.2 C3.4,5.9 4.3,5.1 5.6,5.1 L9.3,5.1 C10,5.1 10.6,5.5 11.1,6.1 L12.3,7.4 L18.6,7.5 C19.8,7.5 20.6,8.4 20.6,9.6 L20.4,17.5 C20.4,18.7 19.5,19.5 18.3,19.5 L5.6,19.6 C4.3,19.6 3.5,18.7 3.5,17.5 Z";
        public const string FolderPlus = "M3.4,7.2 C3.4,5.9 4.3,5.1 5.6,5.1 L9.3,5.1 C10,5.1 10.6,5.5 11.1,6.1 L12.3,7.4 L18.6,7.5 C19.8,7.5 20.6,8.4 20.6,9.6 L20.4,17.5 C20.4,18.7 19.5,19.5 18.3,19.5 L5.6,19.6 C4.3,19.6 3.5,18.7 3.5,17.5 Z M12.0,10.8 L12.0,16.0 M9.4,13.4 L14.6,13.4";
        public const string Paperclip = "M15.8,6.8 L8.7,13.9 C7.5,15.1 7.5,17.0 8.7,18.2 C9.9,19.4 11.8,19.4 13.0,18.2 L19.2,12.0 C21.0,10.2 21.0,7.2 19.2,5.4 C17.4,3.6 14.4,3.6 12.6,5.4 L5.8,12.2 C4.3,13.7 4.3,16.2 5.8,17.7";
        public const string Send = "M20.4,4.2 L10.2,13.9 M20.4,4.2 L14.1,20.2 L10.2,13.9 L3.8,9.9 Z";
        public const string Pin = "M9.2,4.4 L15.2,4.5 L14.4,9.8 L17.3,12.7 L17.2,14.1 L6.9,14.1 L6.8,12.7 L9.8,9.8 Z M12.0,14.2 L12.0,20.5";
        public const string Edit = "M15.8,4.6 L19.4,8.2 L8.7,18.9 L4.4,19.6 L5.1,15.3 Z M13.4,7.0 L17.0,10.6";
        public const string External = "M14.2,4.2 L19.8,4.2 L19.8,9.8 M11.4,12.6 L19.5,4.5 M18.2,13.4 L18.2,18.2 C18.2,19.2 17.4,19.9 16.4,19.9 L5.8,19.9 C4.8,19.9 4.1,19.2 4.1,18.2 L4.1,7.6 C4.1,6.6 4.8,5.9 5.8,5.9 L10.6,5.9";
        public const string Back = "M19.0,12.0 L5.4,12.0 M10.6,6.8 L5.2,12.0 L10.6,17.2";
        public const string User = "M12.0,11.6 C14.1,11.6 15.8,9.9 15.8,7.8 C15.8,5.7 14.1,4.0 12.0,4.0 C9.9,4.0 8.2,5.7 8.2,7.8 C8.2,9.9 9.9,11.6 12.0,11.6 Z M5.2,19.8 C5.5,16.5 8.3,14.3 12.0,14.3 C15.7,14.3 18.5,16.5 18.8,19.8";
        public const string Doc = "M6.5,3.8 L14.4,3.8 L18.2,7.6 L18.2,20.2 L6.5,20.2 Z M14.2,4.0 L14.2,7.8 L18.0,7.8 M9.3,11.8 L15.2,11.8 M9.3,15.4 L14.1,15.4";
        public const string Plus = "M12.0,5.2 L12.0,18.8 M5.2,12.0 L18.8,12.0";
        public const string Check = "M5.2,12.6 C7.1,14.5 8.8,16.3 10.1,17.7 C12.9,13.8 15.9,9.9 19.1,6.4";
        public const string Close = "M6.4,6.5 C9.8,9.9 14.1,14.2 17.6,17.5 M17.5,6.4 C14.1,9.9 9.8,14.2 6.5,17.6";
        public const string Sidebar = "M4.2,5.3 C4.2,4.4 4.9,3.8 5.8,3.8 L18.2,3.8 C19.1,3.8 19.8,4.4 19.8,5.3 L19.8,18.7 C19.8,19.6 19.1,20.2 18.2,20.2 L5.8,20.2 C4.9,20.2 4.2,19.6 4.2,18.7 Z M14.6,4.0 L14.6,20.0";
        public const string Chat = "M4.6,6.4 C4.6,5.2 5.5,4.4 6.7,4.4 L17.3,4.4 C18.5,4.4 19.4,5.2 19.4,6.4 L19.4,14.5 C19.4,15.7 18.5,16.5 17.3,16.5 L9.8,16.5 L5.6,19.8 L5.6,16.5 C5.0,16.3 4.6,15.6 4.6,14.5 Z";
        public const string Settings = "M12.0,8.7 C13.8,8.7 15.3,10.2 15.3,12.0 C15.3,13.8 13.8,15.3 12.0,15.3 C10.2,15.3 8.7,13.8 8.7,12.0 C8.7,10.2 10.2,8.7 12.0,8.7 Z M12,3.3 L12,5.4 M12,18.6 L12,20.7 M3.3,12 L5.4,12 M18.6,12 L20.7,12 M5.9,5.9 L7.4,7.4 M16.6,16.6 L18.1,18.1 M18.1,5.9 L16.6,7.4 M7.4,16.6 L5.9,18.1";
        public const string Lab = "M9.3,4.2 L14.7,4.2 M10.3,4.3 L10.3,9.6 L5.6,17.9 C5.1,18.8 5.7,19.8 6.8,19.8 L17.2,19.8 C18.3,19.8 18.9,18.8 18.4,17.9 L13.7,9.6 L13.7,4.3 M7.9,14.2 L16.1,14.2";
        public const string ChevronRight = "M9.2,6.4 C11.3,8.5 13.3,10.4 15.0,12.0 C13.2,13.7 11.3,15.6 9.2,17.6";
        public const string ChevronDown = "M6.4,9.2 C8.5,11.3 10.4,13.3 12.0,15.0 C13.7,13.2 15.6,11.3 17.6,9.2";
        public const string Warn = "M12.0,4.1 C12.5,4.1 13.0,4.4 13.3,4.9 L20.3,17.8 C20.8,18.7 20.1,19.7 19.1,19.7 L4.9,19.7 C3.9,19.7 3.2,18.7 3.7,17.8 L10.7,4.9 C11.0,4.4 11.5,4.1 12.0,4.1 Z M12.0,9.6 L12.0,13.9 M12.0,16.8 L12.0,17.1";
        public const string Play = "M7.2,5.3 L18.4,12.0 L7.2,18.7 Z";
    }

    /// <summary>Hệ thống thiết kế chung cho OhtaTeams và tab Teams CAD: bảng màu thoáng, nút viền sắc nét, icon vector Koboyo.</summary>
    internal static class KieuTeams
    {
        public static readonly Brush Nen = Mau("#F4F6F9");
        public static readonly Brush ChuChinh = Mau("#102A43");
        public static readonly Brush ChuPhu = Mau("#52606D");
        public static readonly Brush Vien = Mau("#D9E2EC");
        public static readonly Brush VienDam = Mau("#CBD2D9");
        public static readonly FontFamily Font = new FontFamily("Segoe UI, Meiryo UI, Yu Gothic UI");

        private static readonly Dictionary<string, Geometry> _geo = new Dictionary<string, Geometry>();

        public static Brush Mau(string hex) => (Brush)new BrushConverter().ConvertFromString(hex);

        /// <summary>Icon vector đơn sắc theo khung 24x24, bo tròn đầu nét.</summary>
        public static UIElement Icon(string pathData, Brush stroke, double size = 14, double day = 1.8)
        {
            if (!_geo.TryGetValue(pathData, out Geometry g))
            {
                g = Geometry.Parse(pathData);
                if (g.CanFreeze) g.Freeze();
                _geo[pathData] = g;
            }
            var p = new System.Windows.Shapes.Path
            {
                Data = g,
                Stroke = stroke,
                StrokeThickness = day,
                StrokeStartLineCap = PenLineCap.Round,
                StrokeEndLineCap = PenLineCap.Round,
                StrokeLineJoin = PenLineJoin.Round,
            };
            var c = new Canvas { Width = 24, Height = 24 };
            c.Children.Add(p);
            return new Viewbox
            {
                Width = size,
                Height = size,
                Stretch = Stretch.Uniform,
                VerticalAlignment = VerticalAlignment.Center,
                Child = c,
            };
        }

        private static ControlTemplate MauNut(bool chinh)
        {
            var bd = new FrameworkElementFactory(typeof(Border), "Bd");
            bd.SetValue(Border.CornerRadiusProperty, new CornerRadius(6));
            bd.SetValue(Border.BackgroundProperty, new TemplateBindingExtension(Control.BackgroundProperty));
            bd.SetValue(Border.BorderBrushProperty, new TemplateBindingExtension(Control.BorderBrushProperty));
            bd.SetValue(Border.BorderThicknessProperty, new TemplateBindingExtension(Control.BorderThicknessProperty));
            bd.SetValue(Border.PaddingProperty, new TemplateBindingExtension(Control.PaddingProperty));
            var cp = new FrameworkElementFactory(typeof(ContentPresenter));
            cp.SetValue(FrameworkElement.HorizontalAlignmentProperty, HorizontalAlignment.Center);
            cp.SetValue(FrameworkElement.VerticalAlignmentProperty, VerticalAlignment.Center);
            bd.AppendChild(cp);
            var t = new ControlTemplate(typeof(Button)) { VisualTree = bd };
            var hover = new Trigger { Property = UIElement.IsMouseOverProperty, Value = true };
            if (chinh)
                hover.Setters.Add(new Setter(UIElement.OpacityProperty, 0.9, "Bd"));
            else
            {
                hover.Setters.Add(new Setter(Border.BackgroundProperty, Mau("#F0F4F8"), "Bd"));
                hover.Setters.Add(new Setter(Border.BorderBrushProperty, Mau("#9FB3C8"), "Bd"));
            }
            var tat = new Trigger { Property = UIElement.IsEnabledProperty, Value = false };
            tat.Setters.Add(new Setter(UIElement.OpacityProperty, 0.45, "Bd"));
            t.Triggers.Add(hover);
            t.Triggers.Add(tat);
            return t;
        }

        /// <summary>Nút bo góc: chính = nền màu nhấn chữ trắng; phụ = nền trắng viền mảnh.</summary>
        public static Button Nut(string chu, Brush nen, RoutedEventHandler bam, bool chinh = true)
        {
            var b = new Button
            {
                Content = chu,
                Template = MauNut(chinh),
                Cursor = Cursors.Hand,
                Background = chinh ? nen : Brushes.White,
                BorderBrush = chinh ? Brushes.Transparent : VienDam,
                BorderThickness = new Thickness(chinh ? 0 : 1),
                Foreground = chinh ? Brushes.White : Mau("#243B53"),
                FontWeight = chinh ? FontWeights.SemiBold : FontWeights.Normal,
                Padding = new Thickness(11, 6, 11, 6),
                Margin = new Thickness(0, 2, 6, 2),
                VerticalContentAlignment = VerticalAlignment.Center,
            };
            if (bam != null) b.Click += bam;
            return b;
        }

        /// <summary>Nút bo góc kèm icon SVG nét mảnh Koboyo tự ăn màu chữ.</summary>
        public static Button NutIcon(string chu, string iconData, Brush nen, RoutedEventHandler bam, bool chinh = true, double coIcon = 14)
        {
            Brush mauChu = chinh ? Brushes.White : Mau("#243B53");
            var sp = new StackPanel { Orientation = Orientation.Horizontal, VerticalAlignment = VerticalAlignment.Center };
            if (!string.IsNullOrEmpty(iconData))
            {
                UIElement ic = Icon(iconData, mauChu, coIcon);
                if (ic is FrameworkElement fe && !string.IsNullOrEmpty(chu)) fe.Margin = new Thickness(0, 0, 6, 0);
                sp.Children.Add(ic);
            }
            if (!string.IsNullOrEmpty(chu))
                sp.Children.Add(new TextBlock { Text = chu, VerticalAlignment = VerticalAlignment.Center });
            Button b = Nut(null, nen, bam, chinh);
            b.Content = sp;
            return b;
        }

        /// <summary>Nút bán trong suốt trên thanh Header màu chàm (#22FFFFFF → hover #38FFFFFF).</summary>
        public static Button NutHeader(string chu, string iconData, RoutedEventHandler bam, string goiY = null)
        {
            var bd = new FrameworkElementFactory(typeof(Border), "Bd");
            bd.SetValue(Border.BackgroundProperty, new TemplateBindingExtension(Control.BackgroundProperty));
            bd.SetValue(Border.CornerRadiusProperty, new CornerRadius(5));
            bd.SetValue(Border.PaddingProperty, new TemplateBindingExtension(Control.PaddingProperty));
            var cp = new FrameworkElementFactory(typeof(ContentPresenter));
            cp.SetValue(FrameworkElement.HorizontalAlignmentProperty, HorizontalAlignment.Center);
            cp.SetValue(FrameworkElement.VerticalAlignmentProperty, VerticalAlignment.Center);
            bd.AppendChild(cp);
            var t = new ControlTemplate(typeof(Button)) { VisualTree = bd };
            var hover = new Trigger { Property = UIElement.IsMouseOverProperty, Value = true };
            hover.Setters.Add(new Setter(Border.BackgroundProperty, Mau("#38FFFFFF"), "Bd"));
            t.Triggers.Add(hover);

            var sp = new StackPanel { Orientation = Orientation.Horizontal, VerticalAlignment = VerticalAlignment.Center };
            if (!string.IsNullOrEmpty(iconData))
            {
                UIElement ic = Icon(iconData, Brushes.White, 13.5, 1.8);
                if (ic is FrameworkElement fe && !string.IsNullOrEmpty(chu)) fe.Margin = new Thickness(0, 0, 5, 0);
                sp.Children.Add(ic);
            }
            if (!string.IsNullOrEmpty(chu))
                sp.Children.Add(new TextBlock { Text = chu, FontSize = 11.5, Foreground = Brushes.White, VerticalAlignment = VerticalAlignment.Center });

            var b = new Button
            {
                Content = sp,
                Template = t,
                Background = Mau("#22FFFFFF"),
                Foreground = Brushes.White,
                Padding = new Thickness(9, 5, 9, 5),
                Margin = new Thickness(0, 0, 6, 0),
                Cursor = Cursors.Hand,
                VerticalAlignment = VerticalAlignment.Center,
                ToolTip = goiY,
            };
            if (bam != null) b.Click += bam;
            return b;
        }

        public static Border The(UIElement noiDung) => new Border
        {
            Child = noiDung,
            Background = Brushes.White,
            BorderBrush = Vien,
            BorderThickness = new Thickness(1),
            CornerRadius = new CornerRadius(7),
            Padding = new Thickness(12),
            Margin = new Thickness(0, 0, 0, 10),
        };

        /// <summary>Nút bánh răng trắng trên header, dùng vector Koboyo sắc nét ở mọi DPI.</summary>
        public static Button NutCaiDat(Brush mau, RoutedEventHandler bam)
        {
            var bd = new FrameworkElementFactory(typeof(Border), "Bd");
            bd.SetValue(Border.BackgroundProperty, Brushes.White);
            bd.SetValue(Border.BorderBrushProperty, Mau("#D9E2EC"));
            bd.SetValue(Border.BorderThicknessProperty, new Thickness(1));
            bd.SetValue(Border.CornerRadiusProperty, new CornerRadius(5));
            var cp = new FrameworkElementFactory(typeof(ContentPresenter));
            cp.SetValue(FrameworkElement.HorizontalAlignmentProperty, HorizontalAlignment.Center);
            cp.SetValue(FrameworkElement.VerticalAlignmentProperty, VerticalAlignment.Center);
            bd.AppendChild(cp);
            var t = new ControlTemplate(typeof(Button)) { VisualTree = bd };
            var hover = new Trigger { Property = UIElement.IsMouseOverProperty, Value = true };
            hover.Setters.Add(new Setter(Border.BackgroundProperty, Mau("#EEF2FF"), "Bd"));
            t.Triggers.Add(hover);

            var b = new Button
            {
                Template = t,
                Width = 29,
                Height = 29,
                Cursor = Cursors.Hand,
                Content = Icon(Ic.Settings, mau, 15.5, 1.8),
                VerticalAlignment = VerticalAlignment.Center,
                Margin = new Thickness(2, 0, 0, 0),
                ToolTip = "Cài đặt Teams & AI",
            };
            if (bam != null) b.Click += bam;
            return b;
        }
    }
}
