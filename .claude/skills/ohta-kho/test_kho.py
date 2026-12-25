"""python -m pytest -q test_kho.py: khong can kho that."""
import json
import subprocess

import kho


def gia(monkeypatch, tmp_path, ra):
    (tmp_path / "settings.json").write_text(json.dumps(
        {"may_chu": "https://kho.test:1", "khoa_truy_cap": "KHOA-BI-MAT", "chung_chi": "a.crt"}), encoding="utf-8")
    monkeypatch.setenv("OHTA_KHO_PLUGIN", str(tmp_path))
    gui = {}

    def run(lenh, input, **k):
        gui.update(json.loads(input), lenh=lenh)
        return subprocess.CompletedProcess(lenh, 0, json.dumps(ra).encode(), b"")
    monkeypatch.setattr(kho.subprocess, "run", run)
    return gui


def test_luon_khai_la_ai(monkeypatch, tmp_path):
    gui = gia(monkeypatch, tmp_path, {"result": {"ok": True}})
    yc = {"hanh_dong": "sua", "dau_vet": {"ai": "nguoi"}}
    assert kho.goi("du-lieu", yc, "PO", "thử") == ({"ok": True}, None)
    assert gui["dau_vet"] == {"ai": "ai", "thay_mat": "PO", "luot": "thử"}
    assert gui["lenh"][1:] == ["tool", "du-lieu"]


def test_loi_khong_lo_khoa_va_dia_chi(monkeypatch, tmp_path, capsys):
    gia(monkeypatch, tmp_path, {"error": "https://kho.test:1 từ chối KHOA-BI-MAT"})
    ra, loi = kho.goi("du-lieu", {})
    assert ra is None and "KHOA-BI-MAT" not in loi and "kho.test" not in loi


def test_chua_cai(monkeypatch, tmp_path):
    monkeypatch.setenv("OHTA_KHO_PLUGIN", str(tmp_path))
    assert kho.goi("trang-thai", {}) == (None, "máy này chưa cài plugin kho")
