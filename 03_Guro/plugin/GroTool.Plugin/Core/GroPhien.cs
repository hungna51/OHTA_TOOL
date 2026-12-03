using System;
using System.Collections.Generic;

namespace ZwCadPlugin.Core
{
    public sealed class GroPhien
    {
        private static readonly Dictionary<string, GroPhien> _ds = new Dictionary<string, GroPhien>(StringComparer.OrdinalIgnoreCase);

        public string Khoa { get; }
        public DateTime BatDau { get; }
        private readonly Dictionary<string, object> _du = new Dictionary<string, object>(StringComparer.Ordinal);

        public List<string> NhatKyAB { get; } = new List<string>();

        private GroPhien(string khoa) { Khoa = khoa; BatDau = DateTime.Now; }

        public static GroPhien Moi(string khoa)
        {
            var p = new GroPhien(khoa ?? "");
            _ds[khoa ?? ""] = p;
            return p;
        }

        public static GroPhien Lay(string khoa)
        {
            return _ds.TryGetValue(khoa ?? "", out GroPhien p) ? p : Moi(khoa);
        }

        public void Dat<T>(string ten, T giaTri) => _du[ten] = giaTri;

        public bool Co(string ten) => _du.ContainsKey(ten);

        public T Doc<T>(string ten) where T : class =>
            _du.TryGetValue(ten, out object o) ? o as T : null;
    }
}
