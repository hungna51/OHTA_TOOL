using System;
using System.Collections.Generic;
using System.IO;
using System.Text;

namespace ZwCadPlugin.Core
{
    public sealed class DumpBuoc
    {
        public string Buoc { get; }
        private readonly StringBuilder _sb = new StringBuilder();

        public DumpBuoc(string buoc) { Buoc = buoc; }

        public static string DuongDan(string buoc) =>
            Path.Combine(Path.GetTempPath(), "gro_" + GroCongTac.ChuanMa(buoc) + "_dump.txt");

        public DumpBuoc Dong(string loai, params string[] truong)
        {
            _sb.Append(loai);
            foreach (string t in truong) _sb.Append('\t').Append((t ?? "").Replace('\t', ' ').Replace('\n', ' '));
            _sb.Append('\n');
            return this;
        }

        public string Ghi(string duongDan = null)
        {
            try
            {
                string p = duongDan ?? DuongDan(Buoc);
                File.WriteAllText(p, "#buoc\t" + Buoc + "\t" + DateTime.Now.ToString("yyyy-MM-dd HH:mm:ss") + "\n" + _sb, new UTF8Encoding(false));
                return p;
            }
            catch { return null; }
        }

        public static List<string[]> Doc(string duongDan)
        {
            var ds = new List<string[]>();
            foreach (string l in File.ReadAllLines(duongDan, Encoding.UTF8))
            {
                if (l.Length == 0 || l[0] == '#') continue;
                ds.Add(l.Split('\t'));
            }
            return ds;
        }
    }
}
