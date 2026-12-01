using System;
using System.Collections.Generic;
using System.Linq;

namespace ZwCadPlugin.Core
{
    public sealed class NetVao
    {
        public string Handle;
        public string Loai;
        public string Layer;
        public string Linetype;
        public double X, Y, R;
        public bool CoTam;
    }

    public sealed class VongTron
    {
        public NetVao Net;
        public double X, Y, R;
    }

    public static class PhanLoaiNet
    {
        public sealed class KetQua
        {
            public List<NetVao> Lines = new List<NetVao>();
            public List<NetVao> Arcs = new List<NetVao>();
            public List<VongTron> Circles = new List<VongTron>();
            public List<VongTron> Tiny = new List<VongTron>();
        }

        public const int ToiDaQuetCaBanVe = 500;

        public static string HoaAscii(string s)
        {
            if (s == null) return null;
            char[] c = s.ToCharArray();
            for (int i = 0; i < c.Length; i++) if (c[i] >= 'a' && c[i] <= 'z') c[i] = (char)(c[i] - 32);
            return new string(c);
        }

        public static KetQua Chay(string layGoc, string ltLayerGoc, IList<NetVao> ss, IList<NetVao> cirAll, IList<NetVao> arcAll)
        {
            var kq = new KetQua();
            string layHoa = HoaAscii(layGoc ?? "");
            var lines = new List<NetVao>();
            var arcs = new List<NetVao>();
            var circles = new List<VongTron>();
            var tiny = new List<VongTron>();

            if (ss != null)
                foreach (NetVao n in ss)
                {
                    if (n.Layer == null || HoaAscii(n.Layer) != layHoa) continue;
                    string lt = string.IsNullOrEmpty(n.Linetype) || HoaAscii(n.Linetype) == "BYLAYER" ? ltLayerGoc : n.Linetype;
                    if (lt == null) lt = "Continuous";
                    bool cont = HoaAscii(lt) == "CONTINUOUS";
                    if (n.Loai == "LINE" && cont) lines.Add(n);
                    else if (n.Loai == "ARC" && cont) arcs.Add(n);
                    else if (n.Loai == "CIRCLE" && n.CoTam)
                    {
                        var v = new VongTron { Net = n, X = n.X, Y = n.Y, R = n.R };
                        circles.Add(v);
                        if (n.R <= 1.5) tiny.Add(v);
                    }
                }

            if (cirAll != null)
                for (int i = 0; i < cirAll.Count && i < ToiDaQuetCaBanVe; i++)
                {
                    NetVao n = cirAll[i];
                    if (!n.CoTam) continue;
                    bool trung = false;
                    foreach (VongTron c in circles)
                    {
                        double dx = c.X - n.X, dy = c.Y - n.Y;
                        if (Math.Sqrt(dx * dx + dy * dy) <= 0.5) { trung = true; break; }
                    }
                    if (!trung) circles.Add(new VongTron { Net = n, X = n.X, Y = n.Y, R = n.R });
                }

            if (arcAll != null)
            {
                var co = new HashSet<string>(arcs.Select(a => a.Handle), StringComparer.Ordinal);
                for (int i = 0; i < arcAll.Count && i < ToiDaQuetCaBanVe; i++)
                {
                    NetVao n = arcAll[i];
                    if (co.Add(n.Handle)) arcs.Add(n);
                }
            }

            lines.Reverse(); arcs.Reverse(); circles.Reverse(); tiny.Reverse();
            kq.Lines = lines; kq.Arcs = arcs; kq.Circles = circles; kq.Tiny = tiny;
            return kq;
        }

        public static void WcsSangOcs(double px, double py, double pz, double nx, double ny, double nz, out double ox, out double oy)
        {
            double l = Math.Sqrt(nx * nx + ny * ny + nz * nz);
            if (l < 1e-12 || (nx == 0 && ny == 0 && nz > 0)) { ox = px; oy = py; return; }
            nx /= l; ny /= l; nz /= l;
            double ax, ay, az;
            if (Math.Abs(nx) < 1.0 / 64 && Math.Abs(ny) < 1.0 / 64) { ax = nz; ay = 0; az = -nx; }
            else { ax = -ny; ay = nx; az = 0; }
            double la = Math.Sqrt(ax * ax + ay * ay + az * az);
            ax /= la; ay /= la; az /= la;
            double bx = ny * az - nz * ay, by = nz * ax - nx * az, bz = nx * ay - ny * ax;
            ox = px * ax + py * ay + pz * az;
            oy = px * bx + py * by + pz * bz;
        }
    }
}
