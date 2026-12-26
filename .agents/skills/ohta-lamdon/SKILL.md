---
name: ohta-lamdon
description: >
  Làm một đơn gia công tấm OHTA từ đầu tới cuối trong Claude Code, thay các phòng AI của OhtaTeams, làm ở phiên chính,
  chỉ bước check độc lập chạy bằng subagent:
  nhận đơn → đọc (ohta-doc) → hỏi-đáp → tham khảo (ohta-thamkhao) → vẽ + tự kiểm (ohta-ve) → CSV (ohta-cap) → gửi check (ohta-gui).
  CAP làm sau khi người check đồng ý. Dùng khi người dùng giao "làm đơn <mã>", "đọc và làm đơn …".
---

Nội dung skill này nằm ở `~/.claude/skills/ohta-lamdon/SKILL.md` (thư mục skill của Claude trên máy này). Đọc tệp đó rồi làm theo; tệp phụ và script cũng ở thư mục đó. Chỉ sửa ở đó.
