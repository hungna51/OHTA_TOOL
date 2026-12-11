"""Sinh va chay file Python rieng cua tung tam (ai\\ho_so\\<bango>\\<bango>.py).

File .py nay doc lap hoan toan voi mau trong thu_vien/, su dung truc tiep cac ham
cua moi_truong.NenVe voi toa do va con so tuong minh de nguoi dung va AI de doc,
de kiem tra va tinh chinh truc tiep tung net ma khong lam anh huong mau goc.
"""
import ast
import importlib.util
import math
import os
import re
import uuid

_TU_CAM = (
    "open", "exec", "eval", "compile", "__import__", "globals", "locals",
    "getattr", "setattr", "delattr", "input", "breakpoint", "vars", "dir",
)
_MOD_CAM = ("os", "sys", "subprocess", "socket", "shutil", "ctypes", "pathlib", "urllib", "requests", "importlib")
_CHUOI_CAM = (
    "open(", "exec(", "eval(", "compile(", "__import__", "globals(", "locals(",
    "getattr(", "setattr(", "os.", "sys.", "subprocess", "socket", "shutil",
    "ctypes", "pathlib", "urllib", "requests", "input(",
)


def kiem_ma_tam(ma):
    """Kiem tra an toan ma Python cua tam truoc khi chay. Tra None neu hop le."""
    if not ma or not ma.strip():
        return "Ma Python cua tam dang trong."
    try:
        tree = ast.parse(ma)
    except SyntaxError as ex:
        return "Loi cu phap Python dong %s: %s" % (ex.lineno or "?", ex.msg)

    co_ham = any(isinstance(n, ast.FunctionDef) and n.name == "ve_tam" for n in tree.body)
    if not co_ham:
        return "Ma tam thieu ham def ve_tam(nen)."

    for node in ast.walk(tree):
        if isinstance(node, ast.Import):
            for alias in node.names:
                goc = (alias.name or "").split(".")[0]
                if goc not in ("math", "moi_truong"):
                    return "Chi duoc import math hoac moi_truong (thay '%s')." % alias.name
        elif isinstance(node, ast.ImportFrom):
            goc = (node.module or "").split(".")[0]
            if goc not in ("math", "moi_truong"):
                return "Chi duoc import tu math hoac moi_truong (thay '%s')." % (node.module or "")
        elif isinstance(node, ast.Call):
            if isinstance(node.func, ast.Name) and node.func.id in _TU_CAM:
                return "Khong duoc dung ham '%s' trong code tam." % node.func.id
            if isinstance(node.func, ast.Attribute) and node.func.attr in _TU_CAM:
                return "Khong duoc dung '%s' trong code tam." % node.func.attr
        elif isinstance(node, ast.Name) and node.id in _MOD_CAM:
            return "Khong duoc dung module '%s' trong code tam." % node.id

    for dong in ma.replace("\r", "").splitlines():
        d = dong.strip()
        if d.startswith("#"):
            continue
        for c in _CHUOI_CAM:
            if c in d:
                return "Ma chua tu khoa cam '%s'." % c.rstrip("(")
    return None


def _f(v):
    r = round(float(v), 4)
    if abs(r) < 1e-9:
        r = 0.0
    if abs(r - round(r)) < 1e-6:
        return str(int(round(r)))
    return ("%g" % r)


def _pt(p):
    return "(%s, %s)" % (_f(p[0]), _f(p[1]))


def _mau_arg(e):
    c = int(e.dxf.get("color", 256) or 256)
    return ", mau=%d" % c if 1 <= c <= 255 and c != 256 else ""


_NHAN_VN = re.compile(r"^\s*([VNvn])\s*\(\s*([\d.]+)\s*(?:%%[dD]|°|\\U\+00B0)\s*\)\s*$")


def _mau_val(e):
    c = int(e.dxf.get("color", 256) or 256)
    return c if 1 <= c <= 255 and c != 256 else None


def xuat_ma_tam(nen, t, tep_py):
    """Duyet modelspace da ve xong va xuat file <bango>.py doc lap trong ho so tam."""
    import moi_truong as mt

    bango = t.get("bango") or "tam"
    x0, y0, x1, y1 = mt.khung_bao(nen)
    w = float(t.get("x") or 0) or max(0.0, x1 - x0)
    h = float(t.get("y") or 0) or max(0.0, y1 - y0)

    cat_lines = []
    slit_lines = []
    kg_lines = []
    tam_lines = []
    dim_lines = []
    khung_lines = []

    leader_mtext_handles = set()
    for e in nen.msp.query("LEADER"):
        ah = e.dxf.get("annotation_handle", None)
        if ah:
            leader_mtext_handles.add(str(ah).upper())

    for e in nen.msp:
        dx = e.dxftype()
        lop = str(e.dxf.get("layer") or "")
        lt = str(e.dxf.get("linetype") or "")
        mau_arg = _mau_arg(e)
        mau_val = _mau_val(e)

        if lop == mt.LOP_CAT:
            if dx == "LWPOLYLINE":
                pts = list(e.get_points("xyb"))
                co_bulge = any(abs(p[2]) > 1e-6 for p in pts)
                if not co_bulge and e.closed and len(pts) >= 3:
                    ds_p = ", ".join(_pt((p[0], p[1])) for p in pts)
                    cat_lines.append("    nen.vien([%s]%s)" % (ds_p, mau_arg))
                else:
                    for v in e.virtual_entities():
                        vdx = v.dxftype()
                        if vdx == "LINE":
                            cat_lines.append("    nen.duong(%s, %s%s)" % (_pt(v.dxf.start), _pt(v.dxf.end), mau_arg))
                        elif vdx == "ARC":
                            cat_lines.append("    nen.cung(%s, %s, %s, %s%s)" % (
                                _pt(v.dxf.center), _f(v.dxf.radius), _f(v.dxf.start_angle), _f(v.dxf.end_angle), mau_arg))
            elif dx == "LINE":
                if lt.upper() == mt.NET_BE.upper():
                    cat_lines.append("    nen.duong_be(%s, %s%s)" % (_pt(e.dxf.start), _pt(e.dxf.end), mau_arg))
                else:
                    cat_lines.append("    nen.duong(%s, %s%s)" % (_pt(e.dxf.start), _pt(e.dxf.end), mau_arg))
            elif dx == "ARC":
                cat_lines.append("    nen.cung(%s, %s, %s, %s%s)" % (
                    _pt(e.dxf.center), _f(e.dxf.radius), _f(e.dxf.start_angle), _f(e.dxf.end_angle), mau_arg))
            elif dx == "CIRCLE":
                c = e.dxf.center
                cat_lines.append("    nen.lo_tron(%s, %s, %s%s)" % (_f(c.x), _f(c.y), _f(e.dxf.radius * 2.0), mau_arg))

        elif lop == mt.LOP_SLIT and dx == "LINE":
            slit_lines.append("    nen.slit(%s, %s%s)" % (_pt(e.dxf.start), _pt(e.dxf.end), mau_arg))

        elif lop == mt.LOP_KEGAKI and dx == "LINE":
            kg_lines.append("    nen.duong_lop(%r, %s, %s%s)" % (mt.LOP_KEGAKI, _pt(e.dxf.start), _pt(e.dxf.end), mau_arg))

        elif lop == "0" and dx in ("LINE", "LWPOLYLINE"):
            if dx == "LINE":
                tam_lines.append("    nen.duong_lop('0', %s, %s%s)" % (_pt(e.dxf.start), _pt(e.dxf.end), mau_arg))
            else:
                pts = [tuple(p) for p in e.get_points("xy")]
                for a, b in zip(pts, pts[1:] + (pts[:1] if e.closed else [])):
                    tam_lines.append("    nen.duong_lop('0', %s, %s%s)" % (_pt(a), _pt(b), mau_arg))

        elif lop == mt.LOP_KHUNG and dx == "LWPOLYLINE":
            pts = list(e.get_points("xy"))
            if len(pts) >= 4:
                xs = [p[0] for p in pts]
                ys = [p[1] for p in pts]
                khung_lines.append("    nen.khung_in(%s, %s, %s, %s)" % (_f(min(xs)), _f(min(ys)), _f(max(xs)), _f(max(ys))))

        elif dx == "LEADER":
            pts = [tuple(p)[:2] for p in e.vertices]
            ah = str(e.dxf.get("annotation_handle", "") or "").upper()
            chu = ""
            if ah and ah in nen.doc.entitydb:
                ent = nen.doc.entitydb[ah]
                chu = ent.text if ent.dxftype() == "MTEXT" else ent.dxf.get("text", "")
            if pts and chu:
                ds_p = ", ".join(_pt(p) for p in pts)
                dim_lines.append("    nen.leader([%s], %r)" % (ds_p, chu))

        elif dx == "DIMENSION":
            line = _xuat_dim(e, lop, mt)
            if line:
                dim_lines.append(line)

        elif dx == "MTEXT":
            h_ent = str(e.dxf.get("handle", "") or "").upper()
            if h_ent in leader_mtext_handles:
                continue
            ins = e.dxf.insert
            cao = float(e.dxf.get("char_height", nen.cao_chu) or nen.cao_chu)
            dim_lines.append("    nen.chu(%s, %s, %r, cao=%s, lop=%r)" % (_f(ins.x), _f(ins.y), e.text, _f(cao), lop))

        elif dx == "TEXT" and lop == mt.LOP_DIM and _NHAN_VN.match(e.dxf.text or ""):
            m = _NHAN_VN.match(e.dxf.text)
            g = e.dxf.align_point if e.dxf.get("halign", 0) or e.dxf.get("valign", 0) else e.dxf.insert
            r = math.radians(float(e.dxf.get("rotation", 0) or 0))
            dim_lines.append("    nen.ky_hieu_be(%s, %s, %r, %s, cao=%s)" % (
                _pt((g.x - math.cos(r), g.y - math.sin(r))), _pt((g.x + math.cos(r), g.y + math.sin(r))),
                m.group(1).upper(), _f(m.group(2)), _f(e.dxf.height)))

        elif dx == "TEXT":
            ins = e.dxf.insert
            cao = float(e.dxf.get("height", nen.cao_chu) or nen.cao_chu)
            dim_lines.append("    nen.chu(%s, %s, %r, cao=%s, lop=%r)" % (_f(ins.x), _f(ins.y), e.dxf.text, _f(cao), lop))

        elif lop == mt.LOP_DIM:
            if dx == "LINE":
                if lt.upper() == "CENTER":
                    tam_lines.append("    nen.duong_tam(%s, %s)" % (_pt(e.dxf.start), _pt(e.dxf.end)))
                else:
                    tam_lines.append("    nen.duong_lop(%r, %s, %s%s)" % (lop, _pt(e.dxf.start), _pt(e.dxf.end), mau_arg))
            elif dx == "ARC":
                net_arg = (", net=%r" % lt) if lt else ""
                tam_lines.append("    nen.cung_lop(%r, %s, %s, %s, %s%s%s)" % (
                    lop, _pt(e.dxf.center), _f(e.dxf.radius), _f(e.dxf.start_angle), _f(e.dxf.end_angle), net_arg, mau_arg))
            elif dx == "CIRCLE":
                c = e.dxf.center
                tam_lines.append("    nen.tron_lop(%r, %s, %s, %s%s)" % (lop, _f(c.x), _f(c.y), _f(e.dxf.radius * 2.0), mau_arg))
            elif mau_val is not None:
                pass

    out = [
        '"""Ho so code Python rieng cua tam %s (doc lap voi mau thu_vien).' % bango,
        'Kich thuoc bao: %s x %s mm. Sua truc tiep trong ve_tam(nen) roi chay lai de cap nhat DXF.' % (_f(w), _f(h)),
        '"""',
        "import math",
        "import moi_truong as mt",
        "",
        "",
        "def ve_tam(nen):",
        "    nen.dat_ti_le(%s, %s)" % (_f(w), _f(h)),
    ]
    if cat_lines:
        out.append("")
        out.append("    # 1. Vien cat & lo (0-KAKOU)")
        out.extend(cat_lines)
    if slit_lines:
        out.append("")
        out.append("    # 2. Net slit (4-SHT)")
        out.extend(slit_lines)
    if kg_lines:
        out.append("")
        out.append("    # 3. Dau ke gaki (3-KEGAKI)")
        out.extend(kg_lines)
    if tam_lines:
        out.append("")
        out.append("    # 4. Duong tam & net phu (1-SUNPOU)")
        out.extend(tam_lines)
    if dim_lines:
        out.append("")
        out.append("    # 5. Kich thuoc & ghi chu")
        out.extend(dim_lines)
    if khung_lines:
        out.append("")
        out.append("    # 6. Khung_IN")
        out.extend(khung_lines)

    os.makedirs(os.path.dirname(os.path.abspath(tep_py)), exist_ok=True)
    with open(tep_py, "w", encoding="utf-8", newline="\n") as f:
        f.write("\n".join(out) + "\n")


def _xuat_dim(e, lop, mt):
    try:
        kieu = e.dimtype & 7
        chu = e.dxf.get("text", "") or "<>"
        lop_arg = (", lop=%r" % lop) if lop != mt.LOP_DIM else ""
        chu_arg = (", chu=%r" % chu) if chu != "<>" else ""
        mau = e.override().get("dimclrt")
        mau_arg = (", mau=%d" % int(mau)) if mau and 1 <= int(mau) <= 255 else ""
        tm = e.dxf.get("text_midpoint")
        vt_arg = (", vi_tri_chu=%s" % _pt(tm)) if tm is not None and e.dxf.dimtype & 128 else ""
        if kieu in (0, 1):
            base = e.dxf.defpoint
            p1 = e.dxf.get("defpoint2", base)
            p2 = e.dxf.get("defpoint3", base)
            ang = float(e.dxf.get("angle", 0.0) or 0.0) % 180.0
            if ang < 1.0 or ang > 179.0:
                ya = (", y_a=%s" % _f(p1.y)) if abs(p1.y - p2.y) > 1e-4 else ""
                yb = (", y_b=%s" % _f(p2.y)) if abs(p1.y - p2.y) > 1e-4 else ""
                return "    nen.dim_ngang(%s, %s, %s, %s%s%s%s%s%s%s)" % (
                    _f(p1.x), _f(p2.x), _f(p1.y), _f(base.y), lop_arg, chu_arg, ya, yb, vt_arg, mau_arg)
            if abs(ang - 90.0) < 1.0:
                xa = (", x_a=%s" % _f(p1.x)) if abs(p1.x - p2.x) > 1e-4 else ""
                xb = (", x_b=%s" % _f(p2.x)) if abs(p1.x - p2.x) > 1e-4 else ""
                return "    nen.dim_doc(%s, %s, %s, %s%s%s%s%s%s%s)" % (
                    _f(p1.y), _f(p2.y), _f(p1.x), _f(base.x), lop_arg, chu_arg, xa, xb, vt_arg, mau_arg)
            return "    nen.dim_xien(%s, %s, %s%s)" % (_pt(p1), _pt(p2), _pt(base), lop_arg)
        if kieu == 4:
            tam = e.dxf.defpoint
            p4 = e.dxf.get("defpoint4", tam)
            r = math.hypot(p4.x - tam.x, p4.y - tam.y)
            if r <= 1e-6:
                return None
            goc = math.degrees(math.atan2(p4.y - tam.y, p4.x - tam.x))
            return "    nen.dim_r(%s, %s, goc=%s%s%s)" % (_pt(tam), _f(r), _f(goc), lop_arg, chu_arg)
        if kieu == 3:
            p1 = e.dxf.defpoint
            p4 = e.dxf.get("defpoint4", p1)
            cx, cy = (p1.x + p4.x) / 2.0, (p1.y + p4.y) / 2.0
            d = math.hypot(p1.x - p4.x, p1.y - p4.y)
            if d <= 1e-6:
                return None
            goc = math.degrees(math.atan2(p1.y - cy, p1.x - cx))
            return "    nen.dim_phi(%s, %s, %s, goc=%s%s%s)" % (_f(cx), _f(cy), _f(d), _f(goc), lop_arg, chu_arg)
        if kieu in (2, 5):
            dinh = e.dxf.get("defpoint5", e.dxf.defpoint)
            p1 = e.dxf.get("defpoint2", dinh)
            p2 = e.dxf.get("defpoint3", dinh)
            qua = e.dxf.get("defpoint", dinh)
            return "    nen.dim_goc(%s, %s, %s, %s%s)" % (_pt(dinh), _pt(p1), _pt(p2), _pt(qua), lop_arg)
    except Exception:
        return None
    return None


def chay_ma_tam(nen, tep_py):
    """Kiem tra an toan va chay ve_tam(nen) tu file <bango>.py."""
    with open(tep_py, "r", encoding="utf-8") as f:
        ma = f.read()
    loi = kiem_ma_tam(ma)
    if loi:
        raise ValueError("Code tam khong hop le (%s): %s" % (os.path.basename(tep_py), loi))
    spec = importlib.util.spec_from_file_location("ma_tam_" + uuid.uuid4().hex, tep_py)
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    mod.ve_tam(nen)
