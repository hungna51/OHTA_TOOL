"""Cảnh báo dòng thép hình / ống trong bản vẽ khách khi mail chỉ đặt 切板 (bài học đơn 130840).

Dùng: python -I kiem_pham_vi.py <tệp.txt>   (text mail + bản vẽ, UTF-8)   |   python -I kiem_pham_vi.py --test
Thoát 1 nếu có dòng nghi ngoài phạm vi.
"""
import io
import re
import sys

sys.stdout = io.TextIOWrapper(sys.stdout.buffer, encoding='utf-8')

# Thép hình / ống: L75×75×6t, FB75×6t, STK400, 山形鋼, 平鋼, đơn vị ヶ/本 đi kèm profile
HINH = re.compile(r'(?:\bL\s?\d+\s*[×x]\s*\d+\s*[×x]\s*[\d.]+|\bFB\s?\d+\s*[×x]|STK\d*|山形鋼|平鋼|H形鋼|パイプ)')
LOAI_TRU = re.compile(r'^\s*(?:SM|SS|SPHC|SUS)\d*.*PL')  # dòng tấm PL-… không bị cờ


def quet(text):
    if '切板' not in text:
        return []
    return [ln.strip() for ln in text.splitlines() if HINH.search(ln) and not LOAI_TRU.match(ln)]


def _test():
    mail = '昌永鉄工㈱様直送で、切板注文お願い致します。\n'
    assert quet(mail + 'L75×75×6ｔ ８ヶ'.replace('ｔ', 't')) == ['L75×75×6t ８ヶ']
    assert quet(mail + 'FB75×6t ８ヶ') == ['FB75×6t ８ヶ']
    assert quet(mail + 'STK400 φ48.6×3.2t 2本') != []
    assert quet(mail + 'SS400 PL-9 ６枚\nSS400 t3.2 1枚') == []
    assert quet('L75×75×6t 8ヶ') == []  # mail không ghi 切板 → không cờ
    print('OK')


if __name__ == '__main__':
    if sys.argv[1:] == ['--test']:
        _test()
    else:
        txt = open(sys.argv[1], encoding='utf-8').read()
        ds = quet(txt)
        for d in ds:
            print('NGHI NGOAI PHAM VI:', d)
        sys.exit(1 if ds else 0)
