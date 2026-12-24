r"""Báo cáo check hằng ngày: một mẫu cố định, chỉ đổi dữ liệu.

python -I bao_cao_mau.py --mau <thư mục>   ghi <thư mục>\du_lieu.json mẫu để điền
python -I bao_cao_mau.py <thư mục>         đọc <thư mục>\du_lieu.json, ghi <thư mục>\index.html
python -I bao_cao_mau.py --test            tự kiểm

Ảnh bằng chứng để ở <thư mục>\img\<mã đơn>.jpg (thẻ có trường "img"). Đăng artifact bằng publish_files:
index.html + img\*.jpg. Cập nhật báo cáo cũ: publish_files với slug và base_version, chỉ cần liệt kê index.html.
"""
import html
import json
import re
import sys
from pathlib import Path

E = html.escape

CSS = """:root{color-scheme:light dark;--bg:light-dark(#fff,#0d1416);--card:light-dark(#fff,#132024);--ink:light-dark(#14161a,#e7ecec);--mut:light-dark(#5b6268,#9aa6a8);--rule:light-dark(#dde1e3,#26363b);--teal:light-dark(#0b5d63,#5cc3c9);--soft:light-dark(#f1f5f5,#16262b);
--x:light-dark(#b23a2a,#ff8a76);--d:light-dark(#b8740d,#f2b45a);--w:light-dark(#6a5bb0,#b3a7f0);--o:light-dark(#2f7d4f,#6fd49a);--g:light-dark(#7d8790,#8f9aa2)}
:root[data-theme=light]{color-scheme:light}:root[data-theme=dark]{color-scheme:dark}
*{box-sizing:border-box;min-width:0}
body{margin:0;background:var(--bg);color:var(--ink);font:15px/1.55 Inter,system-ui,sans-serif}
.wrap{max-width:1120px;margin:0 auto;padding:0 18px}
header{padding:26px 0 8px}
.eyebrow{font:600 12px Inter,sans-serif;letter-spacing:.08em;text-transform:uppercase;color:var(--teal)}
h1{font:600 clamp(23px,3.4vw,32px)/1.25 'Noto Serif',Georgia,serif;margin:6px 0 8px;text-wrap:balance}
.lead{color:var(--mut);max-width:72ch;margin:0 0 6px}
.tabs{position:sticky;top:0;z-index:5;background:var(--bg);border-bottom:1px solid var(--rule)}
.seg{display:flex;gap:4px;overflow-x:auto;padding:8px 0}
.seg a{flex:none;padding:7px 14px;border-radius:999px;color:var(--mut);text-decoration:none;font-weight:500}
.seg a[aria-current=page]{background:var(--teal);color:light-dark(#fff,#0d1416)}
.seg a:focus-visible,button:focus-visible,summary:focus-visible{outline:2px solid var(--teal);outline-offset:2px}
#ctl{padding:10px 0 4px}
.bar{display:flex;height:34px;border-radius:9px;overflow:hidden;gap:2px}
.bar button{border:0;cursor:pointer;color:light-dark(#fff,#0d1416);font:600 13px Inter,sans-serif;min-width:34px}
.chips{display:flex;flex-wrap:wrap;gap:6px;margin:10px 0 4px}
.chips button{border:1px solid var(--rule);background:var(--card);color:var(--ink);border-radius:999px;padding:5px 12px;font:500 13px Inter,sans-serif;cursor:pointer;display:inline-flex;gap:6px;align-items:center}
.chips button[aria-pressed=true]{border-color:var(--teal);box-shadow:inset 0 0 0 1px var(--teal)}
.dot{width:9px;height:9px;border-radius:50%;display:inline-block}
input[type=search]{width:100%;max-width:320px;padding:8px 12px;border:1px solid var(--rule);border-radius:9px;background:var(--card);color:var(--ink);font:inherit;margin:4px 0 8px}
main{padding:10px 0 50px}
.list{display:grid;gap:10px}
@media(min-width:900px){.list{grid-template-columns:1fr 1fr;align-items:start}}
details.c{background:var(--card);border:1px solid var(--rule);border-left:5px solid var(--g);border-radius:10px}
details.c.x{border-left-color:var(--x)}details.c.d{border-left-color:var(--d)}details.c.w{border-left-color:var(--w)}details.c.o{border-left-color:var(--o)}
summary{list-style:none;cursor:pointer;padding:11px 14px;display:grid;grid-template-columns:auto 1fr auto;gap:2px 10px;align-items:baseline}
summary::-webkit-details-marker{display:none}
.ma{font:600 17px 'Noto Serif',Georgia,serif}
.who{color:var(--mut);font-size:13px;text-align:right}
.kq{grid-column:1/-1;font-size:14px}
.badge{font:600 11px Inter,sans-serif;text-transform:uppercase;letter-spacing:.05em;color:var(--mut)}
.more{grid-column:1/-1;font-size:12px;color:var(--teal)}
details[open] .more{display:none}
.body{padding:0 14px 14px;font-size:14px}
.body ul{padding-left:18px;margin:6px 0}.body li{margin:3px 0}
.body img{width:100%;border:1px solid var(--rule);border-radius:8px;margin-top:8px;background:#fff}
.pct{font-size:12px;color:var(--mut)}
h2{font:600 19px Inter,sans-serif;margin:24px 0 8px}
.kpis{display:grid;grid-template-columns:repeat(auto-fit,minmax(160px,1fr));gap:10px;margin:14px 0}
.kpi{background:var(--soft);border-radius:12px;padding:12px 14px;display:grid;gap:2px}
.kpi b{font:600 28px 'Noto Serif',Georgia,serif;color:var(--teal)}.kpi.red b{color:var(--x)}.kpi.amb b{color:var(--d)}
.kpi span{font-size:13px;color:var(--mut)}
.scroll{overflow-x:auto}
table{border-collapse:collapse;width:100%;font-size:14px}
th,td{text-align:left;padding:7px 9px;border-bottom:1px solid var(--rule);vertical-align:top}
th{font-size:12px;text-transform:uppercase;letter-spacing:.04em;color:var(--mut);font-weight:600}
td.num,th.num{text-align:right;font-variant-numeric:tabular-nums}
.note{color:var(--mut);font-size:13px;max-width:80ch}
.tag{display:inline-block;font:600 11px Inter,sans-serif;padding:2px 7px;border-radius:999px;background:var(--soft);color:var(--mut)}
.tag.x{color:var(--x)}.tag.d{color:var(--d)}.tag.o{color:var(--o)}
.ol{padding-left:20px}.ol li{margin:6px 0}
.empty{color:var(--mut);padding:20px 0}"""

JS = """const C={x:"var(--x)",d:"var(--d)",w:"var(--w)",o:"var(--o)",g:"var(--g)"};
const cnt=s=>document.querySelectorAll('#list details[data-s="'+s+'"]').length;
const FL=[["all","Tất cả",document.querySelectorAll('#list details').length],["d","Đã báo / đang xử lý",cnt("d")],["w","Lưu ý nhỏ",cnt("w")],["o","Ổn",cnt("o")],["g","Guro / ngoài",cnt("g")]];
const bar=document.getElementById("bar"),chips=document.getElementById("chips"),list=document.getElementById("list"),q=document.getElementById("q"),empty=document.getElementById("empty");
bar.innerHTML=FL.slice(1).map(([k,n,v])=>`<button data-f="${k}" style="flex:${v||0.001};background:${C[k]}" aria-label="${n}: ${v}">${v}</button>`).join("");
let f="all";
function draw(){chips.innerHTML=FL.map(([k,n,v])=>`<button data-f="${k}" aria-pressed="${f===k}">${k!=="all"?`<span class="dot" style="background:${C[k]}"></span>`:""}${n} (${v})</button>`).join("");
const t=q.value.trim().toLowerCase();let n=0;
for(const d of list.children){const ok=(f==="all"||d.dataset.s===f)&&(!t||d.dataset.q.includes(t));d.hidden=!ok;if(ok)n++}
empty.hidden=n>0;try{localStorage.setItem("__KEY__",f)}catch(_){}}
function pick(k){f=k;draw();if(location.hash&&location.hash!=="#hom-nay")location.hash="hom-nay"}
chips.addEventListener("click",ev=>{const b=ev.target.closest("[data-f]");if(b)pick(b.dataset.f)});
bar.addEventListener("click",ev=>{const b=ev.target.closest("[data-f]");if(b)pick(b.dataset.f)});
q.addEventListener("input",draw);
const V=["hom-nay","ton-dong","tien-do","ai","kho-tri-thuc"];
function route(){let k=location.hash.slice(1);if(!V.includes(k))k="hom-nay";V.forEach((v,i)=>{document.getElementById("v"+(i+1)).hidden=v!==k;document.getElementById("t"+(i+1)).setAttribute("aria-current",v===k?"page":"false")});document.getElementById("ctl").hidden=k!=="hom-nay"}
addEventListener("hashchange",route);
try{const s=localStorage.getItem("__KEY__");if(s&&FL.some(x=>x[0]===s))f=s}catch(_){}
route();draw();"""

MAU = {
    "ngay": "17/12",
    "ngay_lap": "18/12 sáng",
    "tieu_de": "Check 17/12: 3 đơn xong, 1 đơn đã báo, không còn lỗi chưa báo",
    "tong_quan": "AI làm 1, nhân viên mới 1, người khác 1. Check kỹ 3 đơn: 1 ổn, 1 lưu ý nhỏ, 1 đã báo. Bấm thanh màu hoặc nút lọc để xem nhóm, bấm thẻ để xem chi tiết.",
    "the_trang_thai": "s: d = đã báo / đang xử lý, w = lưu ý nhỏ, o = ổn, g = Guro / ngoài quy trình. Mỗi thẻ: m mã đơn, g nhóm người làm, l làm, c check, k kết quả một dòng, p độ chắc, img tên ảnh trong img/, d các ý chi tiết.",
    "don": [
        {"m": "100001", "s": "d", "g": "Nhân viên mới", "l": "Tên người làm", "c": "Tên người check", "k": "Một dòng kết quả: tấm nào, file nào, lỗi gì", "p": "90%", "img": "100001", "d": ["Ý chi tiết 1: nêu tấm, file, số liệu lệch.", "Việc đã làm: nhắn ai, lúc nào."]},
        {"m": "100002", "s": "w", "g": "Người khác", "l": "Tên", "c": "Tên", "k": "Lưu ý nhỏ, không sửa dữ liệu", "p": "80%", "d": ["Chi tiết."]},
        {"m": "100003", "s": "o", "g": "AI", "l": "Nguyễn A Hùng (AI)", "c": "Tên", "k": "OK", "p": "95%", "d": ["Đã soi hình với bản vẽ khách, khớp."]},
    ],
    "tab1_sau_the": [
        {"h2": "Giá"},
        {"bang": {"cot": ["Nhóm", "Đơn", "Ghi chú"], "hang": [[{"tag": "o", "t": "Đã thêm tag"}, "100003", "CSV đủ 単価, đã thêm Đã nhập giá, đọc lại List đúng."]]}},
        {"note": "Cách kiểm: nêu đơn nào soi hình, đơn nào chỉ đối chiếu dữ liệu; điều chưa kiểm."},
    ],
    "tab2": [
        {"h2": "Đơn còn việc (mở 18/12)"},
        {"bang": {"cot": ["Đơn", "Làm / check", "Việc cần làm"], "hang": [["100001", "Tên / Tên", "Việc còn lại"]]}},
        {"note": "Đã đóng 18/12: mã đơn (lý do)."},
        {"h2": "Đơn hoàn thành chưa nhập giá (1)"},
        {"bang": {"cot": ["Nhóm", "Đơn", "Làm", "Ghi chú"], "hang": [[{"tag": "x", "t": "Chờ giá VL"}, "100004", "AI", "Tồn từ ngày nào. Kiểm lại hôm nay. Đã nhắc ai, lần mấy."]]}},
        {"note": "Rà từ ID 3300 chưa có tag Đã nhập giá: bao nhiêu đơn bỏ qua theo quy chuẩn."},
    ],
    "ton_dem": 1,
    "tab3": [
        {"kpis": [{"so": "0", "nhan": "trễ hạn cắt: chưa xong khi đã qua ngày cắt"}, {"so": "2", "nhan": "cảnh báo: cắt hôm nay, chưa có dữ liệu check", "cls": "red"}, {"so": "3", "nhan": "lưu ý: cắt hôm nay, đang check", "cls": "amb"}, {"so": "5", "nhan": "đơn cắt ngày mai"}]},
        {"h2": "Đơn xong sau giờ cắt khách yêu cầu (1)"},
        {"bang": {"cot": ["Đơn", "Làm / check", "Giờ cắt yêu cầu (VN)", "Xong lúc (VN)"], "hang": [["100003", "AI / Tên", "11:00", "13:38"]]}},
        {"h2": "Cắt hôm nay"},
        {"bang": {"cot": ["Mức", "Đơn", "Làm / check", "Trạng thái", "Ghi chú"], "hang": [[{"tag": "x", "t": "Cảnh báo"}, "100005", "Chưa giao / (chưa có)", "Chưa triển khai", "Nhận ngày nào"]]}},
        {"h2": "Kế hoạch ngày mai"},
        {"bang": {"cot": ["Đơn", "Làm / check", "Trạng thái", "Nhận"], "hang": [["100006", "Tên / Tên", "Đang check", "17/12/2026"]]}},
        {"note": "Số liệu từ List 2026.1-VN đọc lúc mấy giờ. Mã C08… là Dịch vụ CAD, bỏ."},
    ],
    "tab4": [
        {"kpis": [{"so": "1 / 3", "nhan": "đơn hoàn thành do AI làm"}, {"so": "10%", "nhan": "bản vẽ do AI (n / tổng)"}, {"so": "12%", "nhan": "bỏ Guro (n / tổng)"}, {"so": "0", "nhan": "bản vẽ khó (bóc tách) AI làm"}]},
        {"h2": "Bản vẽ theo người làm và độ khó"},
        {"bang": {"cot": ["", "Dễ (không bóc tách)", "Khó (bóc tách)", "Tổng"], "so": [1, 2, 3], "hang": [["AI làm", "1", "0", "1"], ["Nhân viên mới (Tuấn, Lộc, Giang)", "2", "0", "2"], ["Người khác", "3", "0", "3"], ["Guro", "0", "0", "0"], ["Tổng", "6", "0", "6"]]}},
        {"note": "Theo cột SỐ LƯỢNG BẢN VẼ trên List; đơn không ghi số bản vẽ tính 0."},
        {"h2": "Chất lượng đơn AI làm"},
        {"p": "n/n đơn khớp bản vẽ khách ở chỗ đã soi."},
        {"h2": "AI vẫn cần người xác nhận và hướng dẫn"},
        {"ol": ["Giao việc: ...", "Duyệt câu hỏi, chốt cách làm: ...", "Người check chỉ sửa: ...", "Phụ trách phát hiện lỗi sau nộp: ...", "Check hàng loạt: ..."]},
    ],
}


def cell(c):
    if isinstance(c, dict):
        return "<span class=\"tag %s\">%s</span>" % (E(c.get("tag", "")), E(c.get("t", "")))
    return E(str(c))


def khoi(bl):
    out = []
    for b in bl:
        if "kpis" in b:
            out.append("<div class=\"kpis\">" + "".join("<div class=\"kpi %s\"><b>%s</b><span>%s</span></div>" % (E(k.get("cls", "")), E(str(k["so"])), E(k["nhan"])) for k in b["kpis"]) + "</div>")
        elif "h2" in b:
            out.append("<h2>%s</h2>" % E(b["h2"]))
        elif "bang" in b:
            t = b["bang"]
            so = set(t.get("so", []))
            th = "".join("<th%s>%s</th>" % (" class=\"num\"" if i in so else "", E(c)) for i, c in enumerate(t["cot"]))
            tr = ""
            for h in t["hang"]:
                tr += "<tr>" + "".join("<td%s>%s</td>" % (" class=\"num\"" if i in so else "", cell(c)) for i, c in enumerate(h)) + "</tr>"
            if not t["hang"]:
                tr = "<tr><td colspan=\"%d\">Không có.</td></tr>" % len(t["cot"])
            out.append("<div class=\"scroll\"><table><tr>%s</tr>%s</table></div>" % (th, tr))
        elif "note" in b:
            out.append("<p class=\"note\">%s</p>" % E(b["note"]))
        elif "p" in b:
            out.append("<p>%s</p>" % E(b["p"]))
        elif "ol" in b:
            out.append("<ol class=\"ol\">" + "".join("<li>%s</li>" % E(x) for x in b["ol"]) + "</ol>")
    return "\n".join(out)


def the(r):
    q = " ".join(str(r.get(k, "")) for k in ("m", "l", "c", "g", "k")).lower()
    body = ""
    if r.get("d"):
        body += "<ul>" + "".join("<li>%s</li>" % E(x) for x in r["d"]) + "</ul>"
    if r.get("img"):
        body += "<img loading=\"lazy\" src=\"img/%s.jpg\" alt=\"Ảnh bằng chứng đơn %s\">" % (E(r["img"]), E(r["m"]))
    return ("<details class=\"c %s\" data-s=\"%s\" data-q=\"%s\"><summary><span class=\"ma\">%s</span><span class=\"badge\">%s</span>"
            "<span class=\"who\">%s · %s</span><span class=\"kq\">%s%s</span><span class=\"more\">Xem chi tiết ›</span></summary><div class=\"body\">%s</div></details>") % (
        E(r["s"]), E(r["s"]), E(q), E(r["m"]), E(r.get("g", "")), E(r.get("l", "–")), E(r.get("c", "–")), E(r.get("k", "")),
        (" <span class=\"pct\">· chắc %s</span>" % E(r["p"])) if r.get("p") else "", body)


def dung(d):
    ngay = d["ngay"]
    key = "bc" + re.sub(r"\D", "", ngay) + "f"
    don = d["don"]
    p = []
    p.append("<!DOCTYPE html>\n<html lang=\"vi\"><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width,initial-scale=1\">")
    p.append("<title>Báo cáo check %s</title>" % E(ngay))
    p.append("<link rel=\"preconnect\" href=\"https://fonts.googleapis.com\"><link rel=\"preconnect\" href=\"https://fonts.gstatic.com\" crossorigin>")
    p.append("<link href=\"https://fonts.googleapis.com/css2?family=Noto+Serif:wght@400;600&family=Inter:wght@400;500;600;700&display=swap\" rel=\"stylesheet\">")
    p.append("<style>%s</style></head><body>" % CSS)
    p.append("<div class=\"wrap\"><header><div class=\"eyebrow\">OFT · check đơn hoàn thành · lập %s</div><h1>%s</h1><p class=\"lead\">%s</p></header></div>" % (E(d["ngay_lap"]), E(d["tieu_de"]), E(d["tong_quan"])))
    p.append("<div class=\"tabs\"><div class=\"wrap\"><nav class=\"seg\"><a href=\"#hom-nay\" id=\"t1\">Hôm nay (%d)</a><a href=\"#ton-dong\" id=\"t2\">Tồn đọng · giá (%s)</a><a href=\"#tien-do\" id=\"t3\">Tiến độ</a><a href=\"#ai\" id=\"t4\">AI</a><a href=\"#kho-tri-thuc\" id=\"t5\">Kho tri thức</a></nav>" % (len(don), E(str(d.get("ton_dem", 0)))))
    p.append("<div id=\"ctl\"><div class=\"bar\" id=\"bar\"></div><div class=\"chips\" id=\"chips\"></div><input type=\"search\" id=\"q\" placeholder=\"Tìm mã đơn, người…\" aria-label=\"Tìm đơn\"></div></div></div>")
    p.append("<main class=\"wrap\">")
    p.append("<section id=\"v1\"><div class=\"list\" id=\"list\">" + "".join(the(r) for r in don) + "</div><p class=\"empty\" id=\"empty\" hidden>Không có đơn khớp bộ lọc.</p>" + khoi(d.get("tab1_sau_the", [])) + "</section>")
    p.append("<section id=\"v2\" hidden>" + khoi(d.get("tab2", [])) + "</section>")
    p.append("<section id=\"v3\" hidden>" + khoi(d.get("tab3", [])) + "</section>")
    p.append("<section id=\"v4\" hidden>" + khoi(d.get("tab4", [])) + "</section>")
    p.append("<section id=\"v5\" hidden>" + khoi(d.get("tab5") or [{"p": "Chưa có số liệu: chưa chạy bước đưa đơn vào kho."}]) + "</section>")
    p.append("</main><script>{\n" + JS.replace("__KEY__", key) + "\n}</script></body></html>")
    return "".join(p)


def kiem(d):
    loi = []
    for k in ("ngay", "ngay_lap", "tieu_de", "tong_quan", "don"):
        if k not in d:
            loi.append("thiếu trường " + k)
    for r in d.get("don", []):
        if r.get("s") not in ("d", "w", "o", "g"):
            loi.append("đơn %s: s phải là d / w / o / g" % r.get("m"))
        for k in ("m", "k"):
            if not r.get(k):
                loi.append("đơn %s: thiếu %s" % (r.get("m"), k))
    return loi


def tu_kiem():
    d = json.loads(json.dumps(MAU))
    assert not kiem(d), kiem(d)
    h = dung(d)
    assert h.count("<details class=") == 3 and "Hôm nay (3)" in h and "<script>" in h
    assert "<b>0</b>" in h and "Tổng" in h
    assert "chưa chạy bước đưa đơn vào kho" in h
    d["tab5"] = [{"h2": "Đơn vào kho"}]
    assert "chưa chạy bước" not in dung(d) and "Đơn vào kho" in dung(d)
    d["don"][0]["s"] = "z"
    assert kiem(d)
    print("tự kiểm OK")


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8")
    a = sys.argv[1:]
    if not a:
        raise SystemExit(__doc__)
    if a[0] == "--test":
        tu_kiem()
    elif a[0] == "--mau":
        t = Path(a[1])
        t.mkdir(parents=True, exist_ok=True)
        (t / "du_lieu.json").write_text(json.dumps(MAU, ensure_ascii=False, indent=1), encoding="utf-8")
        print("đã ghi", t / "du_lieu.json")
    else:
        t = Path(a[0])
        d = json.loads((t / "du_lieu.json").read_text(encoding="utf-8"))
        loi = kiem(d)
        if loi:
            raise SystemExit("\n".join(loi))
        (t / "index.html").write_text(dung(d), encoding="utf-8")
        print("đã ghi", t / "index.html", "(%d thẻ)" % len(d["don"]))
