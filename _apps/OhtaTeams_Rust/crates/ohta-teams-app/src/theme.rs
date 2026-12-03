pub const APP_CSS: &str = r#"
* { box-sizing: border-box; font-family: 'Segoe UI', 'Meiryo UI', 'Yu Gothic UI', sans-serif; }
body { margin: 0; background: #F4F6F9; color: #102A43; font-size: 12.5px; }
.shell { display: flex; flex-direction: column; height: 100vh; overflow: hidden; }
.header { display: flex; justify-content: space-between; align-items: center; background: #3F46B5; color: #FFF; padding: 8px 14px; flex-shrink: 0; gap: 10px; }
.hd-left, .hd-right { display: flex; align-items: center; gap: 8px; flex-wrap: wrap; }
.logo { width: 30px; height: 30px; border-radius: 6px; background: #FFF; color: #3F46B5; font-weight: 700; font-size: 12px; display: flex; align-items: center; justify-content: center; }
.hd-title { font-size: 14px; font-weight: 600; }
.btn-hd { display: inline-flex; align-items: center; gap: 6px; background: rgba(255,255,255,0.16); color: #FFF; border: 1px solid rgba(255,255,255,0.25); border-radius: 6px; padding: 5px 10px; cursor: pointer; font-size: 11.5px; }
.btn-hd:hover { background: rgba(255,255,255,0.28); }
.user-pill { display: inline-flex; align-items: center; gap: 5px; background: rgba(255,255,255,0.14); border-radius: 14px; padding: 4px 10px; font-size: 11.5px; }
.content { flex: 1; display: flex; flex-direction: column; overflow: hidden; padding: 10px 12px; gap: 8px; }
.scroll-page { flex: 1; overflow: auto; }
.card { background: #FFF; border: 1px solid #D9E2EC; border-radius: 8px; padding: 12px 14px; }
.btn { display: inline-flex; align-items: center; gap: 6px; background: #3F46B5; color: #FFF; border: 1px solid #3F46B5; border-radius: 6px; padding: 6px 12px; font-size: 12px; font-weight: 500; cursor: pointer; }
.btn:hover { opacity: 0.92; }
.btn:disabled { opacity: 0.45; cursor: default; }
.btn-sec { background: #FFF; color: #102A43; border: 1px solid #CBD2D9; }
.btn-sec:hover { background: #F0F4F8; border-color: #9FB3C8; opacity: 1; }
.btn-sm { padding: 4px 9px; font-size: 11.5px; }
.toolbar { display: flex; flex-direction: column; gap: 8px; flex-shrink: 0; }
.filter-row { display: flex; justify-content: space-between; align-items: center; gap: 8px; flex-wrap: wrap; }
.filter-left, .filter-right { display: flex; align-items: center; gap: 8px; flex-wrap: wrap; }
.search-box { display: inline-flex; align-items: center; gap: 6px; background: #FFF; border: 1px solid #CBD2D9; border-radius: 6px; padding: 3px 8px; }
.search-box input { border: none; outline: none; width: 205px; font-size: 12px; background: transparent; color: #102A43; }
.select-ui, .input-ui { border: 1px solid #CBD2D9; border-radius: 6px; padding: 4px 8px; font-size: 12px; background: #FFF; color: #102A43; }
.chk { display: inline-flex; align-items: center; gap: 5px; font-size: 12px; cursor: pointer; user-select: none; }
.chips { display: flex; flex-wrap: wrap; gap: 6px; }
.chip { display: inline-flex; align-items: center; gap: 6px; border-radius: 14px; padding: 3px 9px; font-size: 11.5px; cursor: pointer; border: 1px solid; user-select: none; }
.chip.active { font-weight: 600; border-width: 1.5px; }
.chip-cnt { border-radius: 9px; padding: 0 6px; font-size: 10.5px; font-weight: 600; background: rgba(0,0,0,0.09); }
.bulk-bar { background: #EEF2FF; border: 1px solid #A5B4FC; border-radius: 7px; padding: 8px 12px; display: flex; align-items: center; gap: 8px; flex-wrap: wrap; flex-shrink: 0; }
.table-wrap { flex: 1; background: #FFF; border: 1px solid #D9E2EC; border-radius: 8px; overflow: auto; }
table.don-tbl { border-collapse: collapse; width: max-content; min-width: 100%; }
table.don-tbl thead th { position: sticky; top: 0; z-index: 3; background: #F1F5F9; border-bottom: 1px solid #CBD2D9; text-align: left; font-size: 10.5px; font-weight: 600; color: #52606D; text-transform: uppercase; padding: 8px 8px; white-space: nowrap; cursor: grab; user-select: none; }
table.don-tbl tbody tr.grp-row td { background: #F8FAFC; padding: 6px 10px; font-weight: 600; font-size: 11.5px; border-bottom: 1px solid #E2E8F0; cursor: pointer; }
table.don-tbl tbody tr.don-row { border-bottom: 1px solid #E2E8F0; cursor: pointer; }
table.don-tbl tbody tr.don-row:hover { filter: brightness(0.97); }
table.don-tbl td { padding: 6px 8px; vertical-align: middle; font-size: 11.5px; max-width: 220px; }
.pill { display: inline-flex; align-items: center; gap: 5px; border-radius: 10px; padding: 2px 7px; font-size: 11px; font-weight: 500; margin: 1px 4px 1px 0; white-space: nowrap; }
.pill-person { background: #FFF; border: 1px solid #D9E2EC; border-radius: 5px; color: #102A43; }
.dot-sm { width: 6px; height: 6px; border-radius: 50%; flex-shrink: 0; }
.detail-root { flex: 1; display: flex; flex-direction: column; gap: 8px; overflow: hidden; }
.detail-top { background: #FFF; border: 1px solid #D9E2EC; border-radius: 8px; padding: 8px 12px; display: flex; justify-content: space-between; align-items: center; gap: 10px; flex-wrap: wrap; flex-shrink: 0; }
.detail-split { flex: 1; display: flex; gap: 0; overflow: hidden; min-height: 0; }
.tach-doc { width: 10px; flex-shrink: 0; cursor: col-resize; position: relative; }
.tach-doc::after { content: ""; position: absolute; top: 40%; bottom: 40%; left: 4px; width: 2px; border-radius: 2px; background: #CBD2D9; }
.tach-doc:hover::after { top: 0; bottom: 0; background: #3F46B5; }
.detail-left { overflow: auto; display: flex; flex-direction: column; gap: 10px; padding-right: 2px; }
.detail-right { background: #FFF; border: 1px solid #D9E2EC; border-radius: 8px; padding: 12px; display: flex; flex-direction: column; overflow: hidden; }
.fields-grid { display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 10px; }
.field-label { font-size: 11px; font-weight: 600; color: #52606D; margin-bottom: 4px; }
.field-val { background: #F8FAFC; border: 1px solid #E2E8F0; border-radius: 5px; padding: 5px 8px; font-size: 12px; min-height: 28px; cursor: pointer; }
.field-val:hover { background: #EEF2FF; border-color: #A5B4FC; }
.cot-nut { width: 72px; flex-shrink: 0; background: #3F46B5; display: flex; flex-direction: column; padding: 6px 0; }
.nut-doc { display: flex; flex-direction: column; align-items: center; gap: 3px; background: transparent; border: none; border-left: 3px solid transparent; color: #FFF; padding: 9px 2px; font-size: 11px; cursor: pointer; }
.nut-doc:hover { background: rgba(255,255,255,0.14); }
.nut-doc.active { background: rgba(255,255,255,0.22); border-left-color: #FFF; }
.cay-dong:hover { background: #EEF2FF !important; }
.cay-nut { display: none; gap: 6px; font-size: 12px; flex-shrink: 0; }
.cay-dong:hover .cay-nut { display: inline-flex; }
.chat-cols { flex: 1; display: flex; flex-direction: column; gap: 8px; overflow: hidden; min-height: 0; }
.chat-col { flex: 1; min-height: 0; display: flex; flex-direction: column; overflow: hidden; border: 1px solid #E2E8F0; border-radius: 7px; padding: 8px; background: #FCFDFE; }
.chat-msgs { flex: 1; overflow: auto; display: flex; flex-direction: column; gap: 6px; padding-right: 4px; }
.msg { background: #F8FAFC; border: 1px solid #E2E8F0; border-radius: 7px; padding: 8px 10px; }
.msg.mine { background: #EEF2FF; border-color: #C7D2FE; }
.msg-head { display: flex; justify-content: space-between; font-size: 11px; margin-bottom: 3px; }
.msg-author { font-weight: 600; }
.msg-time { color: #7B8794; font-size: 10.5px; }
.msg-body { white-space: pre-wrap; font-size: 12px; line-height: 1.4; }
.composer { position: relative; margin-top: 8px; background: #FFF; border: 1px solid #CBD2D9; border-radius: 7px; padding: 8px; flex-shrink: 0; }
.composer textarea { width: 100%; border: none; outline: none; resize: vertical; min-height: 46px; max-height: 130px; font-size: 12px; }
.tag-popup { position: absolute; left: 8px; bottom: 100%; margin-bottom: 4px; background: #FFF; border: 1px solid #D0D5DD; border-radius: 6px; box-shadow: 0 4px 12px rgba(0,0,0,0.12); max-height: 190px; overflow: auto; min-width: 220px; z-index: 20; }
.tag-item { padding: 6px 10px; cursor: pointer; font-size: 12px; }
.tag-item:hover { background: #EEF2FF; }
.nav-item { display: flex; justify-content: space-between; align-items: center; background: #FFF; border: 1px solid #D9E2EC; border-radius: 7px; padding: 10px 14px; margin-bottom: 6px; cursor: pointer; }
.nav-item:hover { background: #F8FAFC; border-color: #3F46B5; }
.nav-item.disabled { opacity: 0.55; cursor: default; }
.modal-backdrop { position: fixed; inset: 0; background: rgba(16,42,67,0.35); display: flex; align-items: center; justify-content: center; z-index: 50; }
.modal { background: #F4F6F9; border: 1px solid #CBD2D9; border-radius: 10px; width: 640px; max-width: 92vw; max-height: 86vh; display: flex; flex-direction: column; overflow: hidden; box-shadow: 0 12px 30px rgba(0,0,0,0.2); }
.modal-head { background: #FFF; padding: 12px 16px; border-bottom: 1px solid #D9E2EC; display: flex; justify-content: space-between; align-items: center; font-weight: 600; font-size: 14px; }
.modal-body { padding: 12px 16px; overflow: auto; flex: 1; display: flex; flex-direction: column; gap: 10px; }
.modal-foot { background: #FFF; padding: 10px 16px; border-top: 1px solid #D9E2EC; display: flex; justify-content: flex-end; gap: 8px; }
.tabs { display: flex; gap: 6px; border-bottom: 1px solid #D9E2EC; padding-bottom: 6px; }
.tab-btn { padding: 5px 10px; border-radius: 6px; border: 1px solid transparent; background: transparent; cursor: pointer; font-size: 12px; color: #52606D; }
.tab-btn.active { background: #FFF; border-color: #D9E2EC; color: #3F46B5; font-weight: 600; }
.footer { background: #FFF; border-top: 1px solid #D9E2EC; padding: 5px 12px; display: flex; justify-content: space-between; align-items: center; font-size: 11.5px; color: #52606D; flex-shrink: 0; }
.footer-left { display: flex; align-items: center; gap: 7px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.status-dot { width: 8px; height: 8px; border-radius: 50%; flex-shrink: 0; }
.banner-ok { background: #ECFDF5; border: 1px solid #A7F3D0; color: #065F46; border-radius: 6px; padding: 7px 12px; font-size: 12px; flex-shrink: 0; }
.banner-err { background: #FEF2F2; border: 1px solid #FECACA; color: #B42318; border-radius: 6px; padding: 7px 12px; font-size: 12px; flex-shrink: 0; }
.modal-lg { width: 920px; max-width: 94vw; height: 82vh; }
.modal-xl { width: 1180px; max-width: 96vw; height: 88vh; }
.room-tabs { display: flex; gap: 6px; border-bottom: 1px solid #D9E2EC; padding-bottom: 8px; flex-wrap: wrap; align-items: center; }
.room-grid { display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 10px; }
.mini-tbl { width: 100%; border-collapse: collapse; font-size: 11.5px; background: #FFF; border: 1px solid #D9E2EC; border-radius: 6px; overflow: hidden; }
.mini-tbl th { background: #F0F4F8; padding: 6px 8px; text-align: left; font-weight: 600; border-bottom: 1px solid #D9E2EC; position: sticky; top: 0; }
.mini-tbl td { padding: 5px 8px; border-bottom: 1px solid #EDF2F7; vertical-align: middle; }
.mini-tbl input, .mini-tbl select { width: 100%; border: 1px solid #CBD2D9; border-radius: 4px; padding: 3px 5px; font-size: 11.5px; }
.log-console { background: #102A43; color: #E6F0FA; font-family: Consolas, monospace; font-size: 11px; border-radius: 6px; padding: 8px 10px; max-height: 180px; overflow: auto; white-space: pre-wrap; line-height: 1.45; }
.preview-img { max-width: 100%; max-height: 360px; object-fit: contain; border: 1px solid #D9E2EC; border-radius: 6px; background: #FFF; }
.badge-ai { display: inline-flex; align-items: center; gap: 4px; padding: 2px 8px; border-radius: 999px; font-size: 11px; font-weight: 600; background: #EEF2FF; color: #3F46B5; border: 1px solid #C7D2FE; }
.template-grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(210px, 1fr)); gap: 10px; }
.template-card { background: #FFF; border: 1px solid #D9E2EC; border-radius: 7px; padding: 10px; cursor: pointer; display: flex; flex-direction: column; gap: 5px; }
.template-card:hover, .template-card.active { border-color: #3F46B5; background: #F5F7FF; }
"#;
