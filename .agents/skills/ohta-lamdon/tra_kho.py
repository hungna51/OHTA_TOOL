"""Tra kho tri thuc khi lam don, chi doc. Cach dung: tra-kho.md.

python -I tra_kho.py <skill> <thu muc don> [<yeu_cau.json>] [--kiem "<khach>" [--khuon <tam>=V16 ...]]
                     [--don-cu "<khach>"]
python -I tra_kho.py gom <du_lieu.json> "<nguoi>" <thu muc don> ...
"""
import argparse
import json
import os
import re
import subprocess
import sys
import unicodedata
from datetime import datetime, timezone

PLUGIN = os.path.expanduser("~/AHWorkflow/plugins/ohta-kho")
CHO = 10
SKILL = ("ohta-doc", "ohta-check", "ohta-thamkhao", "ohta-hoi", "ohta-ve")
CHUA = "chưa tra được kho"
CHI_DOC = {"du-lieu": ("tim", "xem", "luat-cua", "be"), "kho-don": ("ds", "xem", "tam-cua", "lo-gan-be"),
           "kiem-tra": ("nhanh", "so", "soan-hoi")}
AN = ("cua", "luat_ai", "khong_kiem_o_day", "ban", "bang_chung", "nhac", "ghi_tra_loi")


def doc(path):
    with open(path, encoding="utf-8-sig") as f:
        return json.load(f)


def ghi(path, v):
    with open(path + ".tam", "w", encoding="utf-8") as f:
        json.dump(v, f, ensure_ascii=False, indent=1)
    os.replace(path + ".tam", path)


def ma_don(thu_muc):
    ten = os.path.basename(os.path.abspath(thu_muc))
    m = re.search(r"\d{5,6}(-[0-9A-Za-z]+)*", ten)
    return m[0] if m else ten


def bang_gia(v):
    if isinstance(v, list):
        return any(map(bang_gia, v))
    return isinstance(v, dict) and ("gia" in str(v.get("bang", "")).split("_") or any(map(bang_gia, v.values())))


def goi(cong_cu, args, skill):
    """(cau tra loi, None) hoac (None, ly do). Khoa chi di tu settings.json cua plugin sang plugin."""
    if args.get("hanh_dong") not in CHI_DOC.get(cong_cu, ()):
        return None, "lệnh này không thuộc phần skill được đọc"
    if bang_gia(args):
        return None, "skill không tra giá"
    try:
        cai = doc(PLUGIN + "/settings.json")
    except (OSError, ValueError):
        return None, "máy này chưa cài plugin kho"
    if not all(str(cai.get(k) or "").strip() for k in ("may_chu", "khoa_truy_cap", "chung_chi")):
        return None, "máy này chưa có khóa của kho"
    env = dict(os.environ)
    env.update({"AHW_SETTING_" + k.upper(): str(v) for k, v in cai.items()})
    vao = {**args, "dau_vet": {"ai": "skill", "skill": skill}}
    try:
        r = subprocess.run([PLUGIN + "/ohta-plugin.exe", "tool", cong_cu], input=json.dumps(vao).encode(),
                           capture_output=True, env=env, timeout=CHO)
    except subprocess.TimeoutExpired:
        return None, f"kho không trả lời trong {CHO} giây"
    except OSError:
        return None, "không chạy được plugin kho"
    ra = r.stdout.decode("utf-8", "replace")
    try:
        v = json.loads(ra)
        if isinstance(v["result"], dict):
            return v["result"], None
    except (ValueError, KeyError, TypeError):
        pass
    try:
        ly_do = str(json.loads(ra)["error"])
    except (ValueError, KeyError, TypeError):
        ly_do = "plugin kho trả lời không đọc được"
    return None, re.sub(r"https?://\S+", "địa chỉ đã cài", ly_do.replace(str(cai["khoa_truy_cap"]), "…"))


def so(x):
    """mau_chi_tiet.py ghi T bang chu, kho chi nhan so."""
    try:
        return float(x)
    except (TypeError, ValueError):
        return x


def khoa(s):
    return "".join(unicodedata.normalize("NFKC", str(s or "")).lower().split())


def gon(v):
    """Bo phan lap lai va o trong, de cau tra loi ngan."""
    if isinstance(v, list):
        return [gon(x) for x in v]
    if isinstance(v, dict):
        return {k: gon(x) for k, x in v.items()
                if k not in AN and x not in (None, "", [], {}) and not (k == "id" and "ma_id" in v) and not (k == "cot" and isinstance(x, list))}
    return v


def cau_kiem(chi_tiet, khach, khuon, don):
    """Moi nhom tam cung vat lieu, do day, khuon, lo gan duong be nhat: mot cau `kiem-tra nhanh`."""
    la = set(khuon) - {t["ten"] for t in chi_tiet["tam"]}
    if la:
        sys.exit(f"--khuon ghi tấm không có trong chi_tiet.json: {', '.join(sorted(la))}")
    nhom = {}
    for t in chi_tiet["tam"]:
        cach = [c for c in (lo.get("cach_duong_be") for lo in t.get("lo") or []) if c is not None and c >= 0]
        o = {"khach": khach, "vat_lieu": t.get("M"), "do_day": so(t.get("T")), "khuon": khuon.get(t["ten"]),
             "cach": min(cach, default=None),
             "chua_do": (t["ten"] in khuon and len(cach) < len(t.get("lo") or [])) or None}
        o = {k: v for k, v in o.items() if v not in (None, "")}
        nhom.setdefault(json.dumps(o, ensure_ascii=False), []).append(t["ten"])
    return [{"cong_cu": "kiem-tra", "hanh_dong": "nhanh", "tam": ", ".join(ten), **json.loads(o), "don": don}
            for o, ten in nhom.items()]


def ket_luan(luat, tam, skill, don, viec, luc):
    return [{"luc": luc, "muc": x["muc"], "tam": tam, "viec": x.get("vi") or x.get("thi") or x["ma"],
             "nguoi_tra_loi": None, "tra_loi": None,
             "dau_vet": {"ai": "skill", "skill": skill, "thay_mat": None, "luot": don, "luat": [x["ma"]],
                         "dua_vao": f"Đơn {don}, {viec}"}}
            for x in luat if x.get("muc") in ("Hỏi", "Chặn")]


class Lan:
    """Mot lan tra: hoi lan luot, in cau tra loi, ghi vao ai/tra_kho.json cua don."""

    def __init__(self, skill, thu_muc):
        self.tep = os.path.join(thu_muc, "ai", "tra_kho.json")
        self.so = doc(self.tep) if os.path.isfile(self.tep) else {"lan_tra": [], "ket_luan": []}
        self.skill, self.don, self.mat_kho, self.nhac, self.moi = skill, ma_don(thu_muc), None, {}, []

    def hoi(self, c, in_ra=True):
        args = {k: so(v) if k in ("do_day", "cach") else v for k, v in c.items() if k not in ("cong_cu", "tam", "chua_do")}
        cong_cu, tam = c.get("cong_cu"), c.get("tam")
        da_bao = bool(self.mat_kho)
        v, loi = (None, self.mat_kho) if da_bao else goi(cong_cu, args, self.skill)
        if loi and re.search("không trả lời trong|Không tới được|máy này|không chạy được", loi):
            self.mat_kho = loi  # khong bat don cho them cho tung cau con lai
        if v is not None:
            try:
                kq = self.xu_ly(v, args["hanh_dong"])
            except (AttributeError, KeyError, TypeError):
                loi = "kho trả lời khác dạng đã biết"
        luc = datetime.now(timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")
        lan = {"luc": luc, "skill": self.skill, "tam": tam, "hoi": {"cong_cu": cong_cu, **args}}
        self.moi.append(lan)
        if loi:
            lan["ket_qua"] = f"{CHUA}: {loi}"
        if not da_bao:
            print(f"\n## {tam or ''} {json.dumps(lan['hoi'], ensure_ascii=False)}")
        if loi:
            if not da_bao:
                print(lan["ket_qua"])
            return None
        luat, ap_dung, nhac, chinh = kq
        lan.update({"ket_qua": "đã tra", "luat": sorted(ap_dung)})
        lan.update({k: v[k] for k in ("ket_luan", "chua_kiem", "ghi_tra_loi") if v.get(k)})
        if c.get("chua_do"):
            lan.setdefault("chua_kiem", []).append({"viec": "lỗ gần đường bẻ", "vi": "có lỗ chưa ghi cach_duong_be"})
            print(f"{tam}: CHƯA KIỂM đủ, có lỗ chưa ghi cach_duong_be")
        if args["hanh_dong"] in ("nhanh", "soan-hoi"):  # tra bang thi khong phai ket luan ve tam cua don
            self.ghi_ket_luan(v, luat, tam, args["hanh_dong"], luc, bool(c.get("chua_do")))
        self.nhac.update(nhac)
        if in_ra:
            print(json.dumps(chinh, ensure_ascii=False))
        return v

    def ghi_ket_luan(self, v, luat, tam, viec, luc, thieu):
        ds = self.so["ket_luan"]
        if viec == "nhanh" and not thieu and v.get("ket_luan") != "Chưa đủ số để kết luận":
            # kiem du so lan nay thay cau chua ai tra loi cua lan truoc cho cung tam
            ten = set((tam or "").split(", "))
            ds = [k for k in ds if k["tra_loi"] or not k["dau_vet"]["dua_vao"].endswith(" nhanh")
                  or not ten & set((k["tam"] or "").split(", "))]
        da_co = {(k["tam"], k["muc"], k["viec"]) for k in ds}
        self.so["ket_luan"] = ds + [k for k in ket_luan(luat, tam, self.skill, self.don, f"kiem-tra {viec}", luc)
                                    if (k["tam"], k["muc"], k["viec"]) not in da_co]

    @staticmethod
    def xu_ly(v, viec):
        """(luat vuong, ma luat ap dung, luat AI tu giu, phan in ra) cua mot cau tra loi."""
        chinh = gon(v)
        if viec == "luat-cua":  # o day `cua` la dong duoc hoi, khong phai cua kiem
            luat = []
            chinh = {"luat": [{k: x.get(k) for k in ("ma", "muc", "khi", "thi")} for x in v["dong"]]}
            ap_dung = {x["ma"] for x in v["dong"]}
        else:
            luat = [x for cua in v.get("cua") or [] for x in cua["luat"]]  # `tim` khong co `cua`
            ap_dung = {x["ma"] for x in luat}
        vuong = [{k: x.get(k) for k in ("ma", "muc", "vi")} for x in luat if x.get("muc") in ("Hỏi", "Chặn")]
        if vuong and viec != "nhanh":  # `nhanh` da co `vuong`
            chinh["luat"] = vuong
        if viec == "ds":  # ca tram don: chi can ma, id va loi da gap
            chinh = {"tong": v.get("tong"), "id_theo_ma": {d["ma"]: d["id"] for d in v["don"]},
                     "co_loi": [gon({k: d.get(k) for k in ("ma", "khach", "ngay_hoan_thanh", "loi")})
                                for d in v["don"] if d.get("loi")]}
        nhac = {x["ma"]: " → ".join(x[k] for k in ("khi", "thi") if x.get(k))
                for x in (v.get("khong_kiem_o_day") or []) + (v.get("luat_ai") or []) if not x["ma"].startswith("GIA")}
        return luat, ap_dung, nhac, chinh

    def don_cu(self, khach, chi_tiet):
        """Don cu cung khach, vat lieu, do day cho tung nhom tam, xong gan nhat truoc."""
        ds = self.hoi({"cong_cu": "kho-don", "hanh_dong": "ds", "tim": khach, "gioi_han": 100}, False)
        ds = {d["id"]: d for d in (ds or {}).get("don", []) if d["ma"] != self.don and d.get("ngay_hoan_thanh")}
        cu = self.hoi({"cong_cu": "kho-don", "hanh_dong": "tam-cua", "cac_id": list(ds)}, False) if ds else None
        nhom = {}
        for t in chi_tiet["tam"]:
            nhom.setdefault((t.get("M"), so(t.get("T"))), []).append(t["ten"])
        goi_y = []
        for (m, day), ten in nhom.items():
            theo = {x["id"]: [t["ten"] for t in x["tam"] if khoa(t.get("vat_lieu")) == khoa(m) and so(t.get("do_day")) == day]
                    for x in (cu or {}).get("don", [])}
            goi_y.append({"tam": ", ".join(ten), "vat_lieu": m, "do_day": day, "don_cu": [
                {"don": d["ma"], "khach": d["khach"], "xong": d["ngay_hoan_thanh"], "tam": theo[i][:5], "loi": d.get("loi")}
                for i, d in ds.items() if theo.get(i)][:5] or "không có"})
        if self.moi[-1]["ket_qua"] == "đã tra":
            self.moi[-1]["goi_y"] = goi_y
            print("\n".join(json.dumps(gon(g), ensure_ascii=False) for g in goi_y))

    def xong(self):
        if self.nhac:
            print("\n## Kho không kiểm hộ, tự giữ\n" + "\n".join(f"{m}: {n}" for m, n in sorted(self.nhac.items())))
        self.so["lan_tra"] += self.moi
        os.makedirs(os.path.dirname(self.tep), exist_ok=True)
        ghi(self.tep, self.so)
        hong = sum(x["ket_qua"] != "đã tra" for x in self.moi)
        print(f"\n{len(self.moi) - hong}/{len(self.moi)} câu đã tra" + (f"; {hong} câu {CHUA}" if hong else "")
              + f". Đã ghi {self.tep}")


def gom(tep, nguoi, cac_don):
    """Chep ket luan Hoi, Chan cua tung don vao du_lieu.json, de vao kho cung don."""
    du = doc(tep)
    for thu_muc in cac_don:
        p = os.path.join(thu_muc, "ai", "tra_kho.json")
        ds = doc(p)["ket_luan"] if os.path.isfile(p) else []
        for k in ds:
            k["dau_vet"]["thay_mat"] = k["dau_vet"].get("thay_mat") or nguoi
        if ds:  # mot don co the co hai thu muc: cua nguoi lam va cua lan check
            theo = {(k["luc"], k["tam"], k["viec"]): k for k in du.setdefault("ket_luan", {}).get(ma_don(thu_muc), []) + ds}
            du["ket_luan"][ma_don(thu_muc)] = list(theo.values())
        print(f"{ma_don(thu_muc)}: {len(ds)} kết luận, {sum(not k['tra_loi'] for k in ds)} chưa có trả lời")
    ghi(tep, du)


def main():
    sys.stdout.reconfigure(encoding="utf-8")
    if sys.argv[1:2] == ["gom"] and len(sys.argv) > 4:
        return gom(sys.argv[2], sys.argv[3], sys.argv[4:])
    p = argparse.ArgumentParser(usage=__doc__)
    p.add_argument("skill", choices=SKILL)
    p.add_argument("don")
    p.add_argument("yeu_cau", nargs="?")
    p.add_argument("--kiem", metavar="KHACH")
    p.add_argument("--khuon", nargs="+", default=[])
    p.add_argument("--don-cu", metavar="KHACH")
    a = p.parse_args()
    if not os.path.isdir(a.don) or (a.yeu_cau, a.kiem, a.don_cu) == (None, None, None):
        p.error("cần thư mục đơn có thật, và tệp yêu cầu, --kiem hoặc --don-cu")
    tep = a.yeu_cau
    if tep and not os.path.isfile(tep):
        tep = os.path.join(a.don, tep)
        if not os.path.isfile(tep):
            p.error(f"không thấy tệp yêu cầu {a.yeu_cau}")
    cau = doc(tep) if tep else []
    cau = cau if isinstance(cau, list) else [cau]
    chi_tiet = doc(os.path.join(a.don, "ai", "chi_tiet.json")) if (a.kiem, a.don_cu) != (None, None) else None
    lan = Lan(a.skill, a.don)
    if a.kiem is not None:
        cau += cau_kiem(chi_tiet, a.kiem, dict(k.rsplit("=", 1) for k in a.khuon), lan.don)
    for c in cau:
        lan.hoi(c)
    if a.don_cu:
        lan.don_cu(a.don_cu, chi_tiet)
    lan.xong()


if __name__ == "__main__":
    main()
