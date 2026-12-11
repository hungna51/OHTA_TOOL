import argparse
import base64
import html
import io
import json
import os
import sys
from urllib.parse import quote

MAX_CAU_HOI = 3
MAX_TIEU_DE = 60
MAX_TOM_TAT = 140
MAX_VAN_BAN = 600
MAX_ANH = 2
MAX_CHI_TIET = 8
MAX_LUA_CHON = 4
MAX_HANG = 8
MAX_TRANG_PDF = 12
LOAI = ("chon", "nhieu_chon", "van_ban", "so", "bang", "danh_dau")
MUC = {"chan": ("CHẶN", "Cần trả lời mới nộp được"), "bao": ("BÁO", "Chỉ cần biết")}
TEN_LOAI = {"chon": "Chọn một", "nhieu_chon": "Chọn nhiều", "van_ban": "Xác nhận văn bản",
            "so": "Nhập giá trị", "bang": "Chọn theo từng mục", "danh_dau": "Đánh dấu trên ảnh"}


class LoiDauVao(Exception):
    pass


def _ds_trang(v):
    if v is None:
        return []
    return v if isinstance(v, list) else [v]


def kiem_tra(d, goc):
    loi = []
    if not str(d.get("don", "")).strip():
        loi.append("thiếu 'don' (mã đơn)")
    if d.get("muc") not in MUC:
        loi.append("'muc' phải là 'chan' hoặc 'bao'")
    khach = d.get("khach", [])
    if not isinstance(khach, list):
        loi.append("'khach' phải là danh sách file")
        khach = []
    ten_pdf = set()
    for k in khach:
        ten = str(k.get("ten", "")).strip()
        if not ten:
            loi.append("file khách thiếu 'ten'")
            continue
        if k.get("nguon") not in ("don", "chat"):
            loi.append("file '%s': 'nguon' phải là 'don' hoặc 'chat'" % ten)
        if k.get("nguon") == "chat" and not str(k.get("nguoi", "")).strip():
            loi.append("file '%s' trong chat cần 'nguoi' (người gửi)" % ten)
        url = str(k.get("url", "")).strip()
        if url and not url.startswith("http"):
            loi.append("file '%s': 'url' phải bắt đầu bằng http" % ten)
        loc = k.get("local")
        if loc:
            if not os.path.isfile(os.path.join(goc, loc)):
                loi.append("không thấy file '%s' (local của '%s')" % (loc, ten))
            elif loc.lower().endswith(".pdf"):
                ten_pdf.add(ten)
        elif not url:
            loi.append("file '%s' cần ít nhất 'local' hoặc 'url'" % ten)
    ch = d.get("cau_hoi")
    if not isinstance(ch, list) or not ch:
        loi.append("thiếu 'cau_hoi'")
        return loi
    if len(ch) > MAX_CAU_HOI:
        loi.append("quá %d câu hỏi (có %d), bỏ bớt hoặc tách thành tin khác" % (MAX_CAU_HOI, len(ch)))
    for i, c in enumerate(ch, 1):
        p = "câu %d: " % i
        loai = c.get("loai", "chon")
        if loai not in LOAI:
            loi.append(p + "'loai' phải là một trong %s" % ", ".join(LOAI))
            continue
        td, tt = str(c.get("tieu_de", "")).strip(), str(c.get("tom_tat", "")).strip()
        if not td:
            loi.append(p + "thiếu 'tieu_de'")
        elif len(td) > MAX_TIEU_DE:
            loi.append(p + "tiêu đề dài %d ký tự (tối đa %d)" % (len(td), MAX_TIEU_DE))
        if not tt:
            loi.append(p + "thiếu 'tom_tat'")
        elif len(tt) > MAX_TOM_TAT:
            loi.append(p + "tóm tắt dài %d ký tự (tối đa %d), đưa phần dài vào 'chi_tiet'" % (len(tt), MAX_TOM_TAT))
        if loai in ("chon", "nhieu_chon"):
            lc = c.get("lua_chon")
            if not isinstance(lc, list) or not 2 <= len(lc) <= MAX_LUA_CHON:
                loi.append(p + "cần 2 đến %d lựa chọn" % MAX_LUA_CHON)
            else:
                mas = [str(x.get("ma", "")).strip() for x in lc]
                if len(set(mas)) != len(mas) or "" in mas:
                    loi.append(p + "mã lựa chọn trống hoặc trùng")
                if any(not str(x.get("chu", "")).strip() for x in lc):
                    loi.append(p + "có lựa chọn thiếu chữ")
                if loai == "chon" and sum(1 for x in lc if x.get("de_xuat")) != 1:
                    loi.append(p + "phải có đúng 1 lựa chọn 'de_xuat': true")
                if any(x.get("bat_buoc") and not str(x.get("hoi_them", "")).strip() for x in lc):
                    loi.append(p + "'bat_buoc' cần có 'hoi_them'")
        elif loai == "van_ban":
            vb = str(c.get("van_ban", "")).strip()
            if not vb:
                loi.append(p + "thiếu 'van_ban' (đoạn cần xác nhận)")
            elif len(vb) > MAX_VAN_BAN:
                loi.append(p + "văn bản dài %d ký tự (tối đa %d)" % (len(vb), MAX_VAN_BAN))
        elif loai == "so":
            if not str(c.get("de_xuat_so", "")).strip():
                loi.append(p + "thiếu 'de_xuat_so' (giá trị đề xuất)")
        elif loai == "bang":
            hang, cot = c.get("hang"), c.get("cot")
            if not isinstance(hang, list) or not 2 <= len(hang) <= MAX_HANG:
                loi.append(p + "cần 2 đến %d dòng ở 'hang'" % MAX_HANG)
            if not isinstance(cot, list) or not 2 <= len(cot) <= MAX_LUA_CHON:
                loi.append(p + "cần 2 đến %d cột ở 'cot'" % MAX_LUA_CHON)
            if isinstance(hang, list) and isinstance(cot, list):
                macot = [str(x.get("ma", "")) for x in cot]
                for h in hang:
                    if not str(h.get("ma", "")).strip() or not str(h.get("ten", "")).strip():
                        loi.append(p + "mỗi dòng cần 'ma' và 'ten'")
                    if h.get("de_xuat") not in macot:
                        loi.append(p + "dòng %s thiếu 'de_xuat' hợp lệ (một mã trong 'cot')" % h.get("ma"))
        elif loai == "danh_dau":
            if len(c.get("anh", [])) != 1:
                loi.append(p + "dạng 'danh_dau' cần đúng 1 ảnh trong 'anh'")
        anh = c.get("anh", [])
        if len(anh) > MAX_ANH:
            loi.append(p + "quá %d ảnh" % MAX_ANH)
        for a in anh:
            if not os.path.isfile(os.path.join(goc, a)):
                loi.append(p + "không thấy ảnh '%s'" % a)
        sc = c.get("so_sanh")
        if sc is not None:
            if not isinstance(sc, dict) or len(sc.get("anh", [])) != 2:
                loi.append(p + "'so_sanh' cần đúng 2 ảnh trong 'anh'")
            else:
                for a in sc["anh"]:
                    if not os.path.isfile(os.path.join(goc, a)):
                        loi.append(p + "không thấy ảnh '%s'" % a)
        for x in c.get("xem", []):
            if x.get("file") not in ten_pdf:
                loi.append(p + "'xem' trỏ tới file '%s' không có trong 'khach' dạng PDF có 'local'" % x.get("file"))
            if not isinstance(x.get("trang", 1), int) or x.get("trang", 1) < 1:
                loi.append(p + "'xem'.'trang' phải là số nguyên dương")
        if len(c.get("chi_tiet", [])) > MAX_CHI_TIET:
            loi.append(p + "quá %d dòng chi tiết" % MAX_CHI_TIET)
    return loi


def anh_nhung(path, rong=900):
    try:
        from PIL import Image
    except ImportError:
        raise LoiDauVao("cần cài Pillow (pip install pillow) để nhúng ảnh")
    im = Image.open(path).convert("RGB")
    if im.width > rong:
        im = im.resize((rong, int(im.height * rong / im.width)))
    b = io.BytesIO()
    im.save(b, "JPEG", quality=80)
    return "data:image/jpeg;base64," + base64.b64encode(b.getvalue()).decode()


def trang_pdf(path, chon_trang):
    try:
        import fitz
        from PIL import Image
    except ImportError:
        raise LoiDauVao("cần cài PyMuPDF và Pillow (pip install pymupdf pillow) để hiển thị PDF")
    kq = []
    doc = fitz.open(path)
    n = len(doc)
    if not chon_trang and n > MAX_TRANG_PDF:
        raise LoiDauVao("PDF '%s' có %d trang, hãy chọn tối đa %d trang bằng 'trang'" % (os.path.basename(path), n, MAX_TRANG_PDF))
    for k in range(n):
        if chon_trang and (k + 1) not in chon_trang:
            continue
        pm = doc[k].get_pixmap(dpi=100)
        im = Image.frombytes("RGB", [pm.width, pm.height], pm.samples)
        if im.width > 1100:
            im = im.resize((1100, int(im.height * 1100 / im.width)))
        b = io.BytesIO()
        im.save(b, "JPEG", quality=80)
        kq.append((k + 1, "data:image/jpeg;base64," + base64.b64encode(b.getvalue()).decode()))
    doc.close()
    return kq


E = html.escape


def _ngan(ten, n=14):
    goc = ten.rsplit(".", 1)[0]
    return goc if len(goc) <= n else goc[:n] + "…"

CSS = r"""
:root{--bg:#f4f6f9;--panel:#fff;--ink:#1a2230;--mute:#5b6677;--line:#d9dfe8;--accent:#2457c5;--ok:#17803d;--bad:#c0262d;--warn:#b45309;--chip:#eef1f6;color-scheme:light}
@media (prefers-color-scheme:dark){:root{--bg:#12161d;--panel:#1b212b;--ink:#e8ecf2;--mute:#9aa6b6;--line:#2c3441;--accent:#7aa2f7;--ok:#4cc38a;--bad:#ff7b80;--warn:#f0b04a;--chip:#252d3a;color-scheme:dark}}
*{box-sizing:border-box}
body{margin:0;background:var(--bg);color:var(--ink);font:16px/1.5 system-ui,-apple-system,"Segoe UI",Roboto,Arial,sans-serif;padding-bottom:210px}
body.t2{padding-bottom:24px}
.w{max-width:760px;margin:0 auto;padding:16px}
.mau{background:var(--warn);color:#fff;text-align:center;padding:4px;font-size:13px;font-weight:600}
.top{display:flex;flex-wrap:wrap;align-items:center;gap:8px 12px;margin-bottom:4px}
h1{font-size:24px;margin:0}
.tag{padding:2px 10px;border-radius:12px;font-size:12px;font-weight:700;color:#fff}
.tag.chan{background:var(--bad)}.tag.bao{background:var(--accent)}
.sub{color:var(--mute);margin:0 0 12px;font-size:14px}
.tabs{display:flex;gap:4px;border-bottom:2px solid var(--line);margin-bottom:14px}
.tab{border:0;background:none;color:var(--mute);font:inherit;font-weight:600;padding:10px 14px;cursor:pointer;border-bottom:3px solid transparent;margin-bottom:-2px}
.tab[aria-selected="true"]{color:var(--accent);border-bottom-color:var(--accent)}
.tab:focus-visible{outline:3px solid var(--accent)}
.panel[hidden]{display:none}
.card{background:var(--panel);border:1px solid var(--line);border-radius:12px;padding:14px;margin-bottom:14px}
.card h2{font-size:18px;margin:0 0 2px}
.card .n{display:inline-block;background:var(--accent);color:#fff;border-radius:50%;width:26px;height:26px;text-align:center;line-height:26px;font-size:14px;margin-right:8px}
.kind{font-size:11px;color:var(--mute);border:1px solid var(--line);border-radius:10px;padding:0 8px;margin-left:6px;vertical-align:middle;font-weight:400}
.tt{margin:4px 0 10px}
.imgs{display:grid;grid-template-columns:repeat(auto-fit,minmax(220px,1fr));gap:8px;margin-bottom:10px}
.imgs img,.pgs img{width:100%;border:1px solid var(--line);border-radius:6px;background:#fff;cursor:zoom-in;display:block}
.sbs{display:grid;grid-template-columns:1fr 1fr;gap:10px;margin-bottom:10px}
@media (max-width:560px){.sbs{grid-template-columns:1fr}}
.sbs figure{margin:0}
.sbs img{width:100%;display:block;background:#fff;border:1px solid var(--line);border-radius:6px;cursor:zoom-in}
.sbs figcaption{font-size:13px;font-weight:600;margin-top:4px}
.kh{background:var(--panel);border:1px solid var(--line);border-radius:12px;padding:12px;margin-bottom:14px}
.kh h3{margin:0 0 4px;font-size:16px;word-break:break-all}
.kh .meta{font-size:12px;color:var(--mute);margin-bottom:8px}
.kh .badge{display:inline-block;border:1px solid var(--line);border-radius:10px;padding:0 8px;margin-right:6px;font-size:11px}
.kh a.lk{display:inline-block;border:1px solid var(--accent);color:var(--accent);border-radius:16px;padding:4px 12px;font-size:13px;text-decoration:none;margin:0 6px 8px 0}
.kh .khac{background:var(--chip);border-radius:8px;padding:10px;font-size:14px;color:var(--mute)}
.pgs h2{font-size:15px;color:var(--mute);margin:18px 0 8px}
.goto{margin:0 6px 8px 0;border:1px solid var(--accent);color:var(--accent);background:none;border-radius:16px;padding:4px 12px;font:inherit;font-size:13px;cursor:pointer}
.xem{display:flex;gap:8px;align-items:center;margin:4px 0 10px;font-size:14px;background:var(--chip);border-radius:8px;padding:8px 10px}
.xem input{width:20px;height:20px}
.card.lock .opts,.card.lock .tb,.card.lock .vbw,.card.lock .row,.card.lock .mkb{opacity:.4;pointer-events:none}
.opts{display:flex;flex-direction:column;gap:8px}
.opt{display:flex;align-items:center;gap:10px;width:100%;text-align:left;border:2px solid var(--line);background:var(--chip);color:var(--ink);border-radius:10px;padding:10px 12px;font:inherit;cursor:pointer;min-height:48px}
.opt:focus-visible,.f:focus-visible{outline:3px solid var(--accent)}
.opt .m{flex:none;width:28px;height:28px;border-radius:50%;background:var(--panel);border:2px solid var(--line);text-align:center;line-height:24px;font-weight:700}
.opt[aria-pressed="true"]{border-color:var(--accent);background:var(--panel)}
.opt[aria-pressed="true"] .m{background:var(--accent);border-color:var(--accent);color:#fff}
.opt.sq .m{border-radius:6px}
.dx{margin-left:auto;font-size:11px;font-weight:700;color:var(--ok);border:1px solid var(--ok);border-radius:10px;padding:1px 8px;white-space:nowrap}
.extra{margin:6px 0 0 10px;padding-left:10px;border-left:3px solid var(--accent)}
.extra[hidden]{display:none}
.vb{background:var(--chip);border:1px solid var(--line);border-radius:8px;padding:10px;white-space:pre-wrap;margin-bottom:8px}
label.l{display:block;font-size:13px;color:var(--mute);margin:10px 0 4px}
.f{width:100%;border:2px solid var(--line);background:var(--panel);color:var(--ink);border-radius:8px;padding:8px 10px;font:inherit}
textarea.f{min-height:64px;resize:vertical}
.tb{width:100%;border-collapse:collapse;font-size:15px}
.tb th,.tb td{border-bottom:1px solid var(--line);padding:6px 4px;text-align:left}
.tb td .opt{min-height:40px;padding:6px 8px;gap:6px;border-width:2px}
.mkw{position:relative;display:block;margin-bottom:8px}
.mkw img{width:100%;display:block;border:1px solid var(--line);border-radius:6px;background:#fff;cursor:crosshair}
.pin{position:absolute;width:26px;height:26px;margin:-13px 0 0 -13px;border-radius:50%;background:rgba(225,29,72,.85);color:#fff;font-weight:700;text-align:center;line-height:26px;border:2px solid #fff;pointer-events:none}
.row{display:flex;gap:8px;align-items:center}
.row .f{flex:1}.unit{color:var(--mute);min-width:36px}
details{margin-top:10px;font-size:14px;color:var(--mute)}
summary{cursor:pointer;color:var(--accent)}
details ul{margin:6px 0 0;padding-left:20px}
.chips{display:flex;flex-wrap:wrap;gap:6px;margin-bottom:12px;align-items:center}
.chips button{border:1px solid var(--line);background:var(--chip);color:var(--ink);border-radius:16px;padding:4px 12px;font:inherit;font-size:13px;cursor:pointer}
.chips button.goto{border-color:var(--accent);color:var(--accent);background:none}
.pgs figure{margin:0 0 14px}
.pgs figcaption{font-size:12px;color:var(--mute);margin-top:3px}
.bar{position:fixed;left:0;right:0;bottom:0;background:var(--panel);border-top:1px solid var(--line);padding:10px 16px;max-height:45vh;overflow:auto}
body.t2 .bar{display:none}
.bar .in{max-width:760px;margin:0 auto}
.bar pre{margin:0 0 8px;font:600 14px/1.45 system-ui,sans-serif;white-space:pre-wrap;word-break:break-word;max-height:30vh;overflow:auto}
.bar .acts{display:flex;flex-wrap:wrap;gap:8px 12px;align-items:center}
.bar .hint{flex:1 1 200px;font-size:12px;color:var(--mute)}
.btn{border:0;border-radius:8px;padding:10px 16px;font:inherit;font-weight:600;cursor:pointer;background:var(--accent);color:#fff;min-height:44px}
.btn:disabled{opacity:.45;cursor:not-allowed}
.btn.g{background:var(--chip);color:var(--ink);border:1px solid var(--line)}
#lb{position:fixed;inset:0;background:rgba(0,0,0,.88);display:none;align-items:center;justify-content:center;z-index:9;padding:10px;cursor:zoom-out}
#lb.on{display:flex}#lb img{max-width:100%;max-height:100%;background:#fff}
.inonly{display:none}
#pr{margin-left:auto;min-height:36px;padding:6px 14px}
@media print{
@page{margin:12mm}
*{-webkit-print-color-adjust:exact;print-color-adjust:exact}
body{background:#fff;color:#000;padding-bottom:0!important;font-size:11pt}
.bar,.tabs,.btn,.goto,.xem,#pr{display:none!important}
.panel[data-t="2"]{display:none!important}
.panel[data-t="1"]{display:block!important}
.w{max-width:none;padding:0}
.card{break-inside:avoid;border:1px solid #888}
.card.lock .opts,.card.lock .tb,.card.lock .vbw,.card.lock .row,.card.lock .mkb{opacity:1}
.imgs img,.sbs img{max-height:75mm;object-fit:contain}
.mkw img{max-height:90mm;object-fit:contain}
.f.trong,label.l:has(+ .f.trong){display:none}
.inonly{display:block;break-inside:avoid;margin-top:12px;border:2px solid #000;border-radius:8px;padding:8px 12px}
.inonly h2{font-size:14pt;margin:0 0 4px}
.inonly pre{margin:0;font:600 11pt/1.5 system-ui,sans-serif;white-space:pre-wrap}
}
"""

JS = r"""
const Q=__Q__;
const st=Q.map(q=>({sel:q.loai==='nhieu_chon'?[]:null,text:q.loai==='van_ban'?q.van_ban:'',note:'',dung:null,rows:{},marks:[],khong:false,extra:{},daXem:false}));
const out=document.getElementById('out'),msg=document.getElementById('msg'),cp=document.getElementById('cp');
const $=s=>document.querySelector(s),$$=s=>Array.from(document.querySelectorAll(s));
function chosen(i){const q=Q[i],s=st[i];if(q.loai==='chon')return s.sel?[s.sel]:[];if(q.loai==='nhieu_chon')return s.sel;return []}
function extraOk(i){const q=Q[i],s=st[i];return chosen(i).every(m=>{const o=q.opt&&q.opt[m];return !(o&&o.hoi_them&&o.bat_buoc)||(s.extra[m]||'').trim()!==''})}
function extraTxt(i){const q=Q[i],s=st[i];return chosen(i).map(m=>{const o=q.opt&&q.opt[m],t=(s.extra[m]||'').trim();return(o&&o.hoi_them&&t)?' — '+(chosen(i).length>1?m+': ':'')+t:''}).join('')}
function done(i){
  const q=Q[i],s=st[i];
  if(q.phai_xem&&!s.daXem)return false;
  if(q.loai==='chon')return !!s.sel&&extraOk(i);
  if(q.loai==='nhieu_chon')return s.sel.length>0&&extraOk(i);
  if(q.loai==='van_ban')return s.dung!==null;
  if(q.loai==='so')return s.text.trim()!=='';
  if(q.loai==='bang')return q.hang.every(h=>s.rows[h.ma]);
  return s.khong||s.marks.length>0;
}
function line(i){
  const q=Q[i],s=st[i],n=(i+1)+'. '+q.tieu_de+'\n   → ';
  const note=s.note.trim()?'\n   Bổ sung: '+s.note.trim():'';
  const op=m=>m+'. '+q.opt[m].chu;
  if(!done(i))return n+'?';
  if(q.loai==='chon')return n+op(s.sel)+extraTxt(i)+note;
  if(q.loai==='nhieu_chon')return n+s.sel.slice().sort().map(op).join('; ')+extraTxt(i)+note;
  if(q.loai==='van_ban'){
    if(s.dung||s.text.trim()===q.van_ban.trim())return n+'Đúng, dùng nguyên văn'+note;
    return n+'Sửa thành: '+s.text.trim()+note;
  }
  if(q.loai==='so')return n+s.text.trim()+(q.don_vi?' '+q.don_vi:'')+note;
  if(q.loai==='bang')return (i+1)+'. '+q.tieu_de+q.hang.map(h=>'\n   - '+h.ten+' → '+q.cot.find(c=>c.ma===s.rows[h.ma]).chu).join('')+note;
  if(s.khong&&!s.marks.length)return n+'Không thấy lỗi'+note;
  return n+s.marks.map((m,k)=>'dấu '+(k+1)+' (x '+m.x+'%, y '+m.y+'%)'+(m.note.trim()?': '+m.note.trim():'')).join('; ')+note;
}
function mkList(i){
  const box=document.getElementById('mkl'+i);if(!box)return;box.replaceChildren();
  st[i].marks.forEach((m,k)=>{
    const r=document.createElement('div');r.className='row';
    const l=document.createElement('span');l.className='unit';l.textContent=(k+1)+'.';
    const t=document.createElement('input');t.className='f';t.placeholder='Ghi chú cho dấu '+(k+1)+' (không bắt buộc)';t.value=m.note;
    t.oninput=()=>{m.note=t.value;render()};r.append(l,t);box.append(r);
  });
  const w=document.getElementById('mkw'+i);
  w.querySelectorAll('.pin').forEach(p=>p.remove());
  st[i].marks.forEach((m,k)=>{const p=document.createElement('span');p.className='pin';p.textContent=k+1;p.style.left=m.x+'%';p.style.top=m.y+'%';w.append(p)});
}
function render(){
  $$('.opt').forEach(b=>{
    if(b.classList.contains('kz'))return;
    const i=+b.dataset.q,m=b.dataset.m,s=st[i],q=Q[i];let on=false;
    if(q.loai==='chon')on=s.sel===m;
    else if(q.loai==='nhieu_chon')on=s.sel.indexOf(m)>=0;
    else if(q.loai==='van_ban')on=(m==='dung')?s.dung===true:s.dung===false;
    else if(q.loai==='bang')on=s.rows[b.dataset.r]===m;
    b.setAttribute('aria-pressed',String(on));
  });
  $$('.kz').forEach(b=>b.setAttribute('aria-pressed',String(st[+b.dataset.q].khong)));
  $$('.extra').forEach(e=>{const i=+e.dataset.q;e.hidden=chosen(i).indexOf(e.dataset.m)<0});
  $$('.card').forEach(c=>{const i=+c.dataset.q;c.classList.toggle('lock',!!Q[i].phai_xem&&!st[i].daXem)});
  out.textContent='Đơn __DON__\n'+Q.map((_,i)=>line(i)).join('\n');
  const kq=$('#kq');if(kq)kq.textContent=out.textContent;
  const left=Q.filter((_,i)=>!done(i)).length;
  cp.disabled=left>0;
  msg.textContent=left>0?('Còn '+left+' câu chưa trả lời. Trả lời đủ mới sao chép được.'):'__KHONG__';
}
$$('.opt').forEach(b=>b.onclick=()=>{
  if(b.classList.contains('kz'))return;
  const i=+b.dataset.q,m=b.dataset.m,s=st[i],q=Q[i];
  if(q.loai==='chon')s.sel=m;
  else if(q.loai==='nhieu_chon'){const k=s.sel.indexOf(m);if(k>=0)s.sel.splice(k,1);else s.sel.push(m)}
  else if(q.loai==='bang')s.rows[b.dataset.r]=m;
  else{s.dung=(m==='dung');if(s.dung){s.text=q.van_ban;const t=document.getElementById('t'+i);if(t)t.value=q.van_ban}}
  render();
});
$$('textarea.vbt,input.num').forEach(t=>t.oninput=()=>{const i=+t.dataset.q;st[i].text=t.value;if(Q[i].loai==='van_ban')st[i].dung=(t.value.trim()===Q[i].van_ban.trim());render()});
$$('textarea.note').forEach(t=>t.oninput=()=>{st[+t.dataset.q].note=t.value;render()});
$$('textarea.ex').forEach(t=>t.oninput=()=>{st[+t.dataset.q].extra[t.dataset.m]=t.value;render()});
$$('input.dxem').forEach(c=>c.onchange=()=>{st[+c.dataset.q].daXem=c.checked;render()});
$$('img.mk').forEach(im=>im.onclick=e=>{
  const i=+im.dataset.q,r=im.getBoundingClientRect();
  const x=Math.round(1000*(e.clientX-r.left)/r.width)/10,y=Math.round(1000*(e.clientY-r.top)/r.height)/10;
  st[i].marks.push({x:x,y:y,note:''});st[i].khong=false;mkList(i);render();
});
$$('.kz').forEach(b=>b.onclick=()=>{const i=+b.dataset.q;st[i].khong=!st[i].khong;if(st[i].khong){st[i].marks=[];mkList(i)}render()});
$$('.undo').forEach(b=>b.onclick=()=>{const i=+b.dataset.q;st[i].marks.pop();mkList(i);render()});
$$('.dl').forEach(b=>b.onclick=()=>{
  const i=+b.dataset.q,im=document.querySelector('img.mk[data-q="'+i+'"]');
  const c=document.createElement('canvas');c.width=im.naturalWidth;c.height=im.naturalHeight;
  const g=c.getContext('2d');g.drawImage(im,0,0);
  st[i].marks.forEach((m,k)=>{const x=m.x/100*c.width,y=m.y/100*c.height,r=Math.max(14,c.width/60);
    g.lineWidth=Math.max(3,c.width/300);g.strokeStyle='#e11d48';g.beginPath();g.arc(x,y,r,0,7);g.stroke();
    g.fillStyle='#e11d48';g.font='bold '+Math.round(r*1.1)+'px sans-serif';g.textAlign='center';g.textBaseline='middle';g.fillText(String(k+1),x,y)});
  const a=document.createElement('a');a.href=c.toDataURL('image/png');a.download='don___DON__-cau'+(i+1)+'-danh-dau.png';a.click();
});
$('#dx').onclick=()=>{
  Q.forEach((q,i)=>{const s=st[i];
    if(q.loai==='chon')s.sel=q.dx[0];
    else if(q.loai==='nhieu_chon')s.sel=q.dx.slice();
    else if(q.loai==='van_ban'){s.dung=true;s.text=q.van_ban;const t=document.getElementById('t'+i);if(t)t.value=q.van_ban}
    else if(q.loai==='so'){s.text=q.de_xuat_so;const t=document.getElementById('t'+i);if(t)t.value=q.de_xuat_so}
    else if(q.loai==='bang'){q.hang.forEach(h=>{s.rows[h.ma]=h.de_xuat})}});
  render();
};
cp.onclick=async()=>{
  const t=out.textContent;
  try{await navigator.clipboard.writeText(t);msg.textContent='Đã sao chép. Dán vào chuỗi Teams.'}
  catch(e){const a=document.createElement('textarea');a.value=t;a.style.position='fixed';a.style.opacity='0';document.body.append(a);a.select();
    const ok=document.execCommand('copy');a.remove();
    if(ok){msg.textContent='Đã sao chép. Dán vào chuỗi Teams.';return}
    const r=document.createRange();r.selectNodeContents(out);const s=getSelection();s.removeAllRanges();s.addRange(r);msg.textContent='Chưa sao chép được. Hãy chép đoạn đang tô sáng.'}
};
function chuanBiIn(){
  $$('details').forEach(d=>{d.dataset.o=d.open?'1':'';d.open=true});
  $$('textarea.note').forEach(t=>t.classList.toggle('trong',!t.value.trim()));
}
function sauIn(){$$('details').forEach(d=>{d.open=d.dataset.o==='1'})}
window.addEventListener('beforeprint',chuanBiIn);
window.addEventListener('afterprint',sauIn);
$('#pr').onclick=()=>{tab(1);window.print()};
function tab(n,an){
  $$('.tab').forEach(t=>t.setAttribute('aria-selected',String(t.dataset.t===String(n))));
  $$('.panel').forEach(p=>p.hidden=(p.dataset.t!==String(n)));
  document.body.classList.toggle('t2',n===2);
  if(an){const e=document.getElementById(an);if(e)e.scrollIntoView({behavior:'smooth'})}else window.scrollTo(0,0);
}
$$('.tab').forEach(t=>t.onclick=()=>tab(+t.dataset.t));
$$('.goto:not(.back)').forEach(b=>b.onclick=()=>tab(2,b.dataset.a));
$$('.back').forEach(b=>b.onclick=()=>tab(1));
$$('.chips button[data-a]').forEach(b=>b.onclick=()=>{const e=document.getElementById(b.dataset.a);if(e)e.scrollIntoView({behavior:'smooth'})});
$$('.imgs img,.pgs img,.sbs img').forEach(i=>i.onclick=()=>{const l=document.getElementById('lb');l.querySelector('img').src=i.src;l.classList.add('on')});
$('#lb').onclick=()=>$('#lb').classList.remove('on');
document.addEventListener('keydown',e=>{if(e.key==='Escape')$('#lb').classList.remove('on')});
render();
"""


def _opts(i, c, tick):
    kq, extra = [], []
    for x in c["lua_chon"]:
        ma = E(str(x["ma"]))
        kq.append(
            '<button class="opt%s" type="button" data-q="%d" data-m="%s" aria-pressed="false">'
            '<span class="m">%s</span><span>%s</span>%s</button>'
            % (" sq" if tick else "", i, ma, ma, E(x["chu"]),
               '<span class="dx">Đề xuất</span>' if x.get("de_xuat") else "")
        )
        if x.get("hoi_them"):
            extra.append(
                '<div class="extra" data-q="%d" data-m="%s" hidden><label class="l" for="e%d_%s">%s%s</label>'
                '<textarea class="f ex" id="e%d_%s" data-q="%d" data-m="%s"></textarea></div>'
                % (i, ma, i, ma, E(x["hoi_them"]), " (bắt buộc)" if x.get("bat_buoc") else " (không bắt buộc)", i, ma, i, ma)
            )
    return '<div class="opts">%s</div>%s' % ("".join(kq), "".join(extra))


def sinh_html(d, goc):
    ten, mo_ta = MUC[d["muc"]]
    khach = d.get("khach", [])
    ma_file = {k["ten"]: "f%d" % n for n, k in enumerate(khach)}
    phan, q_js = [], []
    for i, c in enumerate(d["cau_hoi"]):
        loai = c.get("loai", "chon")
        imgs = "".join(
            '<img src="%s" alt="%s">' % (anh_nhung(os.path.join(goc, a)), E(os.path.basename(a)))
            for a in c.get("anh", [])
        )
        q = {"loai": loai, "phai_xem": bool(c.get("phai_xem")), "tieu_de": c["tieu_de"]}
        if loai in ("chon", "nhieu_chon"):
            q["dx"] = [str(x["ma"]) for x in c["lua_chon"] if x.get("de_xuat")]
            q["opt"] = {str(x["ma"]): {"chu": x["chu"], "hoi_them": x.get("hoi_them", ""), "bat_buoc": bool(x.get("bat_buoc"))}
                        for x in c["lua_chon"]}
            nd = _opts(i, c, loai == "nhieu_chon")
        elif loai == "van_ban":
            q["van_ban"] = c["van_ban"]
            nd = (
                '<div class="vb">%s</div><div class="opts">'
                '<button class="opt" type="button" data-q="%d" data-m="dung" aria-pressed="false"><span class="m">✓</span><span>Đúng, dùng nguyên văn</span><span class="dx">Đề xuất</span></button>'
                '<button class="opt" type="button" data-q="%d" data-m="sua" aria-pressed="false"><span class="m">✎</span><span>Cần sửa (sửa trực tiếp ở ô dưới)</span></button></div>'
                '<div class="vbw"><label class="l" for="t%d">Nội dung (sửa được)</label><textarea class="f vbt" id="t%d" data-q="%d">%s</textarea></div>'
                % (E(c["van_ban"]), i, i, i, i, i, E(c["van_ban"]))
            )
        elif loai == "bang":
            q["hang"] = [{"ma": str(h["ma"]), "ten": h["ten"], "de_xuat": str(h["de_xuat"])} for h in c["hang"]]
            q["cot"] = [{"ma": str(x["ma"]), "chu": x["chu"]} for x in c["cot"]]
            th = "".join("<th>%s</th>" % E(x["chu"]) for x in c["cot"])
            tr = ""
            for h in c["hang"]:
                cells = "".join(
                    '<td><button class="opt" type="button" data-q="%d" data-r="%s" data-m="%s" aria-pressed="false"><span class="m">%s</span></button></td>'
                    % (i, E(str(h["ma"])), E(str(x["ma"])), "✓" if str(x["ma"]) == str(h["de_xuat"]) else "")
                    for x in c["cot"])
                tr += '<tr><th scope="row">%s</th>%s</tr>' % (E(h["ten"]), cells)
            nd = ('<table class="tb"><thead><tr><th></th>%s</tr></thead><tbody>%s</tbody></table>'
                  '<p class="tt" style="font-size:12px;color:var(--mute)">Dấu ✓ là ô đề xuất.</p>' % (th, tr))
        elif loai == "danh_dau":
            nd = (
                '<div class="mkb"><p class="tt" style="color:var(--mute)">Bấm lên ảnh tại vị trí nghi lỗi. Mỗi lần bấm thêm một dấu đánh số.</p>'
                '<div class="mkw" id="mkw%d"><img class="mk" data-q="%d" src="%s" alt="Ảnh để đánh dấu"></div>'
                '<div id="mkl%d"></div><div style="display:flex;gap:8px;flex-wrap:wrap;margin:6px 0">'
                '<button class="btn g undo" type="button" data-q="%d">Xoá dấu cuối</button>'
                '<button class="btn g kz opt" style="width:auto;min-height:44px" type="button" data-q="%d" aria-pressed="false">Không thấy lỗi</button>'
                '<button class="btn g dl" type="button" data-q="%d">Tải ảnh đã đánh dấu</button></div></div>'
                % (i, i, anh_nhung(os.path.join(goc, c["anh"][0]), 1000), i, i, i, i)
            )
            imgs = ""
        else:
            q["de_xuat_so"] = str(c["de_xuat_so"])
            q["don_vi"] = c.get("don_vi", "")
            nd = (
                '<label class="l" for="t%d">%s</label><div class="row"><input class="f num" id="t%d" data-q="%d" inputmode="decimal" value="" placeholder="Đề xuất: %s"><span class="unit">%s</span></div>'
                % (i, E(c.get("nhan", "Giá trị")), i, i, E(str(c["de_xuat_so"])), E(c.get("don_vi", "")))
            )
        sc = c.get("so_sanh")
        if sc:
            nhan = sc.get("nhan", ["Ảnh 1", "Ảnh 2"])
            a1, a2 = (anh_nhung(os.path.join(goc, a), 1000) for a in sc["anh"])
            imgs = ('<div class="sbs"><figure><img src="%s" alt="%s"><figcaption>%s</figcaption></figure>'
                    '<figure><img src="%s" alt="%s"><figcaption>%s</figcaption></figure></div>'
                    % (a1, E(nhan[0]), E(nhan[0]), a2, E(nhan[1]), E(nhan[1])))
        goto = "".join(
            '<button class="goto" type="button" data-a="%sp%d">%s</button>'
            % (ma_file[x["file"]], x.get("trang", 1), E(x.get("nhan") or "Xem %s, trang %d" % (x["file"], x.get("trang", 1))))
            for x in c.get("xem", []))
        xem = ('<label class="xem"><input class="dxem" type="checkbox" data-q="%d"> Tôi đã xem ảnh và bản vẽ của câu này</label>' % i
               if c.get("phai_xem") else "")
        ghi = ""
        if c.get("ghi_chu", True):
            ghi = ('<label class="l" for="n%d">Bổ sung thông tin (không bắt buộc)</label>'
                   '<textarea class="f note" id="n%d" data-q="%d" placeholder="Nếu có điều cần nói thêm"></textarea>') % (i, i, i)
        ct = ""
        if c.get("chi_tiet"):
            ct = "<details><summary>Chi tiết</summary><ul>%s</ul></details>" % "".join(
                "<li>%s</li>" % E(t) for t in c["chi_tiet"])
        phan.append(
            '<section class="card" data-q="%d"><h2><span class="n">%d</span>%s<span class="kind">%s</span></h2><p class="tt">%s</p>%s%s%s%s%s%s</section>'
            % (i, i + 1, E(c["tieu_de"]), TEN_LOAI[loai], E(c["tom_tat"]),
               ('<div class="imgs">%s</div>' % imgs) if (imgs and not sc) else imgs, goto, xem, nd, ghi, ct)
        )
        q_js.append(q)
    sub = [mo_ta]
    if d.get("han"):
        sub.append("hạn %s" % d["han"])
    if d.get("gui_cho"):
        sub.append("gửi cho " + ", ".join(d["gui_cho"]))
    khong = d.get("neu_khong_tra_loi") or "Điền xong bấm Sao chép, dán vào chuỗi Teams."
    js = (JS.replace("__Q__", json.dumps(q_js, ensure_ascii=False).replace("</", "<\\/"))
          .replace("__DON__", str(d["don"]).replace("'", "")).replace("__KHONG__", khong.replace("'", "’")))
    tabs = panel2 = ""
    if khach:
        tabs = ('<div class="tabs" role="tablist">'
                '<button class="tab" role="tab" data-t="1" aria-selected="true">Câu hỏi</button>'
                '<button class="tab" role="tab" data-t="2" aria-selected="false">Dữ liệu của khách</button></div>')
        chips, khoi = [], {"don": [], "chat": []}
        for n, k in enumerate(khach):
            key = "f%d" % n
            loc = k.get("local")
            duoi = (loc or k["ten"]).lower()
            body = ""
            if loc and duoi.endswith(".pdf"):
                ct = k.get("trang", [])
                pg = trang_pdf(os.path.join(goc, loc), ct)
                body = "".join('<figure id="%sp%d"><img src="%s" alt="Trang %d"><figcaption>Trang %d</figcaption></figure>'
                               % (key, t, u, t, t) for t, u in pg)
                for t, _ in pg:
                    chips.append('<button type="button" data-a="%sp%d">%s tr.%d</button>' % (key, t, E(_ngan(k["ten"])), t))
            elif loc and duoi.endswith((".jpg", ".jpeg", ".png")):
                body = '<div class="imgs" id="%sp1"><img src="%s" alt="%s"></div>' % (key, anh_nhung(os.path.join(goc, loc), 1100), E(k["ten"]))
            else:
                body = ('<div class="khac" id="%sp1">File này mở bằng phần mềm khác (ví dụ CAD), không xem được trên trang. '
                        'Tải về từ Teams bằng nút phía trên.</div>' % key)
            meta = '<span class="badge">%s</span>%s' % (
                "Trong thư mục đơn" if k["nguon"] == "don" else "Mới trong chat",
                E(" · ".join(x for x in (str(k.get("nguoi", "")), str(k.get("luc", ""))) if x)))
            link = ('<a class="lk" href="%s" target="_blank" rel="noopener">Mở trên Teams</a>'
                    % E(quote(k["url"], safe=":/?&=#%@+,;~"), quote=True) if k.get("url") else "")
            khoi[k["nguon"]].append('<section class="kh"><h3>%s</h3><div class="meta">%s</div>%s%s</section>'
                                    % (E(k["ten"]), meta, link, body))
        nhom = ""
        if khoi["don"]:
            nhom += "<h2>Trong thư mục đơn</h2>" + "".join(khoi["don"])
        if khoi["chat"]:
            nhom += "<h2>Mới trong chat</h2>" + "".join(khoi["chat"])
        panel2 = ('<div class="panel" data-t="2" hidden><div class="chips"><button class="goto back" type="button">← Về câu hỏi</button>%s</div>'
                  '<div class="pgs">%s</div></div>' % ("".join(chips), nhom))
    return (
        '<!DOCTYPE html><html lang="vi"><head><meta charset="utf-8">'
        '<meta name="viewport" content="width=device-width, initial-scale=1">'
        "<title>Đơn %s cần xác nhận</title><style>%s</style></head><body>"
        "%s<div class=\"w\"><div class=\"top\"><h1>Đơn %s</h1><span class=\"tag %s\">%s</span><button class=\"btn g\" id=\"pr\" type=\"button\" title=\"In PDF chỉ gồm trang câu hỏi\">In PDF</button></div>"
        "<p class=\"sub\">%d câu hỏi · %s</p>%s"
        '<div class="panel" data-t="1">%s<div class="inonly"><h2>Câu trả lời</h2><pre id="kq"></pre></div></div>%s</div>'
        '<div class="bar"><div class="in"><pre id="out" aria-live="polite"></pre><div class="acts">'
        '<button class="btn" id="cp" type="button">Sao chép câu trả lời</button>'
        '<button class="btn g" id="dx" type="button">Điền hết theo đề xuất</button>'
        '<div class="hint"><span id="msg"></span></div></div></div></div>'
        '<div id="lb" role="dialog" aria-label="Ảnh phóng to"><img alt=""></div><script>%s</script></body></html>'
        % (E(str(d["don"])), CSS,
           '<div class="mau">BẢN MẪU, chưa gửi cho ai</div>' if d.get("mau") else "",
           E(str(d["don"])), d["muc"], ten, len(d["cau_hoi"]), E(" · ".join(sub)), tabs, "".join(phan), panel2, js)
    )


def chay(duong_dan, out=None):
    goc = os.path.dirname(os.path.abspath(duong_dan))
    with open(duong_dan, encoding="utf-8") as f:
        d = json.load(f)
    loi = kiem_tra(d, goc)
    if loi:
        raise LoiDauVao("\n".join("- " + x for x in loi))
    out = out or os.path.join(goc, "%s-hoi.html" % d["don"])
    with open(out, "w", encoding="utf-8") as f:
        f.write(sinh_html(d, goc))
    return out


def _cu_phap_js(h):
    import re
    import shutil
    import subprocess
    import tempfile
    node = shutil.which("node")
    if not node:
        return
    js = re.search(r"<script>(.*)</script>", h, re.S).group(1)
    with tempfile.NamedTemporaryFile("w", suffix=".js", delete=False, encoding="utf-8") as f:
        f.write(js)
    try:
        r = subprocess.run([node, "--check", f.name], capture_output=True, encoding="utf-8")
        assert r.returncode == 0, "Lỗi cú pháp JS trong file HTML: " + r.stderr[:300]
    finally:
        os.remove(f.name)


def tu_kiem():
    import tempfile

    def mk(**k):
        c = {"tieu_de": "t", "tom_tat": "s", "anh": [],
             "lua_chon": [{"ma": "A", "chu": "a", "de_xuat": True}, {"ma": "B", "chu": "b"}]}
        c.update(k)
        return {"don": "1", "muc": "chan", "cau_hoi": [c]}
    base = mk()
    assert kiem_tra(base, ".") == []
    x = mk(); x["cau_hoi"] *= 4
    assert any("quá 3" in m for m in kiem_tra(x, "."))
    x = mk(); x["cau_hoi"][0]["lua_chon"][1]["de_xuat"] = True
    assert any("đúng 1" in m for m in kiem_tra(x, "."))
    assert any("tóm tắt dài" in m for m in kiem_tra(mk(tom_tat="x" * 200), "."))
    assert any("không thấy ảnh" in m for m in kiem_tra(mk(anh=["khong_co.jpg"]), "."))
    x = mk(); x["muc"] = "sai"
    assert any("'muc'" in m for m in kiem_tra(x, "."))
    assert any("'loai'" in m for m in kiem_tra(mk(loai="la"), "."))
    assert any("'van_ban'" in m for m in kiem_tra(mk(loai="van_ban"), "."))
    assert kiem_tra(mk(loai="van_ban", van_ban="abc"), ".") == []
    assert any("'de_xuat_so'" in m for m in kiem_tra(mk(loai="so"), "."))
    assert kiem_tra(mk(loai="so", de_xuat_so="669.3", don_vi="mm"), ".") == []
    assert kiem_tra(mk(loai="nhieu_chon"), ".") == []
    hang = [{"ma": "-2", "ten": "Tấm -2", "de_xuat": "giu"}, {"ma": "-5", "ten": "Tấm -5", "de_xuat": "bo"}]
    cot = [{"ma": "giu", "chu": "Giữ"}, {"ma": "bo", "chu": "Bỏ"}]
    assert kiem_tra(mk(loai="bang", hang=hang, cot=cot), ".") == []
    assert any("'hang'" in m for m in kiem_tra(mk(loai="bang", hang=hang[:1], cot=cot), "."))
    hang2 = [dict(hang[0], de_xuat="khac"), hang[1]]
    assert any("de_xuat" in m for m in kiem_tra(mk(loai="bang", hang=hang2, cot=cot), "."))
    assert any("đúng 1 ảnh" in m for m in kiem_tra(mk(loai="danh_dau"), "."))
    assert any("'so_sanh'" in m for m in kiem_tra(mk(so_sanh={"anh": ["a.jpg"]}), "."))
    assert any("'xem'" in m for m in kiem_tra(mk(xem=[{"file": "x.pdf", "trang": 1}]), "."))
    assert any("không thấy file" in m for m in kiem_tra(dict(base, khach=[{"ten": "a.pdf", "nguon": "don", "local": "khong.pdf"}]), "."))
    assert any("'nguon'" in m for m in kiem_tra(dict(base, khach=[{"ten": "a.pdf", "nguon": "x", "url": "https://t"}]), "."))
    assert any("cần 'nguoi'" in m or "'nguoi'" in m for m in kiem_tra(dict(base, khach=[{"ten": "a", "nguon": "chat", "url": "https://t"}]), "."))
    assert any("'local' hoặc 'url'" in m for m in kiem_tra(dict(base, khach=[{"ten": "a", "nguon": "don"}]), "."))
    x = mk(); x["cau_hoi"][0]["lua_chon"][1]["bat_buoc"] = True
    assert any("'bat_buoc'" in m for m in kiem_tra(x, "."))
    with tempfile.TemporaryDirectory() as tmp:
        from PIL import Image
        import fitz
        Image.new("RGB", (40, 30), "white").save(os.path.join(tmp, "a.jpg"))
        doc = fitz.open(); doc.new_page(); doc.save(os.path.join(tmp, "k.pdf")); doc.close()
        nhanh = [{"ma": "A", "chu": "a", "de_xuat": True}, {"ma": "B", "chu": "b", "hoi_them": "Vì sao?", "bat_buoc": True}]
        khach = [{"ten": "k.pdf", "nguon": "don", "local": "k.pdf", "url": "https://kohtavn.sharepoint.com/k.pdf"},
                 {"ten": "a.jpg", "nguon": "chat", "nguoi": "Nguyễn A", "luc": "02/12 08:59", "local": "a.jpg"},
                 {"ten": "m.dxf", "nguon": "chat", "nguoi": "Nguyễn A", "url": "https://kohtavn.sharepoint.com/m.dxf"}]
        tat_ca = [mk(), mk(lua_chon=nhanh, phai_xem=True), mk(loai="nhieu_chon"), mk(loai="van_ban", van_ban="a\nb"),
                  mk(loai="so", de_xuat_so="1", don_vi="mm"), mk(loai="bang", hang=hang, cot=cot),
                  mk(loai="danh_dau", anh=["a.jpg"]),
                  mk(so_sanh={"anh": ["a.jpg", "a.jpg"], "nhan": ["x", "y"]}, xem=[{"file": "k.pdf", "trang": 1, "nhan": "Xem"}])]
        for dd in tat_ca:
            dd["khach"] = khach
            assert kiem_tra(dd, tmp) == [], kiem_tra(dd, tmp)
            h = sinh_html(dd, tmp)
            assert h.startswith("<!DOCTYPE html>") and "Đơn 1" in h and '<div class="panel" data-t="2"' in h and 'id="pr"' in h
            _cu_phap_js(h)
        dd = dict(tat_ca[0]); del dd["khach"]
        assert '<div class="panel" data-t="2"' not in sinh_html(dd, tmp)
    print("Tự kiểm: đạt")


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8")
    sys.stderr.reconfigure(encoding="utf-8")
    ap = argparse.ArgumentParser()
    ap.add_argument("json", nargs="?")
    ap.add_argument("--out")
    ap.add_argument("--test", action="store_true")
    a = ap.parse_args()
    try:
        if a.test:
            tu_kiem()
        elif a.json:
            print("Đã tạo:", chay(a.json, a.out))
        else:
            ap.print_help()
    except LoiDauVao as e:
        print("Lỗi dữ liệu đầu vào:\n" + str(e), file=sys.stderr)
        sys.exit(1)
