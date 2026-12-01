"""Mẫu ghi ai\\chi_tiet.json cho skill ohta-doc (đọc tay thay phòng AI 1 + 2).
Chép ra scratchpad, sửa TM / TEP / danh sách TAM / NGHI_VAN, chạy: python -I mau_chi_tiet.py
Đơn đã có chi_tiet.json: script không ghi đè — đọc file cũ và sửa từng tấm thay vì chạy lại."""
import hashlib
import io
import json
import os

TM = r"<thư mục đơn>"          # vd %USERPROFILE%\OneDrive - OFT\DTK\131464
TEP = "<tệp bản vẽ>.pdf"       # tên tệp trong ai\goc
AI = os.path.join(TM, "ai")


def tam(**k):
    """Một tấm. kieu_td = phang (tấm phẳng) | be / cuon … theo ChiTietTam.cs; bien_dang = tên mẫu trong ve_dxf\\thu_vien."""
    # bien_dang mặc định "chua_co" làm khối vẽ báo lỗi: hình không phải chữ nhật (tròn, có tai, T, L…) phải ghi bien_dang="da_giac" + "dinh" (xem ohta-doc mục 2)
    t = {"tep": TEP, "trang": "1", "so_ban_ve": "", "ten": "", "M": "", "Z": "", "T": "", "Q": "", "mat": "",
         "kich_thuoc": "", "dung_sai": "", "ghi_chu_jp": "", "ghi_chu_vi": "", "mo_ta": "", "kieu_td": "phang", "td_x": "", "td_y": "",
         "ghi_chu_td": "", "bien_dang": "chua_co", "mo_ta_bien_dang": "", "tham_so": "", "goc": "", "khoet": "", "ly_do_sua": "",
         "canh": [], "lo": [], "ke_gaki": [], "vung": {}, "vung_phieu": {}, "dim_khach": [], "moi": True, "da_phong_to": True,
         "theo_tra_loi": [], "khong_chac": [], "da_sua": [], "gia_tri_ai": {}}
    t.update(k)
    return t


def dim(loai, gia_tri, tu=0, den=0, tai=0):
    """Dim khách ghi: loai ngang | doc | phi | r; tu / den = toạ độ hai đầu trên trục đo (r: tâm x, y); tai = vị trí đường dim (trục kia).
    xien / goc (cạnh xiên, góc): thêm "diem" — xem dim_khach trong ChiTietTam.cs."""
    return {"loai": loai, "gia_tri": gia_tri, "tu": tu, "den": den, "tai": tai}


def lo(d, vi_tri, kieu="", taro="", ghi_chu=""):
    """Nhóm lỗ cùng cỡ: vi_tri = [(x, y), …] tâm từ góc trái dưới hình trải phẳng."""
    return {"d": d, "so_luong": len(vi_tri), "taro": taro, "kieu": kieu, "ghi_chu": ghi_chu, "cach_duong_be": -1,
            "vi_tri": [{"x": x, "y": y} for x, y in vi_tri], "noi_tam": False}


TAM = [
    # Ví dụ tấm đa giác (đơn 131464): mẫu da_giac vẽ viền kín theo "dinh" [[x, y] | [x, y, R bo], …] từ góc trái dưới;
    # M đúng một dòng catalog.csv, Z theo M (--ve-lai cũng tự chuẩn hoá)
    tam(ten="Tấm móc コ 68×35", M="SUS304 No.1", Z="SUS-N2", T="6", Q="5", kich_thuoc="68 x 35", td_x="68", td_y="35", bien_dang="da_giac",
        dinh=[[0, 0], [0, 35], [68, 35], [68, 0], [45, 0], [45, 10], [58, 10], [58, 25], [10, 25], [10, 10], [20, 10], [20, 0]],
        dim_khach=[dim("ngang", 68, 0, 68, 45), dim("doc", 35, 0, 35, 78)]),
]

NGHI_VAN = []   # vấn đề cần hỏi khách: {"ma", "muc": vang|do, "nhom": khach, "tam", "noi_dung", …} — xem ChiTietTam.cs
HOI_DAP = []    # câu đã hỏi người dùng: {"ma": "Q1", "tam": "<mã tấm>", "cau_hoi", "de_xuat", "tra_loi"} — gửi kèm tin chuỗi đơn
CHU_Y = ""      # cột 注意 của đơn: nguyên văn + cách đã áp (trống = đơn không ghi)
CAN_CHECK = ""  # dòng "Nhờ check kỹ:" của tin chuỗi đơn (trống = tự ghép từ khong_chac)


def ma_bam(f):
    with open(f, "rb") as o:
        return hashlib.sha256(o.read()).hexdigest()


f = os.path.join(AI, "chi_tiet.json")
assert not os.path.exists(f), "chi_tiet.json đã có — sửa file cũ, không ghi đè"
ct = {"token_vao": 0, "token_ra": 0, "tien": 0, "xac_nhan": "", "ma_bam_da_doc": {TEP: ma_bam(os.path.join(AI, "goc", TEP))},
      "tam": TAM, "nghi_van": NGHI_VAN, "ghi_chu_don": {TEP: "", "注意": CHU_Y}, "bai_hoc": [], "da_rut_bai_hoc": [],
      "hoi_dap": HOI_DAP, "can_check": CAN_CHECK}
with io.open(f, "w", encoding="utf-8", newline="\n") as o:
    json.dump(ct, o, ensure_ascii=False, indent=2)
print("ok", f, len(TAM), "tam")
