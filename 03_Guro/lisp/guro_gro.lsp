(defun gro--princ (x / s)
  (setq s (vl-string-trim " \t\r\n" (vl-princ-to-string x)))
  (if (/= s "") (vl-catch-all-apply 'ohta_net_log (list "GRO" s)))
  (princ x)
)

(defun gro--alert (msg)
  (vl-catch-all-apply 'ohta_net_log (list "GRO" (strcat "thong bao: " (vl-princ-to-string msg))))
  (alert msg)
)

(vl-load-com)

(defun subst-all (new old str / pos res len-old)
  (if (and str old (/= old ""))
    (progn
      (setq len-old (strlen old)
            res     "")
      (while (setq pos (vl-string-search old str))
        (setq res (strcat res (substr str 1 pos) new)
              str (substr str (+ pos 1 len-old))
        )
      )
      (strcat res str)
    )
    str
  )
)

(defun bg--uni-tbl () 
  '((12288 129 64)
    (12370 130 176)
    (12452 131 67)
    (12459 131 74)
    (12461 131 76)
    (12469 131 84)
    (12512 131 128)
    (12373 130 179)
    (12391 130 197)
    (12428 130 234)
    (12435 130 241)
    (12471 131 86)
    (12464 131 79)
    (12496 131 111)
    (12523 131 139)
    (12525 131 141)
    (12540 129 91)
    (13212 135 111)
    (13213 135 112)
    (20837 147 252)
    (21152 137 193)
    (21513 139 103)
    (23713 137 170)
    (22259 144 125)
    (24037 141 72)
    (26354 139 200)
    (30000 147 99)
    (37326 150 236)
    (37444 147 83)
    (26412 150 123)
    (26495 148 194)
    (966 131 211)
    (934 131 179)
    (1060 132 85)
    (1092 132 134)
    (26522 150 135)
    (32218 144 252)
    (32286 142 200)
    (35023 151 160)
    (36870 139 116)
    (38754 150 202)
    (65309 129 129)
    (65315 130 98)
    (65324 130 107)
    (65328 130 111)
    (65364 130 148)
    (12465 131  80)
    (12460 131  75)
    (25991 149 182)
    (23383 142 154)
    (38283 138  74)
    (20808 144 230)
    (21508 138 101)
    (20491 140 194)
    (32068 145 103)
   )
)

(defun bg--sj-lead-p (c) 
  (or (and (>= c 129) (<= c 159)) 
      (and (>= c 224) (<= c 252))
  )
)

(defun bg--drop (L n) 
  (while (and L (> n 0)) 
    (setq L (cdr L)
          n (1- n)
    )
  )
  L
)

(defun bg--hex4 (L / v i c d) 
  (setq v 0
        i 0
  )
  (while (and L (< i 4)) 
    (setq c (car L)
          d nil
    )
    (cond 
      ((and (>= c 48) (<= c 57)) (setq d (- c 48)))
      ((and (>= c 65) (<= c 70)) (setq d (- c 55)))
      ((and (>= c 97) (<= c 102)) (setq d (- c 87)))
    )
    (if d 
      (setq v (+ (* v 16) d)
            i (1+ i)
            L (cdr L)
      )
      (setq i 99)
    )
  )
  (if (= i 4) v nil)
)

(defun bg--co-ma-lon (L / r) 
  (setq r nil)
  (foreach c L (if (> c 255) (setq r T)))
  r
)

(defun bg--cp932-uni (b1 b2 / r) 
  (cond 
    ((<= b1 127) b1)
    ((and (>= b1 161) (<= b1 223)) (+ b1 65216))
    ((and (= b1 130) (>= b2 79) (<= b2 88))
     (+ 65296 (- b2 79))
    )
    (t
     (setq r nil)
     (foreach x (append (bg--uni-tbl) bg--uni-them) 
       (if (and (null r) (= (cadr x) b1) (= (caddr x) b2)) 
         (setq r (car x))
       )
     )
     (if (and (null r) (> b2 0) (vl-symbol-value 'gro_net_cp932))
       (progn
         (setq r (vl-catch-all-apply 'gro_net_cp932 (list b1 b2)))
         (if (and r (not (vl-catch-all-error-p r)) (listp r) (numberp (car r)) (> (car r) 127))
           (setq bg--uni-them (cons (list (fix (car r)) b1 b2) bg--uni-them)
                 r            (fix (car r))
           )
           (setq r nil)
         )
       )
     )
     r
    )
  )
)

(defun bg--uni-cp932 (u) 
  (cond 
    ((<= u 127) (list u))
    ((and (>= u 65377) (<= u 65439)) (list (- u 65216)))
    ((and (>= u 65296) (<= u 65305)) (list 130 (+ 79 (- u 65296))))
    ((cdr (assoc u (bg--uni-tbl))))
    (t (cdr (assoc u bg--uni-them)))
  )
)

(defun bg--codes (s / L uni out c u nx) 
  (setq L   (vl-string->list s)
        out '()
        uni (bg--co-ma-lon L)
  )
  (while L 
    (setq c (car L))
    (cond 
      ((and (= c 92) 
            (equal (car (bg--drop L 1)) 85)
            (equal (car (bg--drop L 2)) 43)
            (setq u (bg--hex4 (bg--drop L 3)))
       )
       (setq bg--saw-esc T
             out         (cons u out)
             L           (bg--drop L 7)
       )
      )
      ((and (not uni) (bg--sj-lead-p c))
       (setq nx (car (cdr L))
             u  (if nx (bg--cp932-uni c nx) nil)
       )
       (if u 
         (setq out (cons u out))
         (progn 
           (setq out (cons 63 out))
           (if (not (member (list c nx) bg--uni-thieu)) 
             (setq bg--uni-thieu (cons (list c nx) bg--uni-thieu))
           )
         )
       )
       (setq L (bg--drop L 2))
      )
      (t
       (setq out (cons (if uni c (cond ((bg--cp932-uni c 0)) (63))) out)
             L   (cdr L)
       )
      )
    )
  )
  (reverse out)
)

(defun bg--may-unicode-p (/ r) 
  (if (null bg--may-uni) 
    (progn 
      (setq r (vl-catch-all-apply 'chr '(12354)))
      (setq bg--may-uni (if 
                          (and (not (vl-catch-all-error-p r)) (= (ascii r) 12354))
                          'co
                          'khong
                        )
      )
    )
  )
  (eq bg--may-uni 'co)
)

(defun bg--codes-str (L / uni s by) 
  (setq uni (bg--may-unicode-p)
        s   ""
  )
  (foreach c L 
    (if (or uni (<= c 127)) 
      (setq s (strcat s (chr c)))
      (progn 
        (setq by (bg--uni-cp932 c))
        (if by 
          (foreach b by (setq s (strcat s (chr b))))
          (setq s (strcat s "?"))
        )
      )
    )
  )
  s
)

(defun bg--strip-codes (L / out c nxt c2) 
  (setq out '())
  (while L 
    (setq c (car L)
          L (cdr L)
    )
    (cond 
      ((= c 92)
       (setq nxt (car L))
       (cond 
         ((null nxt) nil)
         ((= nxt 80)
          (setq out (cons 32 out)
                L   (cdr L)
          )
         )
         ((member nxt '(92 123 125))
          (setq out (cons nxt out)
                L   (cdr L)
          )
         )
         ((= nxt 126)
          (setq out (cons 32 out)
                L   (cdr L)
          )
         )
         ((member nxt '(76 108 79 111 75 107 88)) (setq L (cdr L)))
         ((member nxt '(65 67 70 102 72 81 84 87 112 83))
          (setq L (cdr L))
          (while (and L (/= (car L) 59)) 
            (setq c2 (car L)
                  L  (cdr L)
            )
            (if (and (= nxt 83) (not (member c2 '(94 35 47)))) 
              (setq out (cons c2 out))
            )
          )
          (if L (setq L (cdr L)))
         )
         (t (setq out (cons 92 out)))
       )
      )
      ((member c '(123 125)) nil)
      (t (setq out (cons c out)))
    )
  )
  (reverse out)
)

(defun bg--ent-codes (ent / e raw L) 
  (setq e   (entget ent)
        raw ""
  )
  (foreach x e 
    (if (= 3 (car x)) 
      (setq raw (strcat raw (cdr x)))
    )
  )
  (setq raw (strcat raw (cond ((cdr (assoc 1 e))) (""))))
  (setq L (bg--codes raw))
  (if (= "MTEXT" (cdr (assoc 0 e))) 
    (setq L (bg--strip-codes L))
  )
  L
)

(defun bg--mtext-strip (s /) 
  (if (and s (= (type s) 'STR)) 
    (bg--codes-str (bg--strip-codes (bg--codes s)))
    s
  )
)


(defun gro--csv-ghi-adodb (path txt / ws kq)
  (setq ws (vlax-create-object "ADODB.Stream"))
  (if (null ws) (error "khong tao duoc ADODB.Stream"))
  (setq kq (vl-catch-all-apply
             '(lambda ()
                (vlax-put-property ws "Type" 2)
                (vlax-put-property ws "Charset" "utf-8")
                (vlax-invoke-method ws "Open")
                (vlax-invoke-method ws "WriteText" txt)
                (vlax-invoke-method ws "SaveToFile" path 2)
                (vlax-invoke-method ws "Close")
              )
           )
  )
  (vl-catch-all-apply 'vlax-release-object (list ws))
  (if (vl-catch-all-error-p kq) (error (vl-catch-all-error-message kq)))
  path
)

(defun gro--csv-ghi-de (path lines / txt kq loi kq2)
  (setq txt "")
  (foreach ln lines
    (setq txt (strcat txt ln "\r\n"))
  )
  (setq kq (vl-catch-all-apply 'gro--csv-ghi-adodb (list path txt)))
  (if (vl-catch-all-error-p kq)
    (progn
      (setq loi (vl-catch-all-error-message kq)
            kq2 (if (vl-symbol-value 'gro_net_ghi_csv)
                  (vl-catch-all-apply 'gro_net_ghi_csv (list path txt))
                  "chua nap gro_net_ghi_csv"
                )
      )
      (if (/= kq2 T)
        (error (strcat "ADODB: " loi "; .NET: "
                       (cond ((vl-catch-all-error-p kq2) (vl-catch-all-error-message kq2))
                             ((= (type kq2) 'STR) kq2)
                             (T "khong ro")
                       )
               )
        )
      )
    )
  )
  path
)

(defun gro--csv-dem-dong (path / fh n) 
  (setq n 0)
  (if (setq fh (open path "r")) 
    (progn 
      (while (read-line fh) (setq n (1+ n)))
      (close fh)
    )
  )
  n
)

(defun bg--so-dau (L / s c) 
  (setq s "")
  (while 
    (and L 
         (setq c (car L))
         (or (and (>= c 48) (<= c 57)) (= c 46))
    )
    (setq s (strcat s (chr c))
          L (cdr L)
    )
  )
  (if (= s "") 0.0 (atof s))
)

(defun bg--so-ascii (L / out) 
  (setq out '())
  (foreach c L 
    (setq out (cons 
                (if (and (>= c 65296) (<= c 65305)) (+ 48 (- c 65296)) c)
                out
              )
    )
  )
  (reverse out)
)

(defun bg--chua (L sub / n found p q ok) 
  (setq found nil)
  (while (and L (not found)) 
    (setq p  L
          q  sub
          ok T
    )
    (while (and q ok) 
      (if (and p (= (car p) (car q))) 
        (setq p (cdr p)
              q (cdr q)
        )
        (setq ok nil)
      )
    )
    (if ok 
      (setq found T)
      (setq L (cdr L))
    )
  )
  found
)

(defun fn--set-color (ent col) 
  (vl-catch-all-apply 'vla-put-color 
                      (list (vlax-ename->vla-object ent) col)
  )
)

(defun fn--member-num (v lst / r) 
  (foreach x lst 
    (if (< (abs (- v x)) 1e-6) 
      (setq r T)
    )
  )
  r
)

(defun fn--fmt-t (v) 
  (if (< (abs (- v (fix v))) 1e-6) 
    (strcat (itoa (fix v)) ".0")
    (rtos v 2 1)
  )
)

(defun fn--block (title items / s) 
  (setq s (strcat title "\n"))
  (foreach x items 
    (setq s (strcat s "  " x "\n"))
  )
  (strcat s "\n")
)

(defun gro--dcl-path (/ tmp) 
  (if (setq tmp (getvar 'roamablerootprefix)) 
    (strcat (vl-string-right-trim "\\" (vl-string-translate "/" "\\" tmp)) 
            "\\Support\\guro_gro.dcl"
    )
    (strcat 
      (vl-string-right-trim "\\" 
                            (vl-string-translate "/" "\\" (getvar 'tempprefix))
      )
      "\\guro_gro.dcl"
    )
  )
)

(defun gro--mk-list () 
  '("I" "0" "G" "Y")
)

(defun gro--dem-khung-layer (/ ss i e d poly lay out c n4 n3) 
  (setq ss  (ssget "_X" 
                   '((-4 . "<OR")
                     (0 . "LWPOLYLINE")
                     (0 . "POLYLINE")
                     (-4 . "OR>")
                    )
            )
        out nil
        i   0
  )
  (if ss 
    (while (setq e (ssname ss i)) 
      (setq d    (entget e)
            poly (gro--pl-dinh e)
      )
      (if (and poly (gro--oz-p d) (gro--pl-kin-p d)) 
        (progn 
          (setq poly (gro--pl-gon poly)
                n4   (if (= 4 (length poly)) 1 0)
                n3   (if (>= (length poly) 3) 1 0)
                lay  (cdr (assoc 8 d))
                c    (assoc lay out)
          )
          (if c 
            (setq out (subst (list lay (+ (nth 1 c) n4) (+ (nth 2 c) n3)) c out))
            (setq out (cons (list lay n4 n3) out))
          )
        )
      )
      (setq i (1+ i))
    )
  )
  out
)

(defun gro--layer-khung-ds (dem chi-4 / loc c k ten) 
  (setq loc nil)
  (foreach c dem 
    (setq k (if chi-4 (nth 1 c) (nth 2 c)))
    (if (> k 0) (setq loc (cons (cons (car c) k) loc)))
  )
  (if loc 
    (progn 
      (setq loc (vl-sort loc 
                         '(lambda (a b) 
                            (if (= (cdr a) (cdr b)) 
                              (< (car a) (car b))
                              (> (cdr a) (cdr b))
                            )
                          )
                )
      )
      (list (mapcar 'car loc) 
            (mapcar '(lambda (c) (strcat (car c) "  (" (itoa (cdr c)) " khung)")) 
                    loc
            )
            T
      )
    )
    (progn 
      (setq ten (gro--layer-list))
      (if (null ten) (setq ten (list "0")))
      (list ten ten nil)
    )
  )
)

(defun gro--giay-p (d) 
  (= 1 (cond ((cdr (assoc 67 d))) (0)))
)

(defun gro--dem-doi-tuong-layer (/ ss i e d lay c out) 
  (setq ss  (ssget "_X")
        out nil
        i   0
  )
  (if ss 
    (while (setq e (ssname ss i)) 
      (setq d (entget e))
      (if (not (gro--giay-p d)) 
        (progn 
          (setq lay (cdr (assoc 8 d)))
          (if lay 
            (progn 
              (setq c (assoc lay out))
              (if c 
                (setq out (subst (cons lay (1+ (cdr c))) c out))
                (setq out (cons (cons lay 1) out))
              )
            )
          )
        )
      )
      (setq i (1+ i))
    )
  )
  out
)

(defun gro--layer-xln-ds (/ counts all-lays loc c k) 
  (setq counts   (gro--dem-doi-tuong-layer)
        all-lays (gro--layer-list)
  )
  (if (null all-lays) (setq all-lays (list "0")))
  (setq loc nil)
  (foreach lay all-lays 
    (setq c (assoc lay counts))
    (setq k (if c (cdr c) 0))
    (setq loc (cons (cons lay k) loc))
  )
  (foreach c counts 
    (if (not (assoc (car c) loc)) 
      (setq loc (cons c loc))
    )
  )
  (setq loc (vl-sort loc 
                     '(lambda (a b) 
                        (if (= (cdr a) (cdr b)) 
                          (< (car a) (car b))
                          (> (cdr a) (cdr b))
                        )
                      )
            )
  )
  (list (mapcar 'car loc) 
        (mapcar '(lambda (c) (strcat (car c) "  (" (itoa (cdr c)) " doi tuong)")) 
                loc
        )
        loc
  )
)

(defun gro--write-dcl (dcl / des x) 
  (setq des (open dcl "w"))
  (if des 
    (progn 
      (foreach x 
        '("xln_dlg : dialog {" 
          "  label = \"Danh s\U+00E1ch nh\U+00F3m n\U+00E9t gi\U+1EEF nguy\U+00EAn (kh\U+00F4ng \U+0111\U+1ED5i)\";" 
          "  : text {" 
          "    label = \"C\U+00E1c nh\U+00F3m n\U+00E9t gi\U+1EEF nguy\U+00EAn theo Linetype:\";" 
          "  }" "  : list_box {" "    key = \"xln_list\";" "    width = 65;" 
          "    height = 14;" "  }" "  : row {" "    : button {" 
          "      key = \"btn_zoom\";" 
          "      label = \"Ch\U+1ECDn nh\U+00F3m n\U+00E9t (Select)\";" 
          "      is_default = true;" "    }" "    : button {" 
          "      key = \"btn_close\";" "      label = \"\U+0110\U+00F3ng\";" 
          "      is_cancel = true;" "    }" "  }" "}"
          "" "gro_ds_dlg : dialog {" 
          "  label = \"Danh s\\U+00E1ch t\\U+1EA5m gia c\\U+00F4ng & H\\U+00ECnh c\\U+00F4 \\U+0111\\U+01A1n (DST)\";" 
          "  : text {" 
          "    key = \"ds_tieude\";" 
          "    label = \"Danh s\\U+00E1ch c\\U+00E1c t\\U+1EA5m tr\\U+00EAn b\\U+1EA3n v\\U+1EBD (B\\U+1EA5m \\U+0111\\U+00FAp ho\\U+1EB7c Enter \\U+0111\\U+1EC3 Zoom):\";" 
          "  }" 
          "  : text {" 
          "    label = \"STT | Bango     | \\U+0110\\U+1ED9 d\\U+00E0y   | S\\U+1ED1 l\\U+01B0\\U+1EE3ng| V\\U+1EADt li\\U+1EC7u | Lo\\U+1EA1i chi ti\\U+1EBFt / Ghi ch\\U+00FA\";" 
          "  }" 
          "  : list_box {" 
          "    key = \"ds_list\";" 
          "    width = 86;" 
          "    height = 18;" 
          "  }" 
          "  : row {" 
          "    : button {" 
          "      key = \"btn_zoom\";" 
          "      label = \"Zoom \\U+0111\\U+1EBFn t\\U+1EA5m (Enter)\";" 
          "      is_default = true;" 
          "    }" 
          "    : button {" 
          "      key = \"btn_select\";" 
          "      label = \"Ch\\U+1ECDn & \\U+0110\\U+00F3ng (Select)\";" 
          "    }" 
          "    : button {" 
          "      key = \"btn_close\";" 
          "      label = \"\\U+0110\\U+00F3ng\";" 
          "      is_cancel = true;" 
          "    }" 
          "  }" 
          "}"
         )
        (write-line x des)
      )
      (setq des (close des))
      (while (not (findfile dcl)))
      dcl
    )
    nil
  )
)

(defun gro--layer-list (/ d out) 
  (setq out nil
        d   (tblnext "LAYER" T)
  )
  (while d 
    (setq out (cons (cdr (assoc 2 d)) out)
          d   (tblnext "LAYER")
    )
  )
  (if out (vl-sort out '<))
)


(setq gro--reg-path "HKEY_CURRENT_USER\\Software\\OFT_Lisp\\GRO")

(defun gro--reg-read-str (key default / v) 
  (setq v (vl-catch-all-apply 'vl-registry-read (list gro--reg-path key)))
  (if (or (vl-catch-all-error-p v) (null v) (not (eq (type v) 'STR)) (equal v "")) 
    default
    v
  )
)

(defun gro--reg-read-int (key default / v) 
  (setq v (vl-catch-all-apply 'vl-registry-read (list gro--reg-path key)))
  (if (or (vl-catch-all-error-p v) (null v)) 
    default
    (cond 
      ((numberp v) (fix v))
      ((and (eq (type v) 'STR) (/= v "")) (atoi v))
      (t default)
    )
  )
)

(defun gro--reg-read-bool (key default / v) 
  (setq v (vl-catch-all-apply 'vl-registry-read (list gro--reg-path key)))
  (if (or (vl-catch-all-error-p v) (null v)) 
    default
    (cond 
      ((= v "1") T)
      ((= v "0") nil)
      (t default)
    )
  )
)

(defun gro--reg-write-str (key val) 
  (if (and val (eq (type val) 'STR) (/= val "")) 
    (vl-catch-all-apply 'vl-registry-write (list gro--reg-path key val))
    (vl-catch-all-apply 'vl-registry-write (list gro--reg-path key ""))
  )
)

(defun gro--reg-write-int (key val) 
  (if val 
    (vl-catch-all-apply 'vl-registry-write 
                        (list gro--reg-path key (itoa (fix val)))
    )
  )
)

(defun gro--reg-write-bool (key val) 
  (vl-catch-all-apply 'vl-registry-write (list gro--reg-path key (if val "1" "0")))
)

(setq gro--use-in-pdf    (gro--reg-read-bool "use_in_pdf" nil)
      gro--use-tao-khung (gro--reg-read-bool "use_tao_khung" T)
      gro--use-vung      (gro--reg-read-bool "use_vung" nil)
      gro--use-xln       (gro--reg-read-bool "use_xln" T)
      gro--xln-auto-dim  (gro--reg-read-bool "auto_dim" T)
)

(setq gro--use-xep-cum (gro--reg-read-bool "use_xep_cum" T)
      gro--use-dat-mk  (gro--reg-read-bool "use_dat_mk" T)
)

(defun gro--layer-khung-tam ()
  (gro--reg-read-str "layer_khung_tam" "Khung_IN")
)

(defun gro--tham-so-chay (/ dem kq-k lays-k lays-v lays-x kq lk lv lx)
  (setq gro--buoc "khoi dong: dem khung bao / vung"
        dem       (gro--dem-khung-layer)
        kq-k      (gro--layer-khung-ds dem T)
        lays-k    (if (nth 2 kq-k) (gro--khung-it-truoc dem) (car kq-k))
        lays-v    (car (gro--layer-khung-ds dem nil))
        gro--buoc "khoi dong: dem doi tuong layer goc"
        lays-x    (car (gro--layer-xln-ds))
  )
  (if (null lays-x) (setq lays-x (list "0")))
  (setq gro--buoc "khoi dong: layer chon tren tab Guro"
        kq        (vl-catch-all-apply 'gro--layer-tab (list lays-k lays-v lays-x))
  )
  (if (or (vl-catch-all-error-p kq) (not (and kq (= (type kq) 'LIST) (= (length kq) 3))))
    (progn
      (gro--princ (strcat "\n[GRO] Khong doc duoc layer chon tren tab Guro ("
                     (if (vl-catch-all-error-p kq) (vl-catch-all-error-message kq) "ket qua khong hop le")
                     ") -> dung layer mac dinh."
             )
      )
      (setq kq (list (car lays-k) (car lays-v) (car lays-x)))
    )
  )
  (setq lk        (nth 0 kq)
        lv        (nth 1 kq)
        lx        (nth 2 kq)
        gro--buoc "khoi dong: in tom tat"
  )
  (gro--princ
    (strcat "\nGRO: khung bao=" (if lk lk "?")
            ", vung=" (if gro--use-vung (if lv lv "?") "khong")
            ", khung tam=" (if gro--use-tao-khung (gro--layer-khung-tam) "khong")
            ", in PDF=" (if gro--use-in-pdf "co" "khong")
            "\n     xu ly net="
            (if gro--use-xln
              (strcat "co (layer goc: " (if lx lx "?")
                      (if gro--xln-auto-dim ", Dim tu dong" ", khong xu ly Dim") ")"
              )
              "khong"
            )
            ", xep cum=" (if gro--use-xep-cum "co" "khong")
            ", dat ma khac=" (if gro--use-dat-mk "co" "khong")
            "\n     (layer: tab Guro tren bang OHTA; cai dat: nut cai dat cua tab)"
    )
  )
  (list gro--use-vung lv lk gro--use-in-pdf gro--use-xln lx gro--xln-auto-dim
        nil gro--use-tao-khung gro--use-xep-cum gro--use-dat-mk
  )
)

(defun gro--layer-tab (lays-k lays-v lays-x / chon kq)
  (setq chon (if (vl-symbol-value 'gro_net_layer_ban_ve) (gro_net_layer_ban_ve 0)))
  (if (not (and chon (= (type chon) 'LIST) (= (length chon) 3)))
    (setq chon nil)
  )
  (setq kq (list (gro--layer-chon (nth 0 chon) lays-k)
                 (gro--layer-chon (nth 1 chon) lays-v)
                 (gro--layer-chon (nth 2 chon) lays-x)
           )
  )
  (vl-catch-all-apply 'ohta_net_log
    (list "GRO" (strcat "layer dung (khung vung goc) = " (vl-princ-to-string kq)
                        ", chon tren tab = " (vl-princ-to-string chon)
                        ", ung vien khung = " (vl-princ-to-string lays-k))))
  kq
)

(defun gro--layer-chon (ten ds)
  (if (and (= (type ten) 'STR) (listp ds) (member ten ds)) ten (if (listp ds) (car ds)))
)

(defun gro--khung-it-truoc (dem / loc c)
  (foreach c dem
    (if (and (listp c) (numberp (nth 1 c)) (> (nth 1 c) 0))
      (setq loc (cons (cons (car c) (nth 1 c)) loc))
    )
  )
  (if loc
   (mapcar 'car
          (vl-sort loc
                   '(lambda (a b)
                      (if (= (cdr a) (cdr b)) (< (car a) (car b)) (< (cdr a) (cdr b)))
                    )
          )
   )
  )
)

(defun c:gro (/ kq)
  (if (and (vl-symbol-value 'ohta_net_tab)
           (not (vl-catch-all-error-p (setq kq (vl-catch-all-apply 'ohta_net_tab '("guro")))))
           kq
      )
    (progn
      (if (vl-symbol-value 'gro_net_home)
        (vl-catch-all-apply 'gro_net_home nil)
      )
      (gro--princ "\nGRO: chon layer va cai dat tren tab Guro, bam \"Chay GRO\" de danh so.")
    )
    (gro--princ
      (strcat "\nLoi: khong mo duoc tab Guro tren bang OHTA (chua nap OHTATOOL.dll hoac"
              "\n     thieu tab Guro). Go OHTA de mo bang roi bam \"Chay GRO\"."
      )
    )
  )
  (princ)
)

(defun gro--ma-chu-t () '(116 84 65364 65332))

(defun gro--ma-dau-bang () '(61 65309))

(defun gro--ma-cach () '(32 12288))

(defun gro--ma-dem () '(26522 26412))

(defun gro--ma-nhan () '(42 65290 215))

(defun gro--bo-cach (L) 
  (while (and L (member (car L) (gro--ma-cach))) 
    (setq L (cdr L))
  )
  L
)

(defun gro--chu-so-p (c) (and (>= c 48) (<= c 57)))

(defun gro--codes-int (L / s c) 
  (setq s "")
  (foreach c L (setq s (strcat s (chr c))))
  (atoi s)
)

(defun gro--chu-cai-so-p (c)
  (and c
       (or (and (>= c 48) (<= c 57))
           (and (>= c 65) (<= c 90))
           (and (>= c 97) (<= c 122))
           (and (>= c 65296) (<= c 65305))
           (and (>= c 65313) (<= c 65338))
           (and (>= c 65345) (<= c 65370))
       )
  )
)

(defun gro--tim-day (L / r cur v truoc)
  (setq r     nil
        truoc nil
  )
  (while (and L (null r))
    (if (member (car L) (gro--ma-chu-t))
      (progn
        (setq cur (gro--bo-cach (cdr L)))
        (cond
          ((and cur (member (car cur) (gro--ma-dau-bang)))
           (setq cur (gro--bo-cach (cdr cur))
                 v   (bg--so-dau cur)
           )
           (if (> v 0.0) (setq r v))
          )
          ((and cur (gro--chu-so-p (car cur)) (not (gro--chu-cai-so-p truoc)))
           (setq v (bg--so-dau cur))
           (if (> v 0.0) (setq r v))
          )
        )
      )
    )
    (setq truoc (car L)
          L     (cdr L)
    )
  )
  r
)

(defun gro--so-lui (R / ds) 
  (setq R  (gro--bo-cach R)
        ds nil
  )
  (while (and R (gro--chu-so-p (car R))) 
    (setq ds (cons (car R) ds)
          R  (cdr R)
    )
  )
  (if ds (gro--codes-int ds))
)

(defun gro--tim-sl (L / out truoc s c) 
  (setq out   nil
        truoc nil
  )
  (foreach c L 
    (if (member c (gro--ma-dem)) 
      (if (setq s (gro--so-lui truoc)) 
        (setq out (cons s out))
      )
    )
    (setq truoc (cons c truoc))
  )
  (reverse out)
)

(defun gro--tim-nhan (L / r cur) 
  (setq r nil)
  (while (and L (null r)) 
    (if (member (car L) (gro--ma-nhan)) 
      (progn 
        (setq cur (gro--bo-cach (cdr L)))
        (if (and cur (gro--chu-so-p (car cur))) 
          (setq r (fix (bg--so-dau cur)))
        )
      )
    )
    (setq L (cdr L))
  )
  r
)

(defun gro--co-fb-p (L / r cur)
  (while (and L (null r))
    (if (and (member (car L) '(70 102 65318 65350))
             (member (cadr L) '(66 98 65314 65346))
             (setq cur (gro--bo-cach (cddr L)))
             (gro--chu-so-p (car cur)))
      (progn
        (while (and cur (or (gro--chu-so-p (car cur)) (= (car cur) 46))) (setq cur (cdr cur)))
        (setq cur (gro--bo-cach cur))
        (if (and cur (member (car cur) (gro--ma-nhan))) (setq r T))
      )
    )
    (setq L (cdr L))
  )
  r
)

(defun gro--fields (L / sott T= M= V= la-be la-vat) 
  (setq L    (bg--so-ascii L)
        sott (gro--tim-day L)
  )
  (if (null sott) 
    nil
    (progn 
      (setq T= (rtos sott 2 2))
      (if (> sott 3.2) 
        (setq M= "SS400")
        (setq M= "SPHC")
      )
      (setq la-be (or (member 26354 L)
                      (bg--chua L '(139 200))
                      (bg--chua L '(26354))
                      (bg--chua L '(77 65 71 69))
                      (bg--chua L '(109 97 103 101))
                      (bg--chua L '(66 69 78 68))
                      (bg--chua L '(98 101 110 100))
                  )
      )
      (setq la-vat (or (bg--chua L '(65398 65394 65403 65399))
                       (bg--chua L '(12459 12452 12469 12461))
                       (bg--chua L '(12363 12356 12373 12365))
                       (bg--chua L '(38283 20808))
                       (bg--chua L '(182 178 187 183))
                       (bg--chua L '(131 74 131 67 131 84 131 76))
                       (bg--chua L '(75 65 73 83 65 75 73))
                       (bg--chua L '(107 97 105 115 97 107 105))
                   )
      )
      (cond 
        ((and la-be la-vat) (setq V= "*"))
        (la-be              (setq V= "m"))
        (la-vat             (setq V= "k"))
        (t                  (setq V= ""))
      )
      (list T= M= V=)
    )
  )
)

(defun gro--ma-cpl () '((67 80 76) (65315 65328 65324)))

(defun gro--vl-cpl () (bg--codes-str '(12512 12461 32 32286 26495)))

(defun gro--vl-cpl-z () "SS400-SIMA")

(defun gro--cpl-gan (h) h)

(defun gro--co-cpl-p (codes / L r s) 
  (setq L (mapcar '(lambda (c) (if (and (>= c 97) (<= c 122)) (- c 32) c)) codes))
  (foreach s (gro--ma-cpl) 
    (if (bg--chua L s) (setq r T))
  )
  r
)

(defun gro--khe-bb (a b) 
  (max 0.0 
       (- (nth 0 a) (nth 2 b))
       (- (nth 0 b) (nth 2 a))
       (- (nth 1 a) (nth 3 b))
       (- (nth 1 b) (nth 3 a))
  )
)

(defun gro--cum (it dongphu) 
  (gro--bbox-gop (cons (gro--it-bbox it) (mapcar 'gro--it-bbox dongphu)))
)

(defun gro--cpl-ds (tagged bang / x it out) 
  (foreach x tagged 
    (setq it  (cdr x)
          out (cons 
                (list (gro--it-stt it) 
                      (gro--cum it (gro--sl-cua (gro--it-stt it) bang))
                      (gro--it-h it)
                )
                out
              )
    )
  )
  out
)

(defun gro--ghi-chu-cpl (ds cpls / out b x k best bestk) 
  (foreach b cpls 
    (setq best  nil
          bestk nil
    )
    (if b 
      (foreach x ds 
        (if (nth 1 x) 
          (progn 
            (setq k (gro--khe-bb b (nth 1 x)))
            (if 
              (and (<= k (gro--cpl-gan (nth 2 x))) 
                   (or (null bestk) (< k bestk))
              )
              (setq best  (car x)
                    bestk k
              )
            )
          )
        )
      )
    )
    (if (and best (not (member best out))) (setq out (cons best out)))
  )
  out
)

(defun gro--layer-dau-ra ()
  (list "2-F-NAME" "3-KEGAKI" "CANH_BAO_CO_DON" "CANH_BAO_LECH" "CANH_BAO_SO_LUONG" "CANH_BAO_KHUNG_CAT" "KHUNG_IN"
        (strcase (gro--layer-khung-tam))
  )
)

(defun gro--layer-dau-ra-p (e / lay) 
  (setq lay (cdr (assoc 8 (entget e))))
  (and lay (member (strcase lay) (gro--layer-dau-ra)))
)

(defun gro--it-stt (it) (nth 0 it))

(defun gro--it-pt (it) (nth 1 it))

(defun gro--it-h (it) (nth 2 it))

(defun gro--it-codes (it) (nth 3 it))

(defun gro--it-x (it) (car (nth 1 it)))

(defun gro--it-y (it) (cadr (nth 1 it)))

(defun gro--it-bbox (it) (nth 4 it))

(defun gro--it-ename (it) (nth 5 it))
(defun gro--it-ent (it) (nth 5 it))

(defun gro--nguong-toi-da (hmax) (* hmax 5.0))

(defun gro--nguong-hang (ys hmax / ds gaps san ung n i a b imax kq v toi-da) 
  (setq ds   (vl-sort ys '>)
        gaps nil
        n    (length ds)
        i    0
  )
  (while (< i (1- n)) 
    (setq gaps (cons (- (nth i ds) (nth (1+ i) ds)) gaps)
          i    (1+ i)
    )
  )
  (setq san (* hmax 1.5)
        ung (vl-sort (vl-remove-if '(lambda (g) (<= g san)) gaps) '>)
  )
  (setq kq (cond 
             ((null ung) (list (* san 2.0) "mot-hang"))
             ((= 1 (length ung)) (list (* (car ung) 0.5) "khe"))
             (t
              (setq imax nil
                    i    (- (length ung) 2)
              )
              (while (and (>= i 0) (null imax)) 
                (setq a (nth i ung)
                      b (nth (1+ i) ung)
                )
                (if (and (> b 1e-9) (>= (/ a b) 1.8)) 
                  (setq imax i)
                )
                (setq i (1- i))
              )
              (if (null imax) 
                (list san "san")
                (list (sqrt (* (nth imax ung) (nth (1+ imax) ung))) "khe")
              )
             )
           )
  )
  (setq v      (car kq)
        toi-da (gro--nguong-toi-da hmax)
  )
  (if (> v toi-da) 
    (list toi-da (strcat (cadr kq) "/chan"))
    kq
  )
)

(defun gro--gan-hang (items nguong / out hang ytruoc y it) 
  (setq out    nil
        hang   0
        ytruoc nil
  )
  (foreach it items 
    (setq y (gro--it-y it))
    (if (and ytruoc (> (- ytruoc y) nguong)) 
      (setq hang (1+ hang))
    )
    (setq out    (cons (cons hang it) out)
          ytruoc y
    )
  )
  (reverse out)
)

(defun gro--sap-xep (items hmax / kq nguong ds tagged) 
  (setq ds (vl-sort items 
                    '(lambda (a b) 
                       (if (/= (gro--it-y a) (gro--it-y b)) 
                         (> (gro--it-y a) (gro--it-y b))
                         (< (gro--it-stt a) (gro--it-stt b))
                       )
                     )
           )
  )
  (setq kq     (gro--nguong-hang (mapcar 'gro--it-y ds) hmax)
        nguong (car kq)
        tagged (gro--gan-hang ds nguong)
  )
  (setq tagged (vl-sort tagged 
                        '(lambda (a b) 
                           (cond 
                             ((/= (car a) (car b)) (< (car a) (car b)))
                             ((/= (gro--it-x (cdr a)) (gro--it-x (cdr b)))
                              (< (gro--it-x (cdr a)) (gro--it-x (cdr b)))
                             )
                             (t (< (gro--it-stt (cdr a)) (gro--it-stt (cdr b))))
                           )
                         )
               )
  )
  (list tagged 
        nguong
        (cadr kq)
        (if tagged (1+ (car (nth (1- (length tagged)) tagged))) 0)
  )
)

(defun gro--it-center (it / bb pt h)
  (setq bb (gro--it-bbox it)
        pt (gro--it-pt it)
        h  (gro--it-h it)
  )
  (if (or (null h) (<= h 0)) (setq h 5.0))
  (if (null bb)
    (setq bb (list (car pt)
                   (cadr pt)
                   (+ (car pt) (* h 5.0))
                   (+ (cadr pt) h)
             )
    )
  )
  (list (/ (+ (nth 0 bb) (nth 2 bb)) 2.0)
        (/ (+ (nth 1 bb) (nth 3 bb)) 2.0)
  )
)

(defun gro--dist-center (p-note p-cand hc / dx dy max-dy max-dx dy-abs)
  (setq dx     (abs (- (car p-note) (car p-cand)))
        dy     (- (cadr p-note) (cadr p-cand))
        dy-abs (abs dy)
        max-dy (max 180.0 (* 4.5 hc))
        max-dx (max 120.0 (* 2.5 hc))
  )
  (if (and (<= dy-abs max-dy)
           (<= dx max-dx)
      )
    (+ (if (>= dy 0.0) dy (* dy-abs 1.1))
       (* 2.5 dx)
    )
    nil
  )
)

(defun gro--tam-don-khep-kin-p (n / codes)
  (setq codes (gro--it-codes n))
  (and (gro--tim-day (bg--so-ascii codes))
       (gro--tim-sl (bg--so-ascii codes))
       (not (member 26412 codes))
       (not (member 36870 codes))
       (not (bg--chua codes '(26412 22259)))
       (not (bg--chua codes '(36870 22259)))
  )
)

(defun gro--tao-cum-cands (cands hmax / clusters used c-a id-a cl-items cl-centers hc max-dx max-dy changed c-b id-b cb-cen found it it-cen dx dy)
  (setq clusters nil
        used     nil
  )
  (foreach c-a cands
    (setq id-a (gro--it-stt c-a))
    (if (not (member id-a used))
      (progn
        (setq cl-items (list c-a)
              used     (cons id-a used)
              hc       (gro--it-h c-a)
        )
        (if (or (null hc) (<= hc 0)) (setq hc hmax))
        (if (or (null hc) (<= hc 0)) (setq hc 5.0))
        (setq max-dx (max 50.0 (* 1.2 hc))
              max-dy (max 150.0 (* 3.5 hc))
              changed T
        )
        (while changed
          (setq changed nil)
          (foreach c-b cands
            (setq id-b (gro--it-stt c-b))
            (if (not (member id-b used))
              (progn
                (setq cb-cen (gro--it-center c-b)
                      found  nil
                )
                (foreach it cl-items
                  (if (not found)
                    (progn
                      (setq it-cen (gro--it-center it)
                            dx     (abs (- (car it-cen) (car cb-cen)))
                            dy     (abs (- (cadr it-cen) (cadr cb-cen)))
                      )
                      (if (and (<= dx max-dx) (> dy 0.0) (<= dy max-dy))
                        (setq found T)
                      )
                    )
                  )
                )
                (if found
                  (setq cl-items (cons c-b cl-items)
                        used     (cons id-b used)
                        changed  T
                  )
                )
              )
            )
          )
        )
        (setq cl-items (vl-sort cl-items
                                '(lambda (x y) (> (gro--it-y x) (gro--it-y y)))
                       )
              cl-centers (mapcar 'gro--it-center cl-items)
        )
        (setq clusters (cons (list cl-items cl-centers) clusters))
      )
    )
  )
  (reverse clusters)
)

(defun gro--dist-hop (n c hc / nb cb cn cc dx dy dy-abs max-dy max-dx)
  (setq nb     (gro--it-bbox n)
        cb     (gro--it-bbox c)
        cn     (gro--it-center n)
        cc     (gro--it-center c)
        dy     (- (cadr cn) (cadr cc))
        dy-abs (abs dy)
        max-dy (max 180.0 (* 4.5 hc))
        max-dx (max 120.0 (* 2.5 hc))
        dx     (if (and nb cb)
                 (max 0.0 (- (car cb) (caddr nb)) (- (car nb) (caddr cb)))
                 (abs (- (car cn) (car cc))))
  )
  (if (and (<= dy-abs max-dy) (<= dx max-dx))
    (+ (if (>= dy 0.0) dy (* dy-abs 1.1)) (* 2.5 dx))
    nil
  )
)


(defun gro--sl-toi-da () 2)

(defun gro--don-vi-sl (clusters / out cl items ls it)
  (setq out nil)
  (foreach cl clusters
    (setq items (car cl)
          ls    (mapcar 'gro--it-loai-sl items)
    )
    (if (and (= (length items) 2) (member "HONZU" ls) (member "GYAKUZU" ls))
      (setq out (cons items out))
      (foreach it items (setq out (cons (list it) out)))
    )
  )
  (reverse out)
)

(defun gro--dem-ung-vien (pairs k / n c)
  (setq n 0)
  (foreach c pairs (if (= (cadr c) k) (setq n (1+ n))))
  n
)

(defun gro--ghep-sl (notes cands hmax vungs / bang mocoi units u k n hn cn vn p d dmin hop
                     pairs da dem day c sl nu it)
  (setq bang  nil
        mocoi nil
        pairs nil
        k     0
        units (gro--don-vi-sl (gro--tao-cum-cands cands hmax))
  )
  (foreach u units
    (setq k (1+ k))
    (foreach n notes
      (if (not (gro--tam-don-khep-kin-p n))
        (progn
          (setq hn (gro--it-h n))
          (if (or (null hn) (<= hn 0)) (setq hn hmax))
          (if (or (null hn) (<= hn 0)) (setq hn 5.0))
          (setq cn   (gro--it-center n)
                vn   (if vungs (gro--vung-cua (gro--it-pt n) (gro--it-bbox n) vungs))
                hop  nil
                dmin nil
          )
          (foreach p u
            (if (and (gro--dist-hop n p hn)
                     (or (null vungs)
                         (equal vn (gro--vung-cua (gro--it-pt p) (gro--it-bbox p) vungs))
                     )
                )
              (setq hop T)
            )
            (setq d (distance cn (gro--it-center p)))
            (if (or (null dmin) (< d dmin)) (setq dmin d))
          )
          (if hop (setq pairs (cons (list dmin k (gro--it-stt n) u) pairs)))
        )
      )
    )
  )
  (setq pairs (vl-sort pairs
                       '(lambda (a b)
                          (cond
                            ((/= (car a) (car b)) (< (car a) (car b)))
                            ((/= (cadr a) (cadr b)) (< (cadr a) (cadr b)))
                            (t (< (caddr a) (caddr b)))
                          )
                        )
              )
        da    nil
        dem   nil
        day   nil
  )
  (foreach c pairs
    (setq k  (cadr c)
          sl (caddr c)
          u  (cadddr c)
          nu (cond ((cdr (assoc sl dem))) (0))
    )
    (if (not (member k da))
      (if (<= (+ nu (length u)) (gro--sl-toi-da))
        (progn
          (setq da  (cons k da)
                dem (cons (cons sl (+ nu (length u)))
                          (vl-remove-if '(lambda (x) (= (car x) sl)) dem)
                    )
          )
          (foreach it u (setq bang (cons (cons sl it) bang)))
          (cond
            ((member k day)
             (gro--princ (strcat "\n[GHEP SL] Dong so luong [" (bg--codes-str (gro--it-codes (car u)))
                            "] -> ghi chu #" (itoa sl)
                            " (ghi chu gan hon da du " (itoa (gro--sl-toi-da)) " dong, muc 168)."
                    )
             )
            )
            ((> (gro--dem-ung-vien pairs k) 1)
             (gro--princ (strcat "\n[GHEP SL] Dong so luong [" (bg--codes-str (gro--it-codes (car u)))
                            "] hop le voi " (itoa (gro--dem-ung-vien pairs k))
                            " ghi chu -> chon ghi chu GAN HON #" (itoa sl)
                            " (d=" (rtos (car c) 2 1) ", muc 168)."
                    )
             )
            )
          )
        )
        (if (not (member k day)) (setq day (cons k day)))
      )
    )
  )
  (setq k 0)
  (foreach u units
    (setq k (1+ k))
    (if (not (member k da)) (setq mocoi (append u mocoi)))
  )
  (list bang mocoi)
)

(defun gro--gyaku-p (codes)
  (or (member 36870 codes) (bg--chua codes '(35023 22259)))
)

(defun gro--vi-tri-day (L sub / i n kq)
  (setq i 0
        n (length sub)
  )
  (while (and L (null kq))
    (if (equal (gro--dau-ds L n) sub)
      (setq kq i)
      (setq L (cdr L)
            i (1+ i)
      )
    )
  )
  kq
)

(defun gro--it-loai-sl (it / codes)
  (setq codes (gro--it-codes it))
  (cond
    ((or (bg--chua codes '(26412 22259))
         (and (member 26412 codes)
              (null (gro--tim-sl (list (car (member 26412 codes)))))
              (not (gro--gyaku-p codes)))
     )
     "HONZU"
    )
    ((gro--gyaku-p codes) "GYAKUZU")
    (t nil)
  )
)

(defun gro--it-co-kegaki-p (it / codes txt)
  (setq codes (gro--it-codes it))
  (if (or (and (or (member 65401 codes) (member 12465 codes)) (member 32218 codes))
          (bg--chua codes '(65401 65409 32218))
          (bg--chua codes '(12465 12460 12461 32218))
      )
    T
    (progn
      (setq txt (cdr (assoc 1 (entget (gro--it-ename it)))))
      (and txt
           (or (wcmatch (strcase txt) "*KEGAKI*")
               (wcmatch txt "*\\U+7DDA*")
               (wcmatch txt "*\\U+FF79*")
           )
      )
    )
  )
)

(defun gro--sl-cua (stt bang / out p) 
  (setq out nil)
  (foreach p bang 
    (if (= (car p) stt) (setq out (cons (cdr p) out)))
  )
  (vl-sort out 
           '(lambda (a b / la lb)
              (setq la (gro--it-loai-sl a)
                    lb (gro--it-loai-sl b)
              )
              (cond
                ((and (equal la "HONZU") (equal lb "GYAKUZU")) T)
                ((and (equal la "GYAKUZU") (equal lb "HONZU")) nil)
                ((/= (gro--it-y a) (gro--it-y b))
                 (> (gro--it-y a) (gro--it-y b))
                )
                (t (< (gro--it-stt a) (gro--it-stt b)))
              )
            )
  )
)

(defun gro--gop-cap-dong-doi-xung (notes bang vungs / cap a b ka kb ta tb ba bb h gap ov w
                                   c hon gya ps sstt da)
  (setq cap nil)
  (foreach a notes
    (setq ka (gro--it-loai-sl a))
    (if (equal ka "HONZU")
      (foreach b notes
        (setq kb (gro--it-loai-sl b))
        (if (equal kb "GYAKUZU")
          (progn
            (setq ba (gro--it-bbox a)
                  bb (gro--it-bbox b)
                  h  (max (cond ((gro--it-h a)) (0.0)) (cond ((gro--it-h b)) (0.0)))
            )
            (if (<= h 0.0) (setq h 5.0))
            (if (and ba bb)
              (progn
                (setq gap (max 0.0 (- (cadr ba) (cadddr bb)) (- (cadr bb) (cadddr ba)))
                      ov  (- (min (caddr ba) (caddr bb)) (max (car ba) (car bb)))
                      w   (min (- (caddr ba) (car ba)) (- (caddr bb) (car bb)))
                      ta  (nth 0 (gro--fields (gro--it-codes a)))
                      tb  (nth 0 (gro--fields (gro--it-codes b)))
                )
                (if (and (<= gap (* 1.5 h))
                         (> w 0.0)
                         (>= ov (* 0.5 w))
                         ta
                         tb
                         (equal (atof ta) (atof tb) 1e-3)
                         (gro--tim-sl (bg--so-ascii (gro--it-codes a)))
                         (gro--tim-sl (bg--so-ascii (gro--it-codes b)))
                         (or (null vungs)
                             (equal (gro--vung-cua (gro--it-pt a) ba vungs)
                                    (gro--vung-cua (gro--it-pt b) bb vungs)
                             )
                         )
                         (not (vl-some '(lambda (x) (equal (gro--it-loai-sl x) "GYAKUZU"))
                                       (gro--sl-cua (gro--it-stt a) bang)
                              )
                         )
                         (not (vl-some '(lambda (x) (equal (gro--it-loai-sl x) "HONZU"))
                                       (gro--sl-cua (gro--it-stt b) bang)
                              )
                         )
                         (<= (+ (length (gro--sl-cua (gro--it-stt a) bang))
                                (length (gro--sl-cua (gro--it-stt b) bang))
                                1
                             )
                             (gro--sl-toi-da)
                         )
                    )
                  (setq cap (cons (list (distance (gro--it-center a) (gro--it-center b)) a b) cap))
                )
              )
            )
          )
        )
      )
    )
  )
  (setq cap (vl-sort cap
                     '(lambda (x y)
                        (cond
                          ((/= (car x) (car y)) (< (car x) (car y)))
                          ((/= (gro--it-stt (cadr x)) (gro--it-stt (cadr y)))
                           (< (gro--it-stt (cadr x)) (gro--it-stt (cadr y)))
                          )
                          (t (< (gro--it-stt (caddr x)) (gro--it-stt (caddr y))))
                        )
                      )
            )
        da  nil
  )
  (foreach c cap
    (setq hon  (cadr c)
          gya  (caddr c)
          ps   (gro--it-stt hon)
          sstt (gro--it-stt gya)
    )
    (if (and (not (member ps da)) (not (member sstt da)))
      (progn
        (setq da    (cons ps (cons sstt da))
              bang  (mapcar '(lambda (bp) (if (= (car bp) sstt) (cons ps (cdr bp)) bp)) bang)
              bang  (cons (cons ps gya) bang)
              notes (vl-remove-if '(lambda (x) (= (gro--it-stt x) sstt)) notes)
        )
        (gro--princ (strcat "\n[DOI XUNG] Gop 2 dong t= Honzu #" (itoa ps) " + Gyakuzu #" (itoa sstt)
                       " thanh 1 text thong tin (muc 130)."
               )
        )
      )
    )
  )
  (list notes bang)
)

(defun gro--gc-kegaki-ma-p (codes)
  (if (and (or (member 65401 codes) (member 12465 codes)) (member 32218 codes)) T nil)
)

(defun gro--gc-gan-vao (gcs notes bang / out g h bb hop cg best best-d ung c cb cc d)
  (setq out nil
        ung (append (mapcar '(lambda (n) (cons (gro--it-stt n) n)) notes) bang)
  )
  (foreach g gcs
    (setq h         (gro--it-h g)
          bb        (gro--it-bbox g)
          cg        (gro--it-center g)
          best      nil
          best-d    1e99
    )
    (if (or (null h) (<= h 0)) (setq h 5.0))
    (if (null bb) (setq bb (list (car cg) (cadr cg) (car cg) (cadr cg))))
    (setq hop (list (- (nth 0 bb) (* 2.0 h)) (- (nth 1 bb) (* 2.0 h))
                    (+ (nth 2 bb) (* 2.0 h)) (+ (nth 3 bb) (* 2.0 h))
              )
    )
    (foreach c ung
      (setq cb (gro--it-bbox (cdr c))
            cc (gro--it-center (cdr c))
      )
      (if (null cb) (setq cb (list (car cc) (cadr cc) (car cc) (cadr cc))))
      (if (and (<= (nth 0 cb) (nth 2 hop)) (<= (nth 0 hop) (nth 2 cb))
               (<= (nth 1 cb) (nth 3 hop)) (<= (nth 1 hop) (nth 3 cb))
          )
        (progn
          (setq d (distance (list (car cg) (cadr cg)) (list (car cc) (cadr cc))))
          (if (or (null best) (< d best-d))
            (setq best   (car c)
                  best-d d
            )
          )
        )
      )
    )
    (if best (setq out (cons (cons best g) out)))
  )
  (reverse out)
)

(defun gro--gc-cua (stt / out p)
  (setq out nil)
  (foreach p gro--gc-gan
    (if (= (car p) stt) (setq out (cons (cdr p) out)))
  )
  (reverse out)
)

(defun gro--gc-ghi-chu-ma-p (codes e / jp c)
  (cond
    ((gro--gc-kegaki-ma-p codes) T)
    ((> (length codes) 40) nil)
    ((gro--ma-tu-codes codes) nil)
    (T
     (setq jp nil)
     (foreach c codes
       (if (or (and (>= c 12352) (<= c 40959)) (and (>= c 65377) (<= c 65439))) (setq jp T))
     )
     (or jp (and e (gro--chuoi-co-jp-p (gro--chuoi-goc e))))
    )
  )
)

(defun gro--ghi-chu-xdata (element dongphu / parts it tk s g da-keg out)
  (setq parts  nil
        da-keg nil
  )
  (foreach it (cons element dongphu)
    (if (gro--it-co-kegaki-p it) (setq da-keg T))
    (foreach tk (gro--tach-doan-jp (gro--chuoi-goc (gro--it-ename it)))
      (if (and (or (gro--gc-kegaki-ma-p (bg--codes tk)) (not (gro--doan-cau-truc-p tk)))
               (not (member tk parts)))
        (setq parts (append parts (list tk)))
      )
    )
  )
  (if (and da-keg (vl-some '(lambda (x) (gro--gc-kegaki-ma-p (bg--codes x))) parts))
    (setq da-keg nil)
  )
  (foreach g (gro--gc-cua (gro--it-stt element))
    (foreach tk (gro--tach-doan-jp (gro--chuoi-goc (gro--it-ename g)))
      (if (and (or (gro--gc-kegaki-ma-p (bg--codes tk)) (not (gro--doan-cau-truc-p tk)))
               (not (member tk parts)))
        (setq parts (append parts (list tk)))
      )
    )
  )
  (if da-keg
    (setq parts (cons "\\U+FF79\\U+FF76\\U+FF9E\\U+FF77\\U+7DDA" parts))
  )
  (setq out "")
  (foreach s parts
    (if (< (+ (strlen out) (strlen s)) 240)
      (setq out (if (= out "") s (strcat out "; " s)))
    )
  )
  out
)

(defun gro--chuoi-goc (e / ed s)
  (setq s "")
  (if (and e (setq ed (entget e)))
    (setq s (if (= (cdr (assoc 0 ed)) "MTEXT")
              (bg--mtext-strip (strcat (apply 'strcat (mapcar 'cdr (vl-remove-if-not '(lambda (x) (= (car x) 3)) ed)))
                                       (cond ((cdr (assoc 1 ed))) (""))))
              (cond ((cdr (assoc 1 ed))) (""))
            )
    )
  )
  s
)

(defun gro--tach-doan-jp (s / L uni out cur c)
  (setq L   (vl-string->list s)
        uni (bg--co-ma-lon L)
        out nil
        cur nil
  )
  (while L
    (setq c (car L))
    (cond
      ((and (= c 92) (equal (car (bg--drop L 1)) 85) (equal (car (bg--drop L 2)) 43) (bg--hex4 (bg--drop L 3)))
       (setq cur (append (reverse (list (nth 0 L) (nth 1 L) (nth 2 L) (nth 3 L) (nth 4 L) (nth 5 L) (nth 6 L))) cur)
             L   (bg--drop L 7))
      )
      ((and (not uni) (bg--sj-lead-p c) (cadr L))
       (if (and (= c 129) (= (cadr L) 64))
         (progn (if cur (setq out (cons (vl-list->string (reverse cur)) out))) (setq cur nil))
         (setq cur (cons (cadr L) (cons c cur)))
       )
       (setq L (cddr L))
      )
      ((or (<= c 127) (= c 12288))
       (if cur (setq out (cons (vl-list->string (reverse cur)) out)))
       (setq cur nil
             L   (cdr L))
      )
      (T (setq cur (cons c cur) L (cdr L)))
    )
  )
  (if cur (setq out (cons (vl-list->string (reverse cur)) out)))
  (reverse out)
)

(defun gro--doan-cau-truc-p (tk / ok c)
  (setq ok T)
  (foreach c (bg--codes tk)
    (if (not (or (member c '(26412 22259 36870 35023 26522 21508 20491 32068 13212 13213 26354 12370
                             65398 65394 65403 65399 12459 12452 12469 12461 38283 20808
                             12539 12289 12290 215 12288
                             65439 12444 176 186 730))
                 (and (>= c 65281) (<= c 65374))
                 (and (>= c 65377) (<= c 65381))))
      (setq ok nil)
    )
  )
  ok
)

(defun gro--chuoi-co-jp-p (s / L r c)
  (setq L (vl-string->list s) r nil)
  (if (not (bg--co-ma-lon L))
    (while (and L (not r))
      (setq c (car L))
      (cond
        ((and (>= c 161) (<= c 223)) (setq r T))
        ((and (bg--sj-lead-p c) (cadr L))
         (if (or (and (= c 130) (>= (cadr L) 159) (<= (cadr L) 241))
                 (and (= c 131) (>= (cadr L) 64) (<= (cadr L) 150))
                 (and (>= c 136) (<= c 159))
                 (and (>= c 224) (<= c 234)))
           (setq r T)
         )
         (setq L (cdr L))
        )
      )
      (setq L (cdr L))
    )
  )
  r
)

(defun gro--tam-khac-chu-p (tid notes bang / el nt kq)
  (setq el (vl-some '(lambda (n) (if (= (gro--it-stt n) tid) n nil)) notes))
  (if (and el (vl-symbol-value 'gro_net_khac_chu))
    (progn
      (setq nt (gro--ghi-chu-xdata el (gro--sl-cua tid bang)))
      (if (/= nt "")
        (progn
          (setq kq (vl-catch-all-apply 'gro_net_khac_chu (list nt)))
          (if (and kq (not (vl-catch-all-error-p kq))) T nil)
        )
        nil
      )
    )
    nil
  )
)

(defun gro--tam-xu-ly-sht-p (tid notes bang / el nt kq)
  (setq el (vl-some '(lambda (n) (if (= (gro--it-stt n) tid) n nil)) notes))
  (if (and el (vl-symbol-value 'gro_net_xu_ly_sht))
    (progn
      (setq nt (gro--ghi-chu-xdata el (gro--sl-cua tid bang)))
      (if (/= nt "")
        (progn
          (setq kq (vl-catch-all-apply 'gro_net_xu_ly_sht (list nt)))
          (if (and kq (not (vl-catch-all-error-p kq))) T nil)
        )
        nil
      )
    )
    nil
  )
)

(defun gro--ds-tam-xu-ly-sht (raw-tam-list notes bang / res s bg tid bg-str)
  (setq res nil)
  (if (vl-symbol-value 'gro_net_xu_ly_sht)
    (foreach s (reverse raw-tam-list)
      (setq bg     (car s)
            tid    (nth 4 s)
            bg-str (if (numberp bg) (itoa (fix bg)) (vl-princ-to-string bg))
      )
      (if (and bg tid (gro--tam-xu-ly-sht-p tid notes bang) (not (member bg-str res)))
        (setq res (cons bg-str res))
      )
    )
  )
  (reverse res)
)

(defun gro--text-kich-thuoc-p (codes / ok c)
  (setq ok (if (vl-some '(lambda (c) (or (and (>= c 48) (<= c 57)) (and (>= c 65296) (<= c 65305)))) codes) T nil))
  (foreach c codes
    (if (not (or (and (>= c 48) (<= c 57))
                 (and (>= c 65296) (<= c 65305))
                 (member c '(32 12288 46 44 45 43 47 40 41 42 61 64 126 120 88 215 176 177
                             966 934 1060 1092 8709 216 248 82 114 67 99 77 109 116 84))))
      (setq ok nil)
    )
  )
  ok
)

(defun gro--gan-co-xdata (ens co / e ed xd vals moi)
  (foreach e ens
    (if (and (= (type e) 'ENAME)
             (setq ed (entget e '("GRO_METADATA")))
             (assoc -3 ed)
             (setq xd (cdr (assoc "GRO_METADATA" (cdr (assoc -3 ed)))))
        )
      (progn
        (setq vals (mapcar 'cdr (vl-remove-if-not '(lambda (p) (= (car p) 1000)) xd)))
        (while (< (length vals) 4) (setq vals (append vals (list ""))))
        (if (not (vl-string-search co (nth 3 vals)))
          (progn
            (setq moi (if (= (nth 3 vals) "") co (strcat (nth 3 vals) ";" co)))
            (entmod (append (vl-remove-if '(lambda (p) (= (car p) -3)) ed)
                            (list (list -3 (list "GRO_METADATA"
                                                 (cons 1000 (nth 0 vals))
                                                 (cons 1000 (nth 1 vals))
                                                 (cons 1000 (nth 2 vals))
                                                 (cons 1000 moi))))))
          )
        )
      )
    )
  )
)

(defun gro--doi-text-khac-chu (kq-tk notes bang raw-tam-list / khungs ds-tam k ss i e ed lst net
                               n vao ds-bg s g geo bb tb cx cy bgs ens-bo bg-k tron cham ly ds-canh x
                               lst2 hinhs khoi-k x2 pre kt ds-kt bgx)
  (setq khungs (if kq-tk (car kq-tk) nil)
        ds-tam nil
        n      0
        ds-bg  nil
  )
  (if (null (vl-symbol-value 'gro_net_khac_chu))
    (setq khungs nil
          ds-bg  (list "KHONG_NET"))
  )
  (foreach k khungs
    (if (and (nth 5 k) (gro--tam-khac-chu-p (nth 2 k) notes bang))
      (setq ds-tam (cons k ds-tam))
    )
  )
  (if ds-tam
    (progn
      (setq lst     nil
            ens-bo  (append (mapcar 'gro--it-ename notes) (mapcar '(lambda (p) (gro--it-ename (cdr p))) bang))
            ss      (ssget "X" '((-4 . "<OR") (0 . "TEXT") (0 . "MTEXT") (-4 . "OR>")))
      )
      (if ss
        (progn
          (setq i 0)
          (while (< i (sslength ss))
            (setq e  (ssname ss i)
                  i  (1+ i)
                  ed (entget e '("GRO_CHUP_COPY"))
            )
            (if (and (not (gro--giay-p ed))
                     (not (and (assoc -3 ed) (assoc "GRO_CHUP_COPY" (cdr (assoc -3 ed)))))
                     (not (gro--layer-dau-ra-p e))
                     (not (wcmatch (strcase (cdr (assoc 8 ed))) "*_CHUP"))
                     (not (gro--bango-ent-p e))
                     (not (member e ens-bo))
                )
              (setq lst (cons e lst))
            )
          )
        )
      )
      (setq net (gro--mk-quet-net (apply 'append (mapcar '(lambda (k) (mapcar '(lambda (s) (nth 2 s)) (nth 5 k))) ds-tam))))
      (setq hinhs (apply 'append (mapcar '(lambda (k) (mapcar '(lambda (s) (nth 2 s)) (nth 5 k))) ds-tam))
            lst2  nil
            pre   nil)
      (foreach e lst
        (if (and (setq tb (gro--bbox e))
                 (vl-some '(lambda (hb) (gro--bb-giao-p tb hb)) hinhs)
            )
          (setq pre (cons (list e tb (bg--ent-codes e)) pre))
        )
      )
      (foreach x (reverse pre)
        (setq lst2 (cons (list (car x) (cadr x) (gro--text-kich-thuoc-p (caddr x))) lst2))
      )
      (setq lst2 (reverse lst2))
      (setq ds-canh nil)
      (foreach k ds-tam
        (setq vao    0
              bg-k   (gro--noi-ds (mapcar '(lambda (x) (rtos (car x) 2 0))
                                          (vl-remove-if-not '(lambda (x) (and (= (nth 4 x) (nth 2 k)) (numberp (car x))))
                                                            raw-tam-list))
                                  5)
              khoi-k (apply 'append (mapcar '(lambda (x) (if (listp (nth 6 x)) (nth 6 x) nil))
                                            (vl-remove-if-not '(lambda (x) (= (nth 4 x) (nth 2 k))) raw-tam-list)))
        )
        (foreach s (nth 5 k)
          (setq bb  (nth 2 s)
                g   (gro--hinh-tam-doan net bb)
                geo (if (nth 1 g) (gro--mk-geo bb (nth 0 g) (nth 1 g) (nth 2 g)) nil)
          )
          (foreach x2 lst2
            (setq e  (car x2)
                  tb (cadr x2)
                  kt (caddr x2))
            (if (and (entget e)
                     (/= (strcase (cdr (assoc 8 (entget e)))) "3-KEGAKI")
                     (gro--bb-giao-p tb bb)
                )
              (progn
                (setq cx (/ (+ (car tb) (caddr tb)) 2.0)
                      cy (/ (+ (cadr tb) (cadddr tb)) 2.0)
                )
                (if (and (>= cx (car bb)) (<= cx (caddr bb)) (>= cy (cadr bb)) (<= cy (cadddr bb))
                         (or (null geo) (gro--trong-thit-p cx cy geo))
                    )
                  (progn
                    (setq tron (and (>= (car tb) (- (car bb) 0.5)) (>= (cadr tb) (- (cadr bb) 0.5))
                                    (<= (caddr tb) (+ (caddr bb) 0.5)) (<= (cadddr tb) (+ (cadddr bb) 0.5)))
                          cham nil
                    )
                    (foreach x (nth 1 s)
                      (if (and (not cham) (= (type x) 'ENAME) (entget x) (gro--cham-that-p x tb))
                        (setq cham T)
                      )
                    )
                    (gro--chuyen-layer e "3-KEGAKI" T)
                    (setq n   (1+ n)
                          vao (1+ vao)
                          gro--ds-text-khac (cons e gro--ds-text-khac))
                    (if (or (not tron) cham)
                      (setq ly      (cond ((and (not tron) cham) "nam mot phan NGOAI hinh va CHAM net cat 0-KAKOU")
                                          ((not tron) "nam mot phan NGOAI hinh")
                                          (t "CHAM net cat 0-KAKOU trong hinh"))
                            ds-canh (cons (list bg-k (bg--codes-str (bg--ent-codes e)) ly) ds-canh)
                      )
                    )
                    (if kt
                      (setq ds-kt (cons (list bg-k (bg--codes-str (bg--ent-codes e))) ds-kt))
                    )
                    (if kt (gro--gan-co-xdata khoi-k "KC_NGHI_KT"))
                    (if (not tron) (gro--gan-co-xdata khoi-k "KC_NGOAI_HINH"))
                    (if cham (gro--gan-co-xdata khoi-k "KC_CHAM_NET"))
                  )
                )
              )
            )
          )
        )
        (if (> vao 0)
          (foreach s (vl-remove-if-not '(lambda (x) (= (nth 4 x) (nth 2 k))) raw-tam-list)
            (if (numberp (car s)) (setq ds-bg (cons (rtos (car s) 2 0) ds-bg)))
          )
        )
      )
      (gro--princ (strcat "\n[GRO] Tam khac chu (ghi chu dich ra \"khac chu\"): " (itoa (length ds-tam)) " tam - doi "
                     (itoa n) " text trong hinh sang 3-KEGAKI (muc 156)."))
      (foreach x (reverse ds-canh)
        (gro--princ (strcat "\n  !!! Khac chu bango " (car x) ": text [" (cadr x) "] " (caddr x)
                       " - da doi sang 3-KEGAKI, KIEM TRA LAI vi tri chu (muc 189)."))
      )
      (foreach bgx (gro--remove-duplicates (reverse (mapcar 'car ds-kt)))
        (setq ly (vl-remove-if-not '(lambda (x) (= (car x) bgx)) (reverse ds-kt)))
        (gro--princ (strcat "\n  !!! Khac chu bango " bgx ": " (itoa (length ly)) " text GIONG TEXT KICH THUOC ["
                       (gro--noi-ds (gro--remove-duplicates (mapcar 'cadr ly)) 10)
                       "] (vat mep C / ban kinh R ...) - da doi sang 3-KEGAKI, NGHI VAN: kiem tra (muc 233)."))
      )
    )
  )
  (if (equal ds-bg (list "KHONG_NET"))
    (progn
      (gro--princ "\n[GRO] Bo qua doi text khac chu: GROTOOL.dll chua co ham gro_net_khac_chu (cap nhat DLL).")
      (setq ds-bg nil)
    )
  )
  (if (and ds-tam (> n 0))
    (strcat "Khac chu: doi " (itoa n) " text trong hinh sang 3-KEGAKI - bango "
            (gro--noi-ds (reverse ds-bg) 15)
            (if ds-canh
              (strcat "\n!!! Khac chu: " (itoa (length ds-canh))
                      " text nam mot phan ngoai hinh / cham net cat 0-KAKOU - kiem tra: bango "
                      (gro--noi-ds (gro--remove-duplicates (reverse (mapcar 'car ds-canh))) 15))
              ""
            )
            (if ds-kt
              (strcat "\n!!! Khac chu: " (itoa (length ds-kt))
                      " text giong kich thuoc (nghi van) - kiem tra: bango "
                      (gro--noi-ds (gro--remove-duplicates (reverse (mapcar 'car ds-kt))) 15))
              ""
            ))
    (if ds-tam
      (strcat "!!! Tam khac chu (" (itoa (length ds-tam)) " tam) khong co text nao trong hinh de doi sang 3-KEGAKI.")
      nil
    )
  )
)


(defun gro--kiem-tra-trung-loai-sl (notes bang / errs n stt dp codes n-hon n-gyak it-loai)
  (setq errs nil)
  (foreach n notes
    (setq stt    (gro--it-stt n)
          dp     (gro--sl-cua stt bang)
          n-hon  0
          n-gyak 0
    )
    (setq codes (gro--it-codes n))
    (cond
      ((or (bg--chua codes '(26412 22259))
           (and (member 26412 codes) (null (gro--tim-sl (list (car (member 26412 codes))))))
       )
       (setq n-hon (1+ n-hon))
      )
      ((gro--gyaku-p codes) (setq n-gyak (1+ n-gyak)))
    )
    (foreach d dp
      (setq it-loai (gro--it-loai-sl d))
      (cond
        ((equal it-loai "HONZU") (setq n-hon (1+ n-hon)))
        ((equal it-loai "GYAKUZU") (setq n-gyak (1+ n-gyak)))
      )
    )
    (if (>= n-hon 2)
      (setq errs (cons (list n dp "HONZU" n-hon) errs))
    )
    (if (>= n-gyak 2)
      (setq errs (cons (list n dp "GYAKUZU" n-gyak) errs))
    )
  )
  (reverse errs)
)

(defun gro--bao-canh-bao-trung-sl (errs / msg n dp loai cnt bb p1 p2 p3 p4 cl-all)
  (if (and errs (> (length errs) 0))
    (progn
      (gro--princ "\n===========================================================================")
      (gro--princ (strcat "\n*** CANH BAO: Phat hien " (itoa (length errs)) " cum text co tu 2 so luong tro len cung loai!"))
      (foreach it errs
        (setq n    (nth 0 it)
              dp   (nth 1 it)
              loai (nth 2 it)
              cnt  (nth 3 it)
        )
        (gro--princ (strcat "\n  [!] Ghi chu: [" (bg--codes-str (gro--it-codes n)) "] tai ("
                       (rtos (gro--it-x n) 2 1) ", " (rtos (gro--it-y n) 2 1) ")"
                       " -> Co " (itoa cnt) " dong " loai ":"
               )
        )
        (foreach d dp
          (gro--princ (strcat "\n      + [" (bg--codes-str (gro--it-codes d)) "]"))
        )
      )
      (gro--princ "\n===========================================================================\n")

      (setq msg (strcat "CANH BAO XUNG DOT SO LUONG:\n\n"
                        "Phat hien " (itoa (length errs)) " cum text xuat hien tu 2 so luong deu la HONZU hoac GYAKUZU!\n\n"
                )
      )
      (foreach it errs
        (setq n    (nth 0 it)
              loai (nth 2 it)
              cnt  (nth 3 it)
        )
        (setq msg (strcat msg
                          "- [" (bg--codes-str (gro--it-codes n)) "]: co "
                          (itoa cnt) " dong " loai "\n"
                  )
        )
      )
      (setq msg (strcat msg "\n(Da khoanh khung chu nhat mau DO tren layer CANH_BAO_SO_LUONG de de quan sat!)"))
      (gro--alert msg)

      (setvar "CLAYER" "0")
      (if (null (tblsearch "LAYER" "CANH_BAO_SO_LUONG"))
        (entmake '((0 . "LAYER") (100 . "AcDbSymbolTableRecord") (100 . "AcDbLayerTableRecord")
                   (2 . "CANH_BAO_SO_LUONG") (70 . 0) (62 . 1) (6 . "Continuous") (290 . 0)))
      )
      (gro--tat-plot-layer "CANH_BAO_SO_LUONG")
      (foreach it errs
        (setq n      (nth 0 it)
              dp     (nth 1 it)
              cl-all (cons (gro--it-bbox n) (mapcar 'gro--it-bbox dp))
              bb     (gro--bbox-gop cl-all)
        )
        (if bb
          (progn
            (setq p1 (list (- (nth 0 bb) 15.0) (- (nth 1 bb) 15.0))
                  p2 (list (+ (nth 2 bb) 15.0) (- (nth 1 bb) 15.0))
                  p3 (list (+ (nth 2 bb) 15.0) (+ (nth 3 bb) 15.0))
                  p4 (list (- (nth 0 bb) 15.0) (+ (nth 3 bb) 15.0))
            )
            (entmake
              (list
                '(0 . "LWPOLYLINE")
                '(100 . "AcDbEntity")
                '(8 . "CANH_BAO_SO_LUONG")
                '(62 . 1)
                '(100 . "AcDbPolyline")
                '(90 . 4)
                '(70 . 1)
                (cons 10 p1)
                (cons 10 p2)
                (cons 10 p3)
                (cons 10 p4)
              )
            )
          )
        )
      )
    )
  )
)

(defun gro--pl-dinh (e / d typ out v vd p x) 
  (setq d   (entget e)
        typ (cdr (assoc 0 d))
        out nil
  )
  (cond 
    ((= typ "LWPOLYLINE")
     (foreach x d 
       (if (= 10 (car x)) 
         (setq out (cons (list (cadr x) (caddr x)) out))
       )
     )
     (setq out (reverse out))
    )
    ((= typ "POLYLINE")
     (setq v (entnext e))
     (while 
       (and v 
            (setq vd (entget v))
            (= "VERTEX" (cdr (assoc 0 vd)))
       )
       (setq p   (cdr (assoc 10 vd))
             out (cons (list (car p) (cadr p)) out)
             v   (entnext v)
       )
     )
     (setq out (reverse out))
    )
  )
  (if (and out (>= (length out) 3)) out)
)

(defun gro--trong-vung (p poly / x y n i a b ax ay bx by ka kb trong) 
  (setq x     (car p)
        y     (cadr p)
        n     (length poly)
        i     0
        trong nil
  )
  (while (< i n) 
    (setq a  (nth i poly)
          b  (nth (rem (1+ i) n) poly)
          ax (car a)
          ay (cadr a)
          bx (car b)
          by (cadr b)
          ka (> ay y)
          kb (> by y)
    )
    (if 
      (and (or (and ka (not kb)) (and kb (not ka))) 
           (< x (+ ax (/ (* (- bx ax) (- y ay)) (- by ay))))
      )
      (setq trong (not trong))
    )
    (setq i (1+ i))
  )
  trong
)

(defun gro--so-luong (codes dongphu / sl n d sl-chinh) 
  (cond 
    (dongphu
     (setq sl nil)
     (foreach d dongphu 
       (setq n  (cond ((car (gro--tim-sl (bg--so-ascii (gro--it-codes d)))))
                      ((not (gro--co-fb-p (bg--so-ascii (gro--it-codes d))))
                       (gro--tim-nhan (bg--so-ascii (gro--it-codes d)))))
             sl (cons n sl)
       )
     )
     (setq sl-chinh (cond ((gro--tim-sl codes)) ((setq n (gro--tim-nhan codes)) (list n))))
     (if (and sl-chinh 
              (= (length dongphu) 1) 
              (or (member 26412 codes) (bg--chua codes '(26412 22259)))
         ) 
       (setq sl (append sl (reverse sl-chinh)))
     )
     (list 1 (reverse sl))
    )
    ((setq sl (gro--tim-sl codes)) (list 2 sl))
    ((setq n (gro--tim-nhan codes)) (list 3 (list n)))
    (t (list 4 (list nil)))
  )
)

(defun gro--vung-bbox (poly / xs ys) 
  (setq xs (mapcar 'car poly)
        ys (mapcar 'cadr poly)
  )
  (list (apply 'min xs) (apply 'min ys) (apply 'max xs) (apply 'max ys))
)

(defun gro--bbox-dt (bb) 
  (* (- (nth 2 bb) (nth 0 bb)) (- (nth 3 bb) (nth 1 bb)))
)

(defun gro--pl-kin-p (d / f) 
  (setq f (cdr (assoc 70 d)))
  (and f (= 1 (logand 1 f)))
)

(defun gro--pl-gon (poly / a b) 
  (setq a (car poly)
        b (last poly)
  )
  (if 
    (and (> (length poly) 1) 
         (equal (car a) (car b) 1e-6)
         (equal (cadr a) (cadr b) 1e-6)
    )
    (reverse (cdr (reverse poly)))
    poly
  )
)

(defun gro--khung-ve-layer0 (ssv khungs lay-goc / n i e ed lt ss)
  (setq n 0)
  (if ssv
    (progn
      (setq i 0)
      (while (setq e (ssname ssv i))
        (setq gro--ds-khung-bo (cons e gro--ds-khung-bo))
        (if (gro--doi-layer0-giu-net e) (setq n (1+ n)))
        (setq i (1+ i))
      )
    )
  )
  (if (and lay-goc khungs (tblsearch "LAYER" lay-goc))
    (progn
      (setq ss (gro--quet-cp-layer khungs lay-goc))
      (if ss
        (progn
          (setq i 0)
          (while (setq e (ssname ss i))
            (setq ed (entget e)
                  lt (gro--lt-thuc ed lay-goc)
            )
            (if (and (member (cdr (assoc 0 ed)) '("LWPOLYLINE" "POLYLINE"))
                     (gro--pl-kin-p ed)
                     (not (member (strcase lt) '("CONTINUOUS" "CENTER1")))
                     (gro--doi-layer0-giu-net e))
              (setq n                (1+ n)
                    gro--ds-khung-bo (cons e gro--ds-khung-bo)
              )
            )
            (setq i (1+ i))
          )
        )
      )
    )
  )
  n
)

(defun gro--lt-thuc (ed lay / lt)
  (setq lt (cdr (assoc 6 ed)))
  (if (or (null lt) (= (strcase lt) "BYLAYER"))
    (setq lt (cdr (assoc 6 (tblsearch "LAYER" (cdr (assoc 8 ed))))))
  )
  (if lt lt "Continuous")
)

(defun gro--doi-layer0-giu-net (e / ed lay lt c)
  (setq ed  (entget e)
        lay (cdr (assoc 8 ed))
  )
  (if (and lay (/= lay "0"))
    (progn
      (setq lt (gro--lt-thuc ed lay)
            c  (cdr (assoc 62 ed))
      )
      (if (or (null c) (= c 256))
        (setq c (abs (cdr (assoc 62 (tblsearch "LAYER" lay)))))
      )
      (setq ed (subst (cons 8 "0") (assoc 8 ed) ed))
      (setq ed (if (assoc 6 ed) (subst (cons 6 lt) (assoc 6 ed) ed) (append ed (list (cons 6 lt)))))
      (setq ed (if (assoc 62 ed) (subst (cons 62 c) (assoc 62 ed) ed) (append ed (list (cons 62 c)))))
      (entmod ed)
      T
    )
    nil
  )
)

(defun gro--doc-vung (ss chi-4 / i e d poly out b-kin b-dinh b-ngh) 
  (setq i      0
        out    nil
        b-kin  0
        b-dinh 0
        b-ngh  0
  )
  (while (setq e (ssname ss i)) 
    (setq d    (entget e)
          poly (gro--pl-dinh e)
    )
    (cond 
      ((null poly) (setq b-dinh (1+ b-dinh)))
      ((not (gro--oz-p d)) (setq b-ngh (1+ b-ngh)))
      ((not (gro--pl-kin-p d)) (setq b-kin (1+ b-kin)))
      (t
       (setq poly (gro--pl-gon poly))
       (if (if chi-4 (= 4 (length poly)) (>= (length poly) 3)) 
         (setq out (cons (list poly (gro--vung-bbox poly)) out))
         (setq b-dinh (1+ b-dinh))
       )
      )
    )
    (setq i (1+ i))
  )
  (list (reverse out) (+ b-kin b-dinh b-ngh) (list b-kin b-dinh b-ngh))
)

(defun gro--in-pl-bo (lydo chi-4) 
  (if (> (apply '+ lydo) 0) 
    (gro--princ 
      (strcat "\n   (bo qua: " 
              (itoa (nth 0 lydo))
              " polyline KHONG KIN, "
              (itoa (nth 1 lydo))
              (if chi-4 " khong phai 4 dinh, " " duoi 3 dinh, ")
              (itoa (nth 2 lydo))
              " khong nam phang theo Z)"
      )
    )
  )
  (princ)
)

(defun gro--quet-cp (vungs / tat v pts j kq ss i e) 
  (setq tat (ssadd))
  (foreach v vungs 
    (setq pts nil)
    (foreach j (car v) 
      (setq pts (cons (trans (list (car j) (cadr j) 0.0) 0 1) pts))
    )
    (setq kq (vl-catch-all-apply 
               'ssget
               (list "_CP" 
                     (reverse pts)
                     '((-4 . "<OR") (0 . "TEXT") (0 . "MTEXT") (-4 . "OR>"))
               )
             )
          ss (if (vl-catch-all-error-p kq) nil kq)
    )
    (if ss 
      (progn 
        (setq i 0)
        (while (setq e (ssname ss i)) 
          (ssadd e tat)
          (setq i (1+ i))
        )
      )
    )
  )
  (if (> (sslength tat) 0) tat)
)

(defun gro--quet-cp-layer (vungs lay / tat v pts j kq ss i e) 
  (setq tat (ssadd))
  (foreach v vungs 
    (setq pts nil)
    (foreach j (car v) 
      (setq pts (cons (trans (list (car j) (cadr j) 0.0) 0 1) pts))
    )
    (setq kq (vl-catch-all-apply 
               'ssget
               (list "_CP" 
                     (reverse pts)
                     (list (cons 8 lay))
               )
             )
          ss (if (vl-catch-all-error-p kq) nil kq)
    )
    (if ss 
      (progn 
        (setq i 0)
        (while (setq e (ssname ss i)) 
          (ssadd e tat)
          (setq i (1+ i))
        )
      )
    )
  )
  (if (> (sslength tat) 0) tat)
)


(defun gro--overkill-nhom (ss / i e ed loai k nhom o ss2 xoa cmd)
  (setq i 0)
  (while (and ss (setq e (ssname ss i)))
    (setq ed   (entget e)
          loai (cdr (assoc 0 ed))
    )
    (if (member loai '("LINE" "ARC" "CIRCLE" "LWPOLYLINE" "POLYLINE" "ELLIPSE" "SPLINE"))
      (progn
        (setq k (strcat loai "|" (cdr (assoc 8 ed)) "|"
                        (itoa (cond ((cdr (assoc 62 ed))) (256))) "|"
                        (strcase (cond ((cdr (assoc 6 ed))) ("BYLAYER")))
                )
        )
        (if (setq o (assoc k nhom))
          (setq nhom (subst (cons k (cons e (cdr o))) o nhom))
          (setq nhom (cons (list k e) nhom))
        )
      )
    )
    (setq i (1+ i))
  )
  (setq xoa 0
        cmd (getvar "CMDECHO")
  )
  (setvar "CMDECHO" 0)
  (foreach o nhom
    (if (> (length (cdr o)) 1)
      (progn
        (setq ss2 (ssadd))
        (foreach e (cdr o) (ssadd e ss2))
        (vl-catch-all-apply 'vl-cmdf (list "_.-OVERKILL" ss2 "" "_Endtoend" "_No" ""))
        (foreach e (cdr o) (if (null (entget e)) (setq xoa (1+ xoa))))
      )
    )
  )
  (setvar "CMDECHO" cmd)
  xoa
)

(defun gro--sap-vung (vungs hmax / items i h hmin tol ds row rowtop tagged it v)
  (setq items nil
        i     0
        hmin  nil
  )
  (foreach v vungs
    (setq h (- (nth 3 (cadr v)) (nth 1 (cadr v))))
    (if (and (> h 0.0) (or (null hmin) (< h hmin))) (setq hmin h))
    (setq items (cons (list i (nth 0 (cadr v)) (nth 3 (cadr v)) v) items)
          i     (1+ i)
    )
  )
  (setq tol (if hmin (* 0.5 hmin) 0.0)
        ds  (vl-sort (reverse items)
                     '(lambda (a b)
                        (if (/= (nth 2 a) (nth 2 b))
                          (> (nth 2 a) (nth 2 b))
                          (< (nth 0 a) (nth 0 b))
                        )
                      )
            )
        row    -1
        rowtop nil
        tagged nil
  )
  (foreach it ds
    (if (or (null rowtop) (< (nth 2 it) (- rowtop tol)))
      (setq row    (1+ row)
            rowtop (nth 2 it)
      )
    )
    (setq tagged (cons (cons row it) tagged))
  )
  (setq tagged (vl-sort tagged
                        '(lambda (a b)
                           (cond
                             ((/= (car a) (car b)) (< (car a) (car b)))
                             ((/= (nth 1 (cdr a)) (nth 1 (cdr b))) (< (nth 1 (cdr a)) (nth 1 (cdr b))))
                             (T (< (nth 0 (cdr a)) (nth 0 (cdr b))))
                           )
                         )
              )
  )
  (mapcar '(lambda (x) (nth 3 (cdr x))) tagged)
)

(defun gro--vung-chua (p vungs / i best bestdt dt bb v) 
  (setq i    0
        best nil
  )
  (foreach v vungs 
    (setq bb (cadr v))
    (if 
      (and (>= (car p) (nth 0 bb)) 
           (<= (car p) (nth 2 bb))
           (>= (cadr p) (nth 1 bb))
           (<= (cadr p) (nth 3 bb))
           (gro--trong-vung p (car v))
      )
      (progn 
        (setq dt (gro--bbox-dt bb))
        (if (or (null best) (< dt bestdt)) 
          (setq best   i
                bestdt dt
          )
        )
      )
    )
    (setq i (1+ i))
  )
  best
)

(defun gro--vung-giao (bb vungs / i best bestgd gd v) 
  (setq i      0
        best   nil
        bestgd -1.0
  )
  (foreach v vungs 
    (if (gro--bb-giao-p bb (cadr v)) 
      (progn 
        (setq gd (gro--bb-giao-dt bb (cadr v)))
        (if (or (null best) (> gd (+ bestgd 1e-6)))
          (setq best   i
                bestgd gd
          )
        )
      )
    )
    (setq i (1+ i))
  )
  best
)

(defun gro--vung-cua (p bb vungs / r) 
  (setq r (gro--vung-chua p vungs))
  (if r 
    r
    (if bb (gro--vung-giao bb vungs))
  )
)

(defun gro--tim-vung (lay khungs / ss kq vungs out v) 
  (setq gro--vung-bo 0)
  (setq ss (ssget "_X" 
                  (list '(-4 . "<OR") 
                        '(0 . "LWPOLYLINE")
                        '(0 . "POLYLINE")
                        '(-4 . "OR>")
                        (cons 8 lay)
                  )
           )
  )
  (if (null ss) 
    nil
    (progn 
      (setq kq    (gro--doc-vung ss nil)
            vungs (nth 0 kq)
            out   nil
      )
      (foreach v vungs 
        (if (or (null khungs) (gro--khung-cua-vung (cadr v) khungs)) 
          (setq out (cons v out))
          (setq gro--vung-bo (1+ gro--vung-bo))
        )
      )
      (if out (gro--sap-vung (reverse out) 1.0))
    )
  )
)

(defun gro--bb-giao-dt (a b / w h) 
  (setq w (- (min (nth 2 a) (nth 2 b)) (max (nth 0 a) (nth 0 b)))
        h (- (min (nth 3 a) (nth 3 b)) (max (nth 1 a) (nth 1 b)))
  )
  (if (and (> w 0.0) (> h 0.0)) (* w h) 0.0)
)

(defun gro--bb-trung-p (a b) 
  (and (equal (nth 0 a) (nth 0 b) 1e-6) 
       (equal (nth 1 a) (nth 1 b) 1e-6)
       (equal (nth 2 a) (nth 2 b) 1e-6)
       (equal (nth 3 a) (nth 3 b) 1e-6)
  )
)

(defun gro--la-khung-pham-vi-p (e / ed bb)
  (or (member e gro--ds-khung-bo)
      (and gro--hop-khung-bo
           (setq ed (entget e))
           (member (cdr (assoc 0 ed)) '("LWPOLYLINE" "POLYLINE"))
           (setq bb (gro--bbox e))
           (vl-some '(lambda (k)
                       (and k
                            (equal (nth 0 k) (nth 0 bb) 0.5) (equal (nth 1 k) (nth 1 bb) 0.5)
                            (equal (nth 2 k) (nth 2 bb) 0.5) (equal (nth 3 k) (nth 3 bb) 0.5)
                       )
                     )
                    gro--hop-khung-bo
           )
      )
  )
)

(defun gro--khung-cua-vung (vbb khungs / i best bestdt bestgi gi kb dt k) 
  (setq i    0
        best nil
  )
  (foreach k khungs 
    (setq kb (cadr k))
    (if 
      (and (>= (nth 0 vbb) (nth 0 kb)) 
           (<= (nth 2 vbb) (nth 2 kb))
           (>= (nth 1 vbb) (nth 1 kb))
           (<= (nth 3 vbb) (nth 3 kb))
           (not (gro--bb-trung-p vbb kb))
      )
      (progn 
        (setq dt (gro--bbox-dt kb))
        (if (or (null best) (< dt bestdt)) 
          (setq best   i
                bestdt dt
          )
        )
      )
    )
    (setq i (1+ i))
  )
  (if (null best) 
    (progn 
      (setq i      0
            bestgi 0.0
      )
      (foreach k khungs 
        (setq kb (cadr k)
              gi (gro--bb-giao-dt vbb kb)
        )
        (if (and (> gi bestgi) (not (gro--bb-trung-p vbb kb))) 
          (setq best   i
                bestgi gi
          )
        )
        (setq i (1+ i))
      )
    )
  )
  best
)

(defun gro--nhom-vung (khungs vungs / out i v k) 
  (if (null khungs) 
    vungs
    (progn 
      (setq out nil
            i   0
      )
      (foreach k khungs 
        (foreach v vungs 
          (if (equal i (gro--khung-cua-vung (cadr v) khungs)) 
            (setq out (cons v out))
          )
        )
        (setq out (cons k out)
              i   (1+ i)
        )
      )
      (reverse out)
    )
  )
)

(defun gro--sap-theo-vung (notes vungs hmax / nhom ngoai i vi out cua kq nv nt p v 
                           tin
                          ) 
  (setq nhom  nil
        ngoai nil
        i     0
        nv    (length vungs)
  )
  (foreach v vungs 
    (setq nhom (cons (cons i nil) nhom)
          i    (1+ i)
    )
  )
  (setq nhom (reverse nhom))
  (foreach nt notes 
    (setq vi (gro--vung-cua (gro--it-pt nt) (gro--it-bbox nt) vungs))
    (if vi 
      (setq nhom (subst (cons vi (cons nt (cdr (assoc vi nhom)))) 
                        (assoc vi nhom)
                        nhom
                 )
      )
      (setq ngoai (cons nt ngoai))
    )
  )
  (setq out nil
        i   0
  )
  (foreach v vungs 
    (setq cua (reverse (cdr (assoc i nhom))))
    (if cua 
      (progn 
        (setq kq (gro--sap-xep cua hmax))
        (foreach p (nth 0 kq) 
          (setq out (cons (cons i (cdr p)) out))
        )
        (setq tin (cons (list i (length cua) (nth 3 kq) (nth 1 kq) (nth 2 kq)) 
                        tin
                  )
        )
      )
    )
    (setq i (1+ i))
  )
  (setq ngoai (reverse ngoai))
  (if ngoai 
    (progn 
      (setq kq (gro--sap-xep ngoai hmax))
      (foreach p (nth 0 kq) 
        (setq out (cons (cons nv (cdr p)) out))
      )
    )
  )
  (list (reverse out) ngoai (reverse tin))
)

(defun gro--bbox (e / o mn mx) 
  (setq o (vl-catch-all-apply 'vlax-ename->vla-object (list e)))
  (if 
    (and (not (vl-catch-all-error-p o)) 
         (vlax-method-applicable-p o 'getboundingbox)
         (not 
           (vl-catch-all-error-p 
             (vl-catch-all-apply 'vla-getboundingbox (list o 'mn 'mx))
           )
         )
    )
    (progn 
      (setq mn (vlax-safearray->list mn)
            mx (vlax-safearray->list mx)
      )
      (list (car mn) (cadr mn) (car mx) (cadr mx))
    )
  )
)

(defun gro--bbox-gop (lst / r b) 
  (foreach b lst 
    (if b 
      (if r 
        (setq r (list (min (nth 0 r) (nth 0 b)) 
                      (min (nth 1 r) (nth 1 b))
                      (max (nth 2 r) (nth 2 b))
                      (max (nth 3 r) (nth 3 b))
                )
        )
        (setq r b)
      )
    )
  )
  r
)

(defun gro--bbox-dich (bb dx dy) 
  (list (+ (nth 0 bb) dx) 
        (+ (nth 1 bb) dy)
        (+ (nth 2 bb) dx)
        (+ (nth 3 bb) dy)
  )
)

(defun gro--ho-bango (h) (* h 0.2))

(defun gro--so-buoc-truot () 5)

(defun gro--truot (ax ay bx by n canh z acc / i f) 
  (setq i 0)
  (while (< i n) 
    (setq f   (if (< n 2) 0.0 (/ (float i) (float (1- n))))
          acc (cons 
                (cons 
                  (list (+ ax (* f (- bx ax))) 
                        (+ ay (* f (- by ay)))
                        z
                  )
                  canh
                )
                acc
              )
          i   (1+ i)
    )
  )
  acc
)

(defun gro--sap-tu-giua (lst / n c out i j) 
  (setq n   (length lst)
        c   (fix (/ n 2))
        out (list (nth c lst))
        i   1
  )
  (while (and (< (length out) n) (<= i n)) 
    (setq j (- c i))
    (if (and (>= j 0) (< (length out) n)) 
      (setq out (append out (list (nth j lst))))
    )
    (setq j (+ c i))
    (if (and (< j n) (< (length out) n)) 
      (setq out (append out (list (nth j lst))))
    )
    (setq i (1+ i))
  )
  out
)

(defun gro--vi-tri-bango (cum kbb p ho / px py z dx1 dy1 dx2 dy2 bw bh tx1 ty1 tx2 
                          ty2 n x0 x1 yhi l0 l1 l2 l3
                         ) 
  (setq px  (car p)
        py  (cadr p)
        z   (if (caddr p) (caddr p) 0.0)
        dx1 (- (nth 0 kbb) px)
        dy1 (- (nth 1 kbb) py)
        dx2 (- (nth 2 kbb) px)
        dy2 (- (nth 3 kbb) py)
        bw  (- dx2 dx1)
        bh  (- dy2 dy1)
        tx1 (- (nth 0 cum) ho)
        ty1 (- (nth 1 cum) ho)
        tx2 (+ (nth 2 cum) ho)
        ty2 (+ (nth 3 cum) ho)
        n   (gro--so-buoc-truot)
        x0  tx1
        x1  (max tx1 (- tx2 bw))
        yhi (max ty1 (- ty2 bh))
  )
  (setq l0 (gro--sap-tu-giua
             (reverse 
               (gro--truot 
                 (- x0 dx1)
                 (- ty2 dy1)
                 (- x1 dx1)
                 (- ty2 dy1)
                 n
                 0
                 z
                 nil
               )
             )
           )
        l1 (gro--sap-tu-giua
             (reverse 
               (gro--truot 
                 (- x0 dx1)
                 (- ty1 dy2)
                 (- x1 dx1)
                 (- ty1 dy2)
                 n
                 1
                 z
                 nil
               )
             )
           )
        l2 (gro--sap-tu-giua
             (reverse 
               (gro--truot 
                 (- tx1 dx2)
                 (- yhi dy1)
                 (- tx1 dx2)
                 (- ty1 dy1)
                 n
                 2
                 z
                 nil
               )
             )
           )
        l3 (gro--sap-tu-giua
             (reverse 
               (gro--truot 
                 (- tx2 dx1)
                 (- yhi dy1)
                 (- tx2 dx1)
                 (- ty1 dy1)
                 n
                 3
                 z
                 nil
               )
             )
           )
  )
  (append (list (car l0) (car l1) (car l2) (car l3))
          (cdr l0)
          (cdr l1)
          (cdr l2)
          (cdr l3)
  )
)

(defun gro--dau-canh (ds canh / r q) 
  (foreach q ds 
    (if (and (null r) (= (cdr q) canh)) (setq r q))
  )
  r
)

(defun gro--ten-canh (i) 
  (nth i '("tren" "duoi" "trai" "phai" "cot trai"))
)

(defun gro--bb-giao-p (a b) 
  (and (<= (nth 0 a) (nth 2 b)) 
       (<= (nth 0 b) (nth 2 a))
       (<= (nth 1 a) (nth 3 b))
       (<= (nth 1 b) (nth 3 a))
  )
)

(defun gro--doan-cat-hop-p (p1 p2 bb / x1 y1 dx dy t0 t1 ok ps qs i p q r) 
  (setq x1 (car p1)
        y1 (cadr p1)
        dx (- (car p2) x1)
        dy (- (cadr p2) y1)
        t0 0.0
        t1 1.0
        ok T
        ps (list (- dx) dx (- dy) dy)
        qs (list (- x1 (nth 0 bb)) 
                 (- (nth 2 bb) x1)
                 (- y1 (nth 1 bb))
                 (- (nth 3 bb) y1)
           )
        i  0
  )
  (while (and ok (< i 4)) 
    (setq p (nth i ps)
          q (nth i qs)
    )
    (if (equal p 0.0 1e-12) 
      (if (< q 0.0) (setq ok nil))
      (progn 
        (setq r (/ q p))
        (if (< p 0.0) 
          (if (> r t1) (setq ok nil) (if (> r t0) (setq t0 r)))
          (if (< r t0) (setq ok nil) (if (< r t1) (setq t1 r)))
        )
      )
    )
    (setq i (1+ i))
  )
  ok
)

(defun gro--cung-cat-hop-p (p1 p2 b bb n / m a2 b2) 
  (if (or (<= n 0) (equal b 0.0 1e-9)) 
    (gro--doan-cat-hop-p p1 p2 bb)
    (progn 
      (setq m  (list 
                 (+ (/ (+ (car p1) (car p2)) 2.0) 
                    (* (- (cadr p2) (cadr p1)) b 0.5)
                 )
                 (- (/ (+ (cadr p1) (cadr p2)) 2.0) 
                    (* (- (car p2) (car p1)) b 0.5)
                 )
               )
            a2 (/ (atan b) 2.0)
            b2 (/ (sin a2) (cos a2))
      )
      (or (gro--cung-cat-hop-p p1 m b2 bb (1- n)) 
          (gro--cung-cat-hop-p m p2 b2 bb (1- n))
      )
    )
  )
)

(defun gro--oz-p (d / z) 
  (setq z (cdr (assoc 210 d)))
  (or (null z) (equal z '(0.0 0.0 1.0) 1e-9))
)

(defun gro--lwpl-cat-hop-p (d bb / x pts bs n kin i hit) 
  (foreach x d 
    (cond 
      ((= (car x) 10)
       (setq pts (cons (cdr x) pts)
             bs  (cons 0.0 bs)
       )
      )
      ((and (= (car x) 42) pts) (setq bs (cons (cdr x) (cdr bs))))
    )
  )
  (setq pts (reverse pts)
        bs  (reverse bs)
        n   (length pts)
        kin (= 1 (logand 1 (cdr (assoc 70 d))))
        i   0
  )
  (if (= n 1) (setq hit (gro--doan-cat-hop-p (car pts) (car pts) bb)))
  (while (and (not hit) (< i (if kin n (1- n)))) 
    (setq hit (gro--cung-cat-hop-p 
                (nth i pts)
                (nth (rem (1+ i) n) pts)
                (nth i bs)
                bb
                3
              )
          i   (1+ i)
    )
  )
  hit
)

(defun gro--tron-cat-hop-p (c r bb / cx cy nx ny fx fy) 
  (setq cx (car c)
        cy (cadr c)
        nx (max (nth 0 bb) (min cx (nth 2 bb)))
        ny (max (nth 1 bb) (min cy (nth 3 bb)))
        fx (max (abs (- cx (nth 0 bb))) (abs (- cx (nth 2 bb))))
        fy (max (abs (- cy (nth 1 bb))) (abs (- cy (nth 3 bb))))
  )
  (and (<= (distance (list cx cy) (list nx ny)) r) 
       (>= (sqrt (+ (* fx fx) (* fy fy))) r)
  )
)

(defun gro--cham-that-p (e bb / d typ ebb) 
  (setq d   (entget e)
        typ (cdr (assoc 0 d))
  )
  (cond 
    ((= typ "LINE")
     (gro--doan-cat-hop-p (cdr (assoc 10 d)) (cdr (assoc 11 d)) bb)
    )
    ((and (= typ "LWPOLYLINE") (gro--oz-p d))
     (gro--lwpl-cat-hop-p d bb)
    )
    ((and (= typ "CIRCLE") (gro--oz-p d))
     (gro--tron-cat-hop-p (cdr (assoc 10 d)) (cdr (assoc 40 d)) bb)
    )
    (t
     (setq ebb (gro--bbox e))
     (or (null ebb) (gro--bb-giao-p ebb bb))
    )
  )
)

(defun gro--vat-can (bb bo-qua / ss i e out) 
  (setq ss (ssget "_C" 
                  (trans (list (nth 0 bb) (nth 1 bb) 0.0) 0 1)
                  (trans (list (nth 2 bb) (nth 3 bb) 0.0) 0 1)
           )
  )
  (if ss 
    (progn 
      (setq i 0)
      (while (setq e (ssname ss i)) 
        (if 
          (and (not (or (member e bo-qua) (gro--layer-dau-ra-p e))) 
               (gro--cham-that-p e bb)
          )
          (setq out (cons e out))
        )
        (setq i (1+ i))
      )
    )
  )
  out
)

(defun gro--dem-va-cham (bb bo-qua) 
  (length (gro--vat-can bb bo-qua))
)

(defun gro--dbg-in-ung-vien (q bb lst / e d s) 
  (gro--princ 
    (strcat "\n    [" 
            (if (cdr q) (gro--ten-canh (cdr q)) "?")
            "] "
            "X "
            (rtos (nth 0 bb) 2 1)
            ".."
            (rtos (nth 2 bb) 2 1)
            " Y "
            (rtos (nth 1 bb) 2 1)
            ".."
            (rtos (nth 3 bb) 2 1)
            " -> "
            (itoa (length lst))
            " vat can"
    )
  )
  (foreach e lst 
    (setq d (entget e)
          s (if (member (cdr (assoc 0 d)) '("TEXT" "MTEXT")) 
              (strcat " [" (bg--codes-str (bg--ent-codes e)) "]")
              ""
            )
    )
    (gro--princ (strcat "\n        " (cdr (assoc 0 d)) " layer=" (cdr (assoc 8 d)) s))
  )
)

(defun gro--dich-khoi (khoi dx dy / d p e) 
  (foreach e khoi 
    (setq d (entget e)
          p (cdr (assoc 10 d))
    )
    (if p 
      (entmod 
        (subst 
          (cons 10 
                (list (+ (car p) dx) 
                      (+ (cadr p) dy)
                      (if (caddr p) (caddr p) 0.0)
                )
          )
          (assoc 10 d)
          d
        )
      )
    )
  )
)

(defun gro--bbox-khoi (khoi) 
  (gro--bbox-gop (mapcar 'gro--bbox khoi))
)

(defun gro--xep-cot (bbs ho / y xmin out b) 
  (setq y    0.0
        xmin 0.0
  )
  (foreach b bbs 
    (setq out  (cons (list (- (nth 2 b)) (- y (nth 3 b))) out)
          xmin (min xmin (- (nth 0 b) (nth 2 b)))
          y    (- y (- (nth 3 b) (nth 1 b)) ho)
    )
  )
  (list (reverse out) (list xmin (+ y ho) 0.0 0.0))
)

(defun gro--vi-tri-cot (gbb cum yc ho) 
  (cons 
    (list (- (nth 0 cum) ho) 
          (+ yc (/ (- (nth 3 gbb) (nth 1 gbb)) 2.0))
          0.0
    )
    4
  )
)

(defun gro--vi-tri-tren-giua (gbb cum ho) 
  (cons 
    (list (- (/ (+ (nth 0 cum) (nth 2 cum)) 2.0) (/ (nth 0 gbb) 2.0)) 
          (- (+ (nth 3 cum) ho) (nth 1 gbb))
          0.0
    )
    0
  )
)

(defun gro--vat-can-cot (bbs dk dich bo-qua / i b d out) 
  (setq i 0)
  (foreach b bbs 
    (setq d   (nth i dk)
          out (append out 
                      (gro--vat-can 
                        (gro--bbox-dich 
                          b
                          (+ (car d) (car dich))
                          (+ (cadr d) (cadr dich))
                        )
                        bo-qua
                      )
              )
          i   (1+ i)
    )
  )
  out
)

(defun gro--dat-cot (khois cum yc h rieng / bbs ho xc dk gbb bo-qua ds q lst dem chon 
                     sach best bestn dbg i trai khac duoi
                    ) 
  (setq bbs (mapcar 'gro--bbox-khoi khois)
        dbg (and gro--dbg-vc (> gro--dbg-vc 0))
  )
  (if (and cum bbs (not (member nil bbs))) 
    (progn 
      (setq ho     (gro--ho-bango h)
            xc     (gro--xep-cot bbs ho)
            dk     (car xc)
            gbb    (cadr xc)
            bo-qua (append (apply 'append khois) rieng)
            ds     (gro--vi-tri-bango cum gbb '(0.0 0.0 0.0) ho)
      )
      (setq trai nil
            khac nil
      )
      (foreach q ds 
        (if (= (cdr q) 2) (setq trai (cons q trai)) (setq khac (cons q khac)))
      )
      (setq trai (reverse trai)
            khac (reverse khac)
            duoi (gro--dau-canh ds 1)
      )
      (setq ds (if (= (length khois) 1) 
                 (append (list (gro--vi-tri-tren-giua gbb cum ho)) 
                         (if duoi (list duoi))
                         (if yc (list (gro--vi-tri-cot gbb cum yc ho)))
                         trai
                         khac
                 )
                 (append (if yc (list (gro--vi-tri-cot gbb cum yc ho))) 
                         trai
                         khac
                 )
               )
      )
      (if dbg 
        (gro--princ 
          (strcat "\n  -- DBG vi tri: cum X " 
                  (rtos (nth 0 cum) 2 1)
                  ".."
                  (rtos (nth 2 cum) 2 1)
                  " Y "
                  (rtos (nth 1 cum) 2 1)
                  ".."
                  (rtos (nth 3 cum) 2 1)
                  "  cot "
                  (itoa (length khois))
                  " khoi rong="
                  (rtos (- (nth 2 gbb) (nth 0 gbb)) 2 1)
                  " cao="
                  (rtos (- (nth 3 gbb) (nth 1 gbb)) 2 1)
                  "  ho="
                  (rtos ho 2 1)
          )
        )
      )
      (setq chon  nil
            sach  nil
            best  nil
            bestn nil
      )
      (foreach q ds 
        (if (null chon) 
          (progn 
            (setq lst (gro--vat-can-cot bbs dk (car q) bo-qua)
                  dem (length lst)
            )
            (if dbg 
              (gro--dbg-in-ung-vien 
                q
                (gro--bbox-dich gbb (car (car q)) (cadr (car q)))
                lst
              )
            )
            (if (= dem 0) 
              (setq chon q
                    sach T
              )
              (if (or (null bestn) (< dem bestn)) 
                (setq bestn dem
                      best  q
                )
              )
            )
          )
        )
      )
      (if (null chon) (setq chon best))
      (if dbg 
        (progn 
          (gro--princ 
            (strcat "\n  -- DBG chon: " 
                    (if (and chon (cdr chon)) (gro--ten-canh (cdr chon)) "?")
                    (if sach " (SACH)" " (it vuong nhat)")
            )
          )
          (setq gro--dbg-vc (1- gro--dbg-vc))
        )
      )
      (if chon 
        (progn 
          (setq i 0)
          (foreach q khois 
            (gro--dich-khoi 
              q
              (+ (car (nth i dk)) (car (car chon)))
              (+ (cadr (nth i dk)) (cadr (car chon)))
            )
            (setq i (1+ i))
          )
          (list (cdr chon) sach)
        )
      )
    )
  )
)

(defun gro--toan-chu-so-p (s / i ok c) 
  (setq i  1
        ok (> (strlen s) 0)
  )
  (while (and ok (<= i (strlen s))) 
    (setq c (ascii (substr s i 1)))
    (if (or (< c 48) (> c 57)) 
      (setq ok nil)
    )
    (setq i (1+ i))
  )
  ok
)

(defun gro--so-ban-ve (don / i p s) 
  (setq i (strlen don)
        p nil
  )
  (while (and (> i 0) (null p)) 
    (if (= "-" (substr don i 1)) 
      (setq p i)
    )
    (setq i (1- i))
  )
  (if p 
    (progn 
      (setq s (substr don (1+ p)))
      (if (gro--toan-chu-so-p s) s)
    )
  )
)

(defun gro--ma-khac-dau (mk-code don / so) 
  (if (setq so (gro--so-ban-ve don)) 
    (strcat mk-code "-" so)
    mk-code
  )
)

(defun gro--fname-cao () 1.0)

(defun gro--fname-dong () 1.6667)

(defun gro--buoc-tam (h) (+ 15.0 (* h 1.5)))

(defun gro--bb-chua-p (ngoai trong) 
  (and (<= (nth 0 ngoai) (nth 0 trong)) 
       (<= (nth 1 ngoai) (nth 1 trong))
       (>= (nth 2 ngoai) (nth 2 trong))
       (>= (nth 3 ngoai) (nth 3 trong))
  )
)

(defun gro--khung-nhin (/ c h sz w) 
  (setq c  (getvar "VIEWCTR")
        h  (getvar "VIEWSIZE")
        sz (getvar "SCREENSIZE")
  )
  (if (and c h sz (> h 0.0) (> (cadr sz) 0)) 
    (progn 
      (setq w (* h (/ (float (car sz)) (float (cadr sz)))))
      (list (- (car c) (/ w 2.0)) 
            (- (cadr c) (/ h 2.0))
            (+ (car c) (/ w 2.0))
            (+ (cadr c) (/ h 2.0))
      )
    )
  )
)

(defun gro--zoom-vung (bb / dx dy m p1 p2 nhin) 
  (if (null bb) 
    nil
    (progn 
      (setq dx (- (nth 2 bb) (nth 0 bb))
            dy (- (nth 3 bb) (nth 1 bb))
            m  (max (* 0.05 (max dx dy)) 1.0)
            p1 (trans (list (- (nth 0 bb) m) (- (nth 1 bb) m) 0.0) 0 1)
            p2 (trans (list (+ (nth 2 bb) m) (+ (nth 3 bb) m) 0.0) 0 1)
      )
      (vl-catch-all-apply 
        '(lambda () (command "_.ZOOM" "_W" p1 p2))
        nil
      )
      (setq nhin (gro--khung-nhin))
      (if (and nhin (gro--bb-chua-p nhin bb)) T)
    )
  )
)

(defun gro--ten-bv-cao (hmax) (* hmax 1.5 1.5))

(defun gro--ten-bv-le (cao) (* cao 0.4))

(defun gro--ten-bv-cot () 5)

(defun gro--ten-bv-hang () 3)

(defun gro--ten-bv-ds (kb tbb / le cao w h out x0 y0 x1 y1 i j nx ny fx fy) 
  (setq cao (- (nth 3 tbb) (nth 1 tbb))
        w   (- (nth 2 tbb) (nth 0 tbb))
        le  (gro--ten-bv-le cao)
        h   (- (nth 3 kb) (nth 1 kb))
        x0  (+ (nth 0 kb) le)
        x1  (max x0 (- (nth 2 kb) le w))
        y0  (- (nth 3 kb) le cao)
        y1  (min y0 (- (nth 3 kb) (/ h 5.0)))
        nx  (gro--ten-bv-cot)
        ny  (gro--ten-bv-hang)
        out nil
        j   0
  )
  (while (< j ny) 
    (setq fy (if (< ny 2) 0.0 (/ (float j) (float (1- ny))))
          i  0
    )
    (while (< i nx) 
      (setq fx  (if (< nx 2) 0.0 (/ (float i) (float (1- nx))))
            out (cons 
                  (list (- (+ x0 (* fx (- x1 x0))) (nth 0 tbb)) 
                        (- (+ y0 (* fy (- y1 y0))) (nth 1 tbb))
                  )
                  out
                )
            i   (1+ i)
      )
    )
    (setq j (1+ j))
  )
  (reverse out)
)

(defun gro--gan-dau-ra (e / ed)
  (if (and e (= (type e) 'ENAME) (setq ed (entget e)))
    (progn
      (regapp "GRO_DAU_RA")
      (vl-catch-all-apply 'entmod
                          (list (append ed (list (list -3 (list "GRO_DAU_RA" (cons 1000 "GRO"))))))
      )
    )
  )
)

(defun gro--dat-ten-bv (khungs ten hmax style / cao k kb e tbb ds d chon dem made ep ents) 
  (setq cao  (gro--ten-bv-cao hmax)
        made 0
        ep   0
        ents nil
  )
  (foreach k khungs 
    (setq kb (cadr k))
    (if 
      (entmake 
        (list (cons 0 "TEXT") 
              (cons 1 ten)
              (cons 10 
                    (list (+ (nth 0 kb) (gro--ten-bv-le cao)) 
                          (- (nth 3 kb) (gro--ten-bv-le cao) cao)
                          0.0
                    )
              )
              (cons 40 cao)
              (cons 50 0.0)
              (cons 72 0)
              (cons 73 0)
              (cons 7 style)
              (cons 62 1)
              (cons 8 "0")
        )
      )
      (progn 
        (setq e    (entlast)
              made (1+ made)
              ents (cons e ents)
        )
        (gro--dat-style e style)
        (setq tbb  (gro--bbox e)
              chon nil
        )
        (if tbb 
          (progn 
            (setq ds (gro--ten-bv-ds kb tbb))
            (foreach d ds 
              (if (null chon) 
                (progn 
                  (setq dem (gro--dem-va-cham 
                              (gro--bbox-dich tbb (car d) (cadr d))
                              (list e)
                            )
                  )
                  (if (= dem 0) (setq chon d))
                )
              )
            )
            (if (null chon) 
              (setq chon (car ds)
                    ep   (1+ ep)
              )
            )
            (if chon (gro--dich-khoi (list e) (car chon) (cadr chon)))
          )
        )
      )
    )
  )
  (list made ep (reverse ents))
)

(defun gro--ma-iri () '(20837))
(defun gro--ma-san () '(12373 12435))

(defun gro--ma-ten () 
  (list 
    (list "0" '(23713 30000))
    (list "I" '(12452 12471) '(65394 65404))
    (list "G" '(12464 12525) '(65400 65438 65435) '(71 76 79))
    (list "Y" '(21513 37326))
  )
)

(defun gro--ma-tu-codes (codes / r m dang) 
  (if 
    (or (bg--chua codes (gro--ma-iri)) 
        (bg--chua codes (gro--ma-san))
    )
    (foreach m (gro--ma-ten) 
      (foreach dang (cdr m) 
        (if (and (null r) (bg--chua codes dang)) 
          (setq r (car m))
        )
      )
    )
  )
  r
)

(defun gro--chot-ma-khac (ds / mas thieu x) 
  (setq mas   nil
        thieu nil
  )
  (foreach x ds 
    (if (cdr x) 
      (if (not (member (cdr x) mas)) (setq mas (cons (cdr x) mas)))
      (setq thieu (cons (car x) thieu))
    )
  )
  (list (if (= 1 (length mas)) (car mas)) 
        (reverse thieu)
        (reverse mas)
  )
)

(defun gro--ds-chi-so (n / i out) 
  (setq i   0
        out nil
  )
  (while (< i n) 
    (setq out (cons i out)
          i   (1+ i)
    )
  )
  (reverse out)
)

(defun gro--khung-co-ghi-chu-p (k notes khungs / r nt) 
  (if (null khungs) 
    T
    (progn 
      (setq r nil)
      (foreach nt notes 
        (if 
          (and (null r) 
               (equal k (gro--vung-cua (gro--it-pt nt) (gro--it-bbox nt) khungs))
          )
          (setq r T)
        )
      )
      r
    )
  )
)

(defun gro--hoi-ma-khac (mac-dinh / lst s r) 
  (setq lst (gro--mk-list)
        r   nil
  )
  (while (null r) 
    (setq s (getstring 
              (strcat "\nNhap ma khac [" 
                      (gro--noi-chuoi lst "/")
                      "] <"
                      mac-dinh
                      ">: "
              )
            )
    )
    (cond 
      ((or (null s) (= s "")) (setq r mac-dinh))
      ((member (strcase s) (mapcar 'strcase lst)) (setq r (strcase s)))
      (t (gro--princ (strcat "\n  \"" s "\" khong co trong danh sach - go lai.")))
    )
  )
  r
)

(defun gro--noi-chuoi (lst sep / r x) 
  (foreach x lst 
    (setq r (if r (strcat r sep x) x))
  )
  (if r r "")
)

(defun gro--style-bango () "guro")

(defun gro--font-bango () "arial.ttf")

(defun gro--bao-dam-style (/ ten tb hc duong) 
  (setq ten (gro--style-bango))
  (if (null (tblsearch "STYLE" ten)) 
    (progn 
      (gro--style-entmake ten)
      (if (tblsearch "STYLE" ten) 
        (setq duong "entmake")
        (progn 
          (gro--style-activex ten)
          (if (tblsearch "STYLE" ten) (setq duong "ActiveX"))
        )
      )
    )
  )
  (setq tb (tblsearch "STYLE" ten))
  (cond 
    ((null tb)
     (gro--princ 
       (strcat "\n*** KHONG tao duoc kieu chu \"" 
               ten
               "\" (ca entmake lan ActiveX deu hong)."
               "\n    TEXT bango se dung kieu chu hien hanh: "
               (cond ((getvar "TEXTSTYLE")) ("?"))
               "."
       )
     )
     nil
    )
    (t
     (if duong 
       (gro--princ 
         (strcat "\nDa tao kieu chu \"" 
                 ten
                 "\" bang "
                 duong
                 " (font "
                 (gro--font-bango)
                 ", Height 0, Width factor 1)."
         )
       )
     )
     (setq hc (cdr (assoc 40 tb)))
     (if (and hc (> hc 0.0)) 
       (gro--princ 
         (strcat "\n*** CANH BAO: kieu chu \"" 
                 ten
                 "\" co Height CO DINH = "
                 (rtos hc 2 4)
                 "\n    -> moi bango se ra cung mot co chu."
                 " Sua Height ve 0 roi chay lai."
         )
       )
     )
     ten
    )
  )
)

(defun gro--style-entmake (ten) 
  (vl-catch-all-apply 
    (function entmake)
    (list 
      (list (cons 0 "STYLE") 
            (cons 100 "AcDbSymbolTableRecord")
            (cons 100 "AcDbTextStyleTableRecord")
            (cons 2 ten)
            (cons 70 0)
            (cons 40 0.0)
            (cons 41 1.0)
            (cons 50 0.0)
            (cons 71 0)
            (cons 42 2.5)
            (cons 3 (gro--font-bango))
            (cons 4 "")
      )
    )
  )
)

(defun gro--style-activex (ten / col sty) 
  (setq col (vl-catch-all-apply 
              (function 
                (lambda () 
                  (vla-get-textstyles 
                    (vla-get-activedocument (vlax-get-acad-object))
                  )
                )
              )
              nil
            )
  )
  (if (vl-catch-all-error-p col) (setq col nil))
  (if col 
    (progn 
      (setq sty (vl-catch-all-apply (function vla-add) (list col ten)))
      (if (vl-catch-all-error-p sty) (setq sty nil))
      (if sty 
        (progn 
          (vl-catch-all-apply (function vla-put-fontfile) 
                              (list sty (gro--font-bango))
          )
          (vl-catch-all-apply (function vla-put-height) (list sty 0.0))
          (vl-catch-all-apply (function vla-put-width) (list sty 1.0))
          (vl-catch-all-apply (function vla-put-obliqueangle) (list sty 0.0))
        )
      )
    )
  )
  (if (tblsearch "STYLE" ten) T)
)

(defun gro--dat-style (e ten / d cur) 
  (setq d   (entget e)
        cur (cdr (assoc 7 d))
  )
  (cond 
    ((not (eq (type ten) 'STR)) T)
    ((and (eq (type cur) 'STR) (= (strcase cur) (strcase ten))) T)
    (t
     (setq d (if (assoc 7 d) 
               (subst (cons 7 ten) (assoc 7 d) d)
               (append d (list (cons 7 ten)))
             )
     )
     (if 
       (vl-catch-all-error-p 
         (vl-catch-all-apply (function entmod) (list d))
       )
       nil
       (progn 
         (setq cur (cdr (assoc 7 (entget e))))
         (if (and (eq (type cur) 'STR) (= (strcase cur) (strcase ten))) T)
       )
     )
    )
  )
)

(defun gro--in-hang-vung (tin / v co) 
  (setq co nil)
  (foreach v tin 
    (if (or (> (nth 2 v) 1) (vl-string-search "/chan" (nth 4 v))) 
      (setq co T)
    )
  )
  (if co 
    (progn 
      (gro--princ "\nGom hang trong vung (chi liet ke vung >1 hang hoac bi chan tran):")
      (foreach v tin 
        (if (or (> (nth 2 v) 1) (vl-string-search "/chan" (nth 4 v))) 
          (gro--princ 
            (strcat "\n   vung " 
                    (itoa (1+ (nth 0 v)))
                    ": "
                    (itoa (nth 1 v))
                    " ghi chu -> "
                    (itoa (nth 2 v))
                    " hang"
                    "  (nguong="
                    (rtos (nth 3 v) 2 2)
                    ", "
                    (nth 4 v)
                    ")"
            )
          )
        )
      )
    )
  )
  (princ)
)


(defun gro--ten-mau (c) 
  (cond 
    ((null c) "Khong xac dinh")
    ((= c 1) "1 - Red (Do)")
    ((= c 2) "2 - Yellow (Vang)")
    ((= c 3) "3 - Green (Xanh la)")
    ((= c 4) "4 - Cyan (Da troi)")
    ((= c 5) "5 - Blue (Xanh duong)")
    ((= c 6) "6 - Magenta (Tim)")
    ((= c 7) "7 - White (Trang)")
    ((= c 8) "8 - Dark Gray")
    ((= c 9) "9 - Light Gray")
    ((numberp c) (strcat (itoa c) " (Mau CAD)"))
    (t (vl-princ-to-string c))
  )
)

(defun gro--entity-color (e / d c lay lay-d) 
  (if (and e (setq d (entget e))) 
    (progn 
      (setq c (cdr (assoc 62 d)))
      (if (or (null c) (= c 256) (= c 0)) 
        (progn 
          (setq lay (cdr (assoc 8 d)))
          (if (and lay (setq lay-d (tblsearch "LAYER" lay))) 
            (setq c (abs (cdr (assoc 62 lay-d))))
            (setq c 7)
          )
        )
      )
      c
    )
    7
  )
)

(defun gro--chon-mau-cad (mau-hien-tai / mau-moi) 
  (if (null mau-hien-tai) (setq mau-hien-tai 4))
  (setq mau-moi (acad_colordlg mau-hien-tai nil))
  (if mau-moi mau-moi mau-hien-tai)
)

(defun gro--dist-pt-seg (p p1 p2 / dx dy l2 t-val qx qy) 
  (setq dx (- (car p2) (car p1))
        dy (- (cadr p2) (cadr p1))
        l2 (+ (* dx dx) (* dy dy))
  )
  (if (<= l2 1e-8) 
    (distance (list (car p) (cadr p)) (list (car p1) (cadr p1)))
    (progn 
      (setq t-val (/ 
                    (+ (* (- (car p) (car p1)) dx) 
                       (* (- (cadr p) (cadr p1)) dy)
                    )
                    l2
                  )
      )
      (if (< t-val 0.0) (setq t-val 0.0))
      (if (> t-val 1.0) (setq t-val 1.0))
      (setq qx (+ (car p1) (* t-val dx))
            qy (+ (cadr p1) (* t-val dy))
      )
      (distance (list (car p) (cadr p)) (list qx qy))
    )
  )
)

(defun gro--dist-pt-line (p d / p1 p2) 
  (setq p1 (cdr (assoc 10 d))
        p2 (cdr (assoc 11 d))
  )
  (if (and p1 p2) 
    (gro--dist-pt-seg p p1 p2)
    1e9
  )
)

(defun gro--dist-pt-arc (p d / c r) 
  (setq c (cdr (assoc 10 d))
        r (cdr (assoc 40 d))
  )
  (if (and c r) 
    (abs (- (distance (list (car p) (cadr p)) (list (car c) (cadr c))) r))
    1e9
  )
)

(defun gro--dist-pt-pline (p pts is-closed / d-min i p1 p2 d) 
  (setq d-min 1e9
        i     0
  )
  (if (and pts (> (length pts) 1)) 
    (progn 
      (while (< (1+ i) (length pts)) 
        (setq p1 (nth i pts)
              p2 (nth (1+ i) pts)
              d  (gro--dist-pt-seg p p1 p2)
        )
        (if (< d d-min) (setq d-min d))
        (setq i (1+ i))
      )
      (if is-closed 
        (progn 
          (setq d (gro--dist-pt-seg p (last pts) (car pts)))
          (if (< d d-min) (setq d-min d))
        )
      )
    )
  )
  d-min
)

(defun gro--dist-pt-ent (p e / d etype pts pt-c is-closed) 
  (setq d (entget e))
  (if d 
    (progn 
      (setq etype (cdr (assoc 0 d)))
      (cond 
        ((= etype "LINE")
         (gro--dist-pt-line p d)
        )
        ((= etype "ARC")
         (gro--dist-pt-arc p d)
        )
        ((member etype '("LWPOLYLINE" "POLYLINE"))
         (setq pts (gro--pl-dinh e))
         (setq is-closed (= 1 (logand 1 (cond ((cdr (assoc 70 d))) (0)))))
         (if pts (gro--dist-pt-pline p pts is-closed) 1e9)
        )
        (t
         (setq pt-c (gro--ent-center e))
         (if pt-c 
           (distance (list (car p) (cadr p)) (list (car pt-c) (cadr pt-c)))
           1e9
         )
        )
      )
    )
    1e9
  )
)

(defun gro--pline-closed-p (e / d etype f70) 
  (if (and e (setq d (entget e))) 
    (progn 
      (setq etype (cdr (assoc 0 d)))
      (if (member etype '("LWPOLYLINE" "POLYLINE")) 
        (progn 
          (setq f70 (cdr (assoc 70 d)))
          (if f70 
            (= 1 (logand 1 f70))
            nil
          )
        )
        nil
      )
    )
    nil
  )
)


(defun gro--angle-diff-rad (a1 a2 / d)
  (setq d (abs (- a1 a2)))
  (while (>= d pi) (setq d (- d pi)))
  (if (> d (/ pi 2.0))
    (setq d (- pi d))
  )
  d
)

(defun gro--dist-pt-bb (pt bb / px py xmin ymin xmax ymax dx dy)
  (if (and pt bb)
    (progn
      (setq px   (car pt)
            py   (cadr pt)
            xmin (nth 0 bb)
            ymin (nth 1 bb)
            xmax (nth 2 bb)
            ymax (nth 3 bb)
            dx   (cond ((< px xmin) (- xmin px))
                       ((> px xmax) (- px xmax))
                       (t 0.0)
                 )
            dy   (cond ((< py ymin) (- ymin py))
                       ((> py ymax) (- py ymax))
                       (t 0.0)
                 )
      )
      (sqrt (+ (* dx dx) (* dy dy)))
    )
    1e9
  )
)

(defun gro--extract-dim-num (txt / len i ch found-digit clean-s)
  (setq txt (subst-all "" "," txt))
  (setq txt (subst-all "" " " txt))
  (if (vl-string-search "-" txt)
    (setq txt (substr txt (+ 2 (vl-string-search "-" txt))))
  )
  (setq len (strlen txt)
        i 1
        clean-s ""
        found-digit nil
  )
  (while (<= i len)
    (setq ch (substr txt i 1))
    (if (wcmatch ch "[0-9.]")
      (setq found-digit T
            clean-s (strcat clean-s ch)
      )
      (if found-digit
        (setq i len)
      )
    )
    (setq i (1+ i))
  )
  (if (and clean-s (> (strlen clean-s) 0) (/= clean-s "."))
    (distof clean-s 2)
    nil
  )
)

(defun gro--ky-tu-unicode (codes)
  (if (gro--la-zwcad-p) nil (mapcar 'chr codes))
)

(defun gro--extract-num-after-sym (txt / up sym-pos pos s-sub)
  (setq up (strcase txt)
        sym-pos nil
  )
  (foreach sym (append '("%%C")
                       (gro--ky-tu-unicode '(966 981 934 248 216 8960 8709))
                       '("\U+03C6" "\U+03D5" "\U+03A6" "\U+00F8" "\U+00D8" "\U+2300" "\\U+2205" "\\U+2300" "\\U+00F8" "\\U+00D8" "\\U+03C6" "\\U+03A6" "DIA." "DIA" "R"))
    (if (null sym-pos)
      (progn
        (setq pos (vl-string-search (strcase sym) up))
        (if (and pos
                 (or (/= (strcase sym) "R") (not (wcmatch up "*REV*"))))
          (setq sym-pos (+ pos (strlen sym) 1))
        )
      )
    )
  )
  (if sym-pos
    (setq s-sub (substr txt sym-pos))
    (setq s-sub txt)
  )
  (gro--extract-dim-num s-sub)
)

(defun gro--geom-parse-dim-texts (lay-goc ss / i e ed etype raw-txt txt val-num h bb pt-c rot
                                               txt-lin txt-hole txt-ang ss-supp txt-cand-ents
                                               is-ang is-hole val-clean cd-list sym cd-raw is-q is-phi)
  (setq txt-lin  nil
        txt-hole nil
        txt-ang  nil
        txt-cand-ents nil
        i 0
  )
  (if ss
    (while (< i (sslength ss))
      (setq e  (ssname ss i)
            ed (entget e)
            i  (1+ i)
      )
      (setq etype (cdr (assoc 0 ed)))
      (if (member etype '("TEXT" "MTEXT"))
        (setq txt-cand-ents (cons e txt-cand-ents))
      )
    )
  )
  (setq ss-supp (ssget "X" '((0 . "TEXT,MTEXT") (8 . "1-SUNPOU,0,*DIM*,*TEXT*,*SUNPOU*,DEFPOINTS,*GHI*,*MOJI*,*SUN*"))))
  (if ss-supp
    (progn
      (setq i 0)
      (while (and (< i (sslength ss-supp)) (< i 300))
        (setq e (ssname ss-supp i)
              i (1+ i)
        )
        (if (not (member e txt-cand-ents))
          (setq txt-cand-ents (cons e txt-cand-ents))
        )
      )
    )
  )

  (foreach e txt-cand-ents
    (setq ed (entget e)
          raw-txt (cdr (assoc 1 ed))
    )
    (if raw-txt (setq txt (bg--mtext-strip raw-txt)))
    (if (and txt
             (> (strlen txt) 0)
             (<= (strlen txt) 35)
             (wcmatch txt "*#*")
             (not (wcmatch (strcase txt) "*T=*,*T =*,*JASM*,*NO.*,*SCALE*,*DWG*,*REV*,*KOKUIN*,*DATE*"))
             (not (or (member 26522 (bg--codes txt)) (member 26412 (bg--codes txt))))
        )
      (progn
        (setq h   (cdr (assoc 40 ed)))
        (if (or (null h) (<= h 0)) (setq h 5.0))
        (setq rot (cdr (assoc 50 ed)))
        (if (null rot) (setq rot 0.0))
        (setq bb  (gro--bbox e))
        (if bb
          (setq pt-c (list (/ (+ (nth 0 bb) (nth 2 bb)) 2.0)
                           (/ (+ (nth 1 bb) (nth 3 bb)) 2.0)
                     )
          )
          (setq pt-c (cdr (assoc 10 ed)))
        )
        (if (null pt-c) (setq pt-c '(0.0 0.0 0.0)))

        (setq is-ang  nil
              is-hole nil
        )

        (setq cd-list (bg--codes txt))
        (if (or (vl-string-search "\U+00B0" txt)
                (vl-string-search "\U+FF9F" txt)
                (vl-string-search "\U+309C" txt)
                (vl-string-search "\U+00BA" txt)
                (vl-string-search "\U+02DA" txt)
                (vl-string-search "\U+00B0" txt)
                (vl-string-search "\U+FF9F" txt)
                (vl-string-search "\U+309C" txt)
                (vl-string-search "\U+00BA" txt)
                (vl-string-search "\U+02DA" txt)
                (vl-string-search "\\U+00B0" (strcase txt))
                (vl-string-search "\\U+FF9F" (strcase txt))
                (vl-string-search "\\U+309C" (strcase txt))
                (wcmatch (strcase txt) "*%%D*,*DEG*,*\U+00B0*,*\U+FF9F*,*\U+309C*,*\U+00BA*,*\U+02DA*")
                (and cd-list (or (member 176 cd-list)
                                 (member 65439 cd-list)
                                 (member 223 cd-list)
                                 (member 12444 cd-list)
                                 (member 186 cd-list)
                                 (member 730 cd-list)
                             )
                )
            )
          (progn
            (setq val-clean txt)
            (foreach sym (append
                           (gro--ky-tu-unicode '(176 65439 12444 186 730))
                           '("\U+00B0" "\U+00B0" "\\U+00B0" "\\u+00b0"
                             "\U+FF9F" "\U+FF9F" "\\U+FF9F" "\\u+ff9f"
                             "\U+309C" "\U+309C" "\\U+309C" "\\u+309c"
                             "\U+00BA" "\U+00BA" "\\U+00BA" "\\u+00ba"
                             "\U+02DA" "\U+02DA" "\\U+02DA" "\\u+02da"
                             "%%d" "%%D" "DEG" "deg" " "
                            ))
              (setq val-clean (subst-all "" sym val-clean))
            )
            (setq val-num (gro--extract-dim-num val-clean))
            (if (and val-num (> val-num 0.0) (< val-num 360.0))
              (setq txt-ang (cons (list e txt val-num pt-c rot h bb) txt-ang)
                    is-ang  T
              )
            )
          )
        )

        (setq cd-raw (bg--codes raw-txt))
        (setq is-q (wcmatch txt "*`?#*,*`? #*"))
        (setq is-phi
              (and (not is-ang)
                   (or is-q
                       (wcmatch (strcase raw-txt) "*%%C*,*DIA*")
                       (wcmatch (strcase txt) "*%%C*,*DIA*")
                       (vl-string-search "\U+03C6" raw-txt)
                       (vl-string-search "\U+03D5" raw-txt)
                       (vl-string-search "\U+03A6" raw-txt)
                       (vl-string-search "\U+00F8" raw-txt)
                       (vl-string-search "\U+00D8" raw-txt)
                       (vl-string-search "\U+2300" raw-txt)
                       (vl-string-search "\U+03C6" txt)
                       (vl-string-search "\U+03D5" txt)
                       (vl-string-search "\U+03A6" txt)
                       (vl-string-search "\U+00F8" txt)
                       (vl-string-search "\U+00D8" txt)
                       (vl-string-search "\U+2300" txt)
                       (vl-string-search "\\U+2205" (strcase raw-txt))
                       (vl-string-search "\\U+2300" (strcase raw-txt))
                       (vl-string-search "\\U+00F8" (strcase raw-txt))
                       (vl-string-search "\\U+00D8" (strcase raw-txt))
                       (vl-string-search "\\U+03C6" (strcase raw-txt))
                       (vl-string-search "\\U+03A6" (strcase raw-txt))
                       (and cd-raw (or (member 966 cd-raw)
                                       (member 934 cd-raw)
                                       (member 981 cd-raw)
                                       (member 8709 cd-raw)
                                       (member 8960 cd-raw)
                                       (member 248 cd-raw)
                                       (member 216 cd-raw)
                                       (member 1060 cd-raw)
                                       (member 1092 cd-raw)
                                   )
                       )
                       (and cd-list (or (member 966 cd-list)
                                        (member 934 cd-list)
                                        (member 981 cd-list)
                                        (member 8709 cd-list)
                                        (member 8960 cd-list)
                                        (member 248 cd-list)
                                        (member 216 cd-list)
                                    )
                       )
                   )
              )
        )
        (if (not is-ang)
          (if (or is-phi
                  (wcmatch (strcase raw-txt) "*TAP*,*DRILL*")
                  (wcmatch (strcase txt) "*TAP*,*DRILL*")
                  (and (wcmatch (strcase txt) "*R#*,*R #*,*R.*") (not (wcmatch (strcase txt) "*REV*")))
                  (and (wcmatch (strcase raw-txt) "*R#*,*R #*,*R.*") (not (wcmatch (strcase raw-txt) "*REV*")))
              )
            (progn
              (setq val-num (gro--extract-num-after-sym txt))
              (if (null val-num) (setq val-num (gro--extract-num-after-sym raw-txt)))
              (if (null val-num) (setq val-num (gro--extract-dim-num txt)))
              (if (and val-num (> val-num 0.0))
                (setq txt-hole (cons (list e txt val-num pt-c rot h bb is-phi) txt-hole)
                      is-hole  T
                )
              )
            )
          )
        )

        (if (and (not is-ang) (not is-hole))
          (progn
            (setq val-num (gro--extract-dim-num txt))
            (if (null val-num) (setq val-num (gro--extract-dim-num raw-txt)))
            (if (and val-num (> val-num 0.0))
              (setq txt-lin (cons (list e txt val-num pt-c rot h bb) txt-lin))
            )
          )
        )
      )
    )
  )
  (list txt-lin txt-hole txt-ang)
)

(defun gro--cung-bo-goc-p (a dau / ed c r a0 a1 ends kq x p q d2)
  (setq ed   (entget a)
        c    (cdr (assoc 10 ed))
        r    (cdr (assoc 40 ed))
        a0   (cdr (assoc 50 ed))
        a1   (cdr (assoc 51 ed))
        kq   nil
  )
  (if (and c r a0 a1)
    (progn
      (setq ends (list (list (polar c a0 r) (+ a0 (/ pi 2.0)))
                       (list (polar c a1 r) (+ a1 (/ pi 2.0)))))
      (foreach x dau
        (if (and (not kq) (not (equal (car x) a)))
          (foreach p ends
            (foreach q (cdr x)
              (if (and (not kq) q
                       (< (distance (list (car q) (cadr q)) (list (car (car p)) (cadr (car p)))) 0.5))
                (progn
                  (setq d2 (vl-catch-all-apply 'vlax-curve-getFirstDeriv
                                               (list (car x) (vlax-curve-getParamAtPoint (car x) q))))
                  (if (and d2 (not (vl-catch-all-error-p d2))
                           (> (+ (abs (car d2)) (abs (cadr d2))) 1e-9)
                           (< (abs (sin (- (angle '(0.0 0.0) (list (car d2) (cadr d2))) (cadr p)))) 0.17))
                    (setq kq T)
                  )
                )
              )
            )
          )
        )
      )
    )
  )
  kq
)

(defun gro--che-do-buoc (b / m)
  (setq m (if (vl-symbol-value 'gro_net_cong_tac) (vl-catch-all-apply 'gro_net_cong_tac (list b)) "lisp"))
  (if (member m '("ab" "cs")) m "lisp")
)

(defun gro--cbg-texts (texts)
  (mapcar '(lambda (it) (list (car (nth 3 it)) (cadr (nth 3 it)) (max 65.0 (* 8.0 (nth 5 it))))) texts)
)

(defun gro--doc-text-3b (lay-goc ss / m kq supp)
  (setq m (gro--che-do-buoc "doctext3b"))
  (if (= m "lisp")
    (gro--geom-parse-dim-texts lay-goc ss)
    (progn
      (setq supp (ssget "X" '((0 . "TEXT,MTEXT") (8 . "1-SUNPOU,0,*DIM*,*TEXT*,*SUNPOU*,DEFPOINTS,*GHI*,*MOJI*,*SUN*"))))
      (if (= m "cs")
        (gro--cs-goi "doctext3b" 'gro_net_doc_text_3b (list ss supp) 3)
        (progn
          (vl-catch-all-apply 'gro_net_doc_text_3b (list "ab" ss supp))
          (setq kq (gro--geom-parse-dim-texts lay-goc ss))
          (vl-catch-all-apply 'gro_net_ab (cons "doctext3b" (gro--ab-text-3b kq)))
          kq
        )
      )
    )
  )
)

(defun gro--ab-text-3b (kq / out i ds x)
  (setq i 1 out nil)
  (foreach ds kq
    (foreach x ds
      (setq out (cons (strcat (cdr (assoc 5 (entget (car x)))) "|loai=" (itoa i) "|v=" (rtos (nth 2 x) 2 6)) out))
    )
    (setq i (1+ i))
  )
  out
)

(defun gro--cung-gan-text-p (a texts / ed)
  (setq ed (entget a))
  (vl-some '(lambda (it) (<= (gro--dist-pt-arc (nth 3 it) ed) (max 65.0 (* 8.0 (nth 5 it))))) texts)
)

(defun gro--dim-dai-3b (texts-lin lines-cont / kq c)
  (if (null texts-lin)
    nil
    (progn
      (setq kq (gro--cs-goi "dimdai3b" 'gro_net_dim_dai_3b
                 (list (mapcar '(lambda (x) (list (nth 0 x) (nth 2 x) (nth 3 x) (nth 4 x) (nth 5 x) (nth 6 x)))
                               texts-lin)
                       lines-cont)
                 2))
      (foreach c (cadr kq)
        (gro--princ (strcat "\n[Xu ly net] Dim \"" (nth 1 (nth (car c) texts-lin)) "\": duong dim chinh ghep tu "
                       (itoa (cadr c)) " LINE thang hang (muc 169)."))
      )
      (car kq)
    )
  )
)

(defun gro--geom-match-hole-leaders (txt-hole-list lines-list circles-list arcs-list /
                                     item e-txt str v pt-t rot h bb tol
                                     res-dim-ents cand-e ced cp1 cp2 len-cand
                                     shelf-lines s-ang s-midy dy s-minx s-maxx
                                     t-minx t-maxx is-overlap sp1 sp2
                                     sh-e sh-ed p1 p2 lp-len is-joint-end
                                     arr-e aed ap1 ap2 alen other-p
                                    )
  (setq res-dim-ents nil)
  (foreach item txt-hole-list
    (setq e-txt (nth 0 item)
          str   (nth 1 item)
          v     (nth 2 item)
          pt-t  (nth 3 item)
          rot   (nth 4 item)
          h     (nth 5 item)
          bb    (nth 6 item)
    )
    (if (and v (> v 0.0))
      (progn
        (setq tol (max 2.0 (* 0.05 v))
              shelf-lines nil
        )

        (foreach cand-e lines-list
          (setq ced (entget cand-e)
                cp1 (cdr (assoc 10 ced))
                cp2 (cdr (assoc 11 ced))
          )
          (if (and cp1 cp2)
            (progn
              (setq len-cand (distance (list (car cp1) (cadr cp1)) (list (car cp2) (cadr cp2))))
              (if (and (> len-cand 1.0) (<= len-cand (max 40.0 (* 5.0 h))))
                (progn
                  (setq s-ang (angle (list (car cp1) (cadr cp1)) (list (car cp2) (cadr cp2))))
                  (if (< (gro--angle-diff-rad s-ang rot) 0.25)
                    (progn
                      (setq s-midy (/ (+ (cadr cp1) (cadr cp2)) 2.0))
                      (setq dy (if bb (abs (- s-midy (nth 1 bb))) (abs (- s-midy (cadr pt-t)))))
                      (if (<= dy (max 20.0 (* 3.5 h)))
                        (progn
                          (setq s-minx (min (car cp1) (car cp2))
                                s-maxx (max (car cp1) (car cp2))
                                t-minx (if bb (nth 0 bb) (- (car pt-t) 15.0))
                                t-maxx (if bb (nth 2 bb) (+ (car pt-t) 15.0))
                          )
                          (setq is-overlap (not (or (> s-minx (+ t-maxx 20.0)) (< s-maxx (- t-minx 20.0)))))
                          (if is-overlap
                            (setq shelf-lines (cons cand-e shelf-lines))
                          )
                        )
                      )
                    )
                  )
                )
              )
            )
          )
        )

        (foreach sh-e shelf-lines
          (setq sh-ed (entget sh-e)
                sp1   (cdr (assoc 10 sh-ed))
                sp2   (cdr (assoc 11 sh-ed))
          )
          (if (and sp1 sp2)
            (progn
              (foreach cand-e lines-list
                (if (/= cand-e sh-e)
                  (progn
                    (setq ced (entget cand-e)
                          p1  (cdr (assoc 10 ced))
                          p2  (cdr (assoc 11 ced))
                    )
                    (if (and p1 p2)
                      (progn
                        (setq lp-len (distance (list (car p1) (cadr p1)) (list (car p2) (cadr p2))))
                        (if (or (<= (abs (- lp-len v)) tol)
                                (<= (abs (- lp-len (/ v 2.0))) tol))
                          (progn
                            (setq is-joint-end nil
                                  other-p      nil
                            )
                            (if (or (<= (distance (list (car p1) (cadr p1)) (list (car sp1) (cadr sp1))) 3.5)
                                    (<= (distance (list (car p1) (cadr p1)) (list (car sp2) (cadr sp2))) 3.5))
                              (setq is-joint-end T
                                    other-p      (list (car p2) (cadr p2))
                              )
                            )
                            (if (or (<= (distance (list (car p2) (cadr p2)) (list (car sp1) (cadr sp1))) 3.5)
                                    (<= (distance (list (car p2) (cadr p2)) (list (car sp2) (cadr sp2))) 3.5))
                              (setq is-joint-end T
                                    other-p      (list (car p1) (cadr p1))
                              )
                            )
                            (if is-joint-end
                              (progn
                                (if (not (member sh-e res-dim-ents))
                                  (setq res-dim-ents (cons sh-e res-dim-ents))
                                )
                                (if (not (member cand-e res-dim-ents))
                                  (setq res-dim-ents (cons cand-e res-dim-ents))
                                )
                                (if other-p
                                  (foreach arr-e lines-list
                                    (if (and (/= arr-e cand-e) (/= arr-e sh-e))
                                      (progn
                                        (setq aed (entget arr-e)
                                              ap1 (cdr (assoc 10 aed))
                                              ap2 (cdr (assoc 11 aed))
                                        )
                                        (if (and ap1 ap2)
                                          (progn
                                            (setq alen (distance (list (car ap1) (cadr ap1)) (list (car ap2) (cadr ap2))))
                                            (if (and (> alen 0.5) (<= alen 4.5))
                                              (if (or (<= (distance (list (car ap1) (cadr ap1)) other-p) 3.0)
                                                      (<= (distance (list (car ap2) (cadr ap2)) other-p) 3.0))
                                                (if (not (member arr-e res-dim-ents))
                                                  (setq res-dim-ents (cons arr-e res-dim-ents))
                                                )
                                              )
                                            )
                                          )
                                        )
                                      )
                                    )
                                  )
                                )
                              )
                            )
                          )
                        )
                      )
                    )
                  )
                )
              )
            )
          )
        )
      )
    )
  )
  res-dim-ents
)

(defun gro--chan-dim-tu-do-p (e lp1 lp2 pa pb lines arcs / xa tu-do l ld ad c r q)
  (setq xa (if (< (min (distance (gro--p2 lp1) pa) (distance (gro--p2 lp1) pb))
                  (min (distance (gro--p2 lp2) pa) (distance (gro--p2 lp2) pb)))
             (gro--p2 lp2)
             (gro--p2 lp1)
           )
        tu-do T
  )
  (foreach l lines
    (if (and tu-do (not (eq l e)))
      (progn
        (setq ld (entget l))
        (if (or (< (distance xa (gro--p2 (cdr (assoc 10 ld)))) 1.0)
                (< (distance xa (gro--p2 (cdr (assoc 11 ld)))) 1.0))
          (setq tu-do nil)
        )
      )
    )
  )
  (foreach l arcs
    (if tu-do
      (progn
        (setq ad (entget l) c (cdr (assoc 10 ad)) r (cdr (assoc 40 ad)))
        (foreach q (list (cdr (assoc 50 ad)) (cdr (assoc 51 ad)))
          (if (< (distance xa (list (+ (car c) (* r (cos q))) (+ (cadr c) (* r (sin q))))) 1.0)
            (setq tu-do nil)
          )
        )
      )
    )
  )
  tu-do
)

(defun gro--p2 (p) (list (car p) (cadr p)))

(defun gro--geom-match-angular-dims (txt-ang-list arcs-list lines-list tiny-circles /
                                     item e-txt str a-deg pt-t rot h bb
                                     res-dim-ents max-dist
                                     e-arc ed-arc c-arc r-arc a-start a-end
                                     sweep sweep-deg d-sweep d-to-arc
                                     p-astart p-aend cand-line led lp1 lp2
                                     len-cl d1 d2 tc cl-ang)
  (setq res-dim-ents nil)
  (foreach item txt-ang-list
    (setq e-txt (nth 0 item)
          str   (nth 1 item)
          a-deg (nth 2 item)
          pt-t  (nth 3 item)
          rot   (nth 4 item)
          h     (nth 5 item)
          bb    (nth 6 item)
    )
    (setq max-dist (max 65.0 (* 8.0 h)))

    (foreach e-arc arcs-list
      (setq ed-arc (entget e-arc))
      (setq c-arc   (cdr (assoc 10 ed-arc))
            r-arc   (cdr (assoc 40 ed-arc))
            a-start (cdr (assoc 50 ed-arc))
            a-end   (cdr (assoc 51 ed-arc))
      )
      (if (and c-arc r-arc a-start a-end)
        (progn
          (setq d-to-arc (gro--dist-pt-arc pt-t ed-arc))
          (if (<= d-to-arc max-dist)
            (progn
              (if (>= a-end a-start)
                (setq sweep (- a-end a-start))
                (setq sweep (+ (* 2.0 pi) (- a-end a-start)))
              )
              (setq sweep-deg (/ (* sweep 180.0) pi))
              (setq d-sweep (abs (- sweep-deg a-deg)))
              (if (or (<= d-sweep 7.5)
                      (<= (abs (- (abs (- 180.0 sweep-deg)) a-deg)) 7.5)
                  )
                (progn
                  (if (not (member e-arc res-dim-ents))
                    (setq res-dim-ents (cons e-arc res-dim-ents))
                  )
                  (setq p-astart (list (+ (car c-arc) (* r-arc (cos a-start)))
                                       (+ (cadr c-arc) (* r-arc (sin a-start)))
                                 )
                        p-aend   (list (+ (car c-arc) (* r-arc (cos a-end)))
                                       (+ (cadr c-arc) (* r-arc (sin a-end)))
                                 )
                  )
                  (foreach cand-line lines-list
                    (setq led (entget cand-line)
                          lp1 (cdr (assoc 10 led))
                          lp2 (cdr (assoc 11 led))
                    )
                    (if (and lp1 lp2)
                      (progn
                        (setq len-cl (distance (list (car lp1) (cadr lp1)) (list (car lp2) (cadr lp2))))
                        (if (and (> len-cl 0.5) (<= len-cl (max 45.0 (+ r-arc 10.0)))
                                 (not (member cand-line res-dim-ents)))
                          (progn
                            (setq cl-ang (angle (list (car lp1) (cadr lp1)) (list (car lp2) (cadr lp2))))
                            (if (and (or (and (or (<= (distance (gro--p2 lp1) p-astart) 4.0)
                                                  (<= (distance (gro--p2 lp2) p-astart) 4.0))
                                              (< (gro--angle-diff-rad cl-ang a-start) 0.18))
                                         (and (or (<= (distance (gro--p2 lp1) p-aend) 4.0)
                                                  (<= (distance (gro--p2 lp2) p-aend) 4.0))
                                              (< (gro--angle-diff-rad cl-ang a-end) 0.18)))
                                     (or (<= len-cl 45.0)
                                         (gro--chan-dim-tu-do-p cand-line lp1 lp2 p-astart p-aend lines-list arcs-list)))
                              (setq res-dim-ents (cons cand-line res-dim-ents))
                            )
                          )
                        )
                      )
                    )
                  )
                )
              )
            )
          )
        )
      )
    )

    (foreach tc tiny-circles
      (if (<= (distance (car tc) pt-t) (* 3.0 h))
        (if (not (member (nth 2 tc) res-dim-ents))
          (setq res-dim-ents (cons (nth 2 tc) res-dim-ents))
        )
      )
    )
  )
  res-dim-ents
)

(defun gro--phan-loai-net (lay-goc ss)
  (gro--cs-goi "nhannet" 'gro_net_phan_loai_net
    (list lay-goc ss (ssget "X" '((0 . "CIRCLE"))) (ssget "X" '((0 . "ARC"))))
    4)
)

(defun gro--vong-kin-geo (lay-goc ss lines-cont arcs-cont)
  (if (null ss)
    (list nil lines-cont arcs-cont)
    (gro--cs-goi "vongkin" 'gro_net_vong_kin (list lay-goc ss lines-cont arcs-cont) 3)
  )
)

(defun gro--detect-geom-dims (lay-goc ss / lines-cont arcs-cont circles tiny-circles i e ed etype lt
                                           c-pt r-val parsed texts-lin texts-hole texts-ang
                                           new-lin val-num pt-c h promoted tc e-arc a-ed a-s a-e
                                           sw sw-deg d-sw ss-cir-all ss-arc-all extra-hole
                                           dim-lin dim-hole dim-ang all-dims r-hole arcs-dim dau-cong vk-geo kq-pl kq-vk che-cbg bo-cbg che-dk)
  (setq kq-pl        (gro--phan-loai-net lay-goc ss)
        lines-cont   (nth 0 kq-pl)
        arcs-cont    (nth 1 kq-pl)
        circles      (nth 2 kq-pl)
        tiny-circles (nth 3 kq-pl)
  )

  (gro--moc "3b dim: vong kin")
  (setq kq-vk      (gro--vong-kin-geo lay-goc ss lines-cont arcs-cont)
        vk-geo     (nth 0 kq-vk)
        lines-cont (nth 1 kq-vk)
        arcs-cont  (nth 2 kq-vk)
  )
  (if vk-geo
    (gro--princ (strcat "\n[Xu ly net] Bao ve " (itoa (length vk-geo))
                   " net bien dang (vong kin) - khong dung lam net Dim."))
  )

  (gro--moc "3b dim: doc text so")
  (setq parsed (gro--doc-text-3b lay-goc ss))
  (setq texts-lin  (nth 0 parsed)
        texts-hole (nth 1 parsed)
        texts-ang  (nth 2 parsed)
  )

  (gro--moc "3b dim: cung bo goc")
  (setq arcs-dim arcs-cont)
  (if (and arcs-cont (or texts-lin texts-ang))
    (progn
      (setq che-cbg (gro--che-do-buoc "cungbogoc"))
      (if (= che-cbg "cs")
        (setq bo-cbg   (cadr (gro--cs-goi "cungbogoc" 'gro_net_cung_bo_goc
                                (list ss arcs-cont (gro--cbg-texts (append texts-lin texts-ang))) 2))
              arcs-dim (vl-remove-if '(lambda (a) (member a bo-cbg)) arcs-cont)
        )
        (progn
          (if (= che-cbg "ab")
            (vl-catch-all-apply 'gro_net_cung_bo_goc
              (list "ab" ss arcs-cont (gro--cbg-texts (append texts-lin texts-ang))))
          )
          (setq dau-cong nil i 0)
          (if ss
            (while (< i (sslength ss))
              (setq e (ssname ss i) i (1+ i))
              (if (member (cdr (assoc 0 (entget e))) '("LINE" "ARC" "LWPOLYLINE" "POLYLINE" "SPLINE" "ELLIPSE"))
                (setq dau-cong (cons e dau-cong))
              )
            )
          )
          (foreach e arcs-cont (if (not (member e dau-cong)) (setq dau-cong (cons e dau-cong))))
          (setq dau-cong (mapcar '(lambda (x) (list x (vlax-curve-getStartPoint x) (vlax-curve-getEndPoint x))) dau-cong)
                arcs-dim (vl-remove-if '(lambda (a) (and (gro--cung-gan-text-p a (append texts-lin texts-ang))
                                                         (gro--cung-bo-goc-p a dau-cong)))
                                       arcs-cont)
          )
          (if (= che-cbg "ab")
            (vl-catch-all-apply 'gro_net_ab
              (cons "cungbogoc"
                    (mapcar '(lambda (a) (strcat (cdr (assoc 5 (entget a))) "|bo=1"))
                            (vl-remove-if '(lambda (a) (member a arcs-dim)) arcs-cont))))
          )
        )
      )
      (if (< (length arcs-dim) (length arcs-cont))
        (gro--princ (strcat "\n[Xu ly net] Bo qua " (itoa (- (length arcs-cont) (length arcs-dim)))
                       " cung bo goc bien dang (noi tiep tuyen) khi khop dim goc."))
      )
    )
  )

  (setq che-dk (gro--che-do-buoc "dimkhop3b"))
  (if (= che-dk "cs")
    (progn
      (gro--moc "3b dim: khop dim (C#)")
      (cadr (gro--cs-goi "dimkhop3b" 'gro_net_dim_khop_3b
              (list texts-lin texts-hole texts-ang lines-cont arcs-dim tiny-circles) 2))
    )
  (progn
  (if (= che-dk "ab")
    (vl-catch-all-apply 'gro_net_dim_khop_3b (list "ab" texts-lin texts-hole texts-ang lines-cont arcs-dim tiny-circles))
  )
  (gro--moc "3b dim: nang dim goc")
  (if texts-lin
    (progn
      (setq new-lin nil)
      (foreach item texts-lin
        (setq val-num  (nth 2 item)
              pt-c     (nth 3 item)
              h        (nth 5 item)
              promoted nil
        )
        (if (and (>= val-num 5.0) (<= val-num 175.0))
          (progn
            (if tiny-circles
              (foreach tc tiny-circles
                (if (and (null promoted) (<= (distance (car tc) pt-c) (* 3.0 h)))
                  (setq promoted T)
                )
              )
            )
            (if (and (null promoted) arcs-dim (<= val-num 95.0))
              (foreach e-arc arcs-dim
                (if (null promoted)
                  (progn
                    (setq a-ed (entget e-arc))
                    (if (<= (gro--dist-pt-arc pt-c a-ed) (max 50.0 (* 6.0 h)))
                      (progn
                        (setq a-s (cdr (assoc 50 a-ed))
                              a-e (cdr (assoc 51 a-ed))
                        )
                        (if (and a-s a-e)
                          (progn
                            (if (>= a-e a-s)
                              (setq sw (- a-e a-s))
                              (setq sw (+ (* 2.0 pi) (- a-e a-s)))
                            )
                            (setq sw-deg (/ (* sw 180.0) pi)
                                  d-sw   (abs (- sw-deg val-num))
                            )
                            (if (<= d-sw 6.0)
                              (setq promoted T)
                            )
                          )
                        )
                      )
                    )
                  )
                )
              )
            )
          )
        )
        (if promoted
          (setq texts-ang (cons item texts-ang))
          (setq new-lin (cons item new-lin))
        )
      )
      (setq texts-lin (reverse new-lin))
    )
  )

  (gro--moc "3b dim: khop lo / leader")
  (setq dim-hole nil)
  (foreach item texts-hole
    (setq r-hole (gro--geom-match-hole-leaders (list item) lines-cont circles arcs-cont))
    (if r-hole
      (setq dim-hole (append r-hole dim-hole))
      (if (nth 7 item) (setq texts-lin (cons item texts-lin)))
    )
  )
  (gro--moc "3b dim: khop dim dai")
  (setq dim-lin  (gro--dim-dai-3b texts-lin lines-cont))
  (gro--moc "3b dim: khop dim goc")
  (setq dim-ang  (gro--geom-match-angular-dims texts-ang arcs-dim lines-cont tiny-circles))

  (gro--moc "3b dim: hop nhat")
  (setq all-dims nil)
  (foreach e (append dim-lin dim-hole dim-ang)
    (if (not (member e all-dims))
      (setq all-dims (cons e all-dims))
    )
  )
  (if (= che-dk "ab")
    (vl-catch-all-apply 'gro_net_ab (cons "dimkhop3b" (mapcar '(lambda (x) (cdr (assoc 5 (entget x)))) all-dims)))
  )
  all-dims
  )
  )
)

(defun gro--khoa-diem (p)
  (strcat (rtos (car p) 2 1) "," (rtos (cadr p) 2 1))
)
(defun gro--dem-them (k ds / v)
  (if (setq v (assoc k ds))
    (subst (cons k (1+ (cdr v))) v ds)
    (cons (cons k 1) ds)
  )
)
(defun gro--es-vong-kin (es / recs e ed p1 p2 deg out r doi)
  (setq recs nil)
  (foreach e es
    (setq ed (entget e))
    (if (and (member (cdr (assoc 0 ed)) '("LINE" "ARC" "LWPOLYLINE" "POLYLINE" "SPLINE"))
             (not (and (member (cdr (assoc 0 ed)) '("LWPOLYLINE" "POLYLINE")) (gro--pline-closed-p e))))
      (progn
        (setq p1 (vl-catch-all-apply 'vlax-curve-getStartPoint (list e))
              p2 (vl-catch-all-apply 'vlax-curve-getEndPoint (list e)))
        (if (and p1 p2 (not (vl-catch-all-error-p p1)) (not (vl-catch-all-error-p p2)))
          (setq recs (cons (list e (gro--khoa-diem p1) (gro--khoa-diem p2)) recs))
        )
      )
    )
  )
  (setq doi T)
  (while (and doi recs)
    (setq doi nil
          deg nil
    )
    (foreach r recs
      (setq deg (gro--dem-them (cadr r) deg)
            deg (gro--dem-them (caddr r) deg)
      )
    )
    (setq out nil)
    (foreach r recs
      (if (and (> (cdr (assoc (cadr r) deg)) 1) (> (cdr (assoc (caddr r) deg)) 1))
        (setq out (cons r out))
        (setq doi T)
      )
    )
    (setq recs out)
  )
  (mapcar 'car recs)
)

(defun gro--detect-dim-color (lay-goc ss / i e ed etype lt c v ss-cont-ents 
                              col-counts circle-cols closed-cols dim-texts txt ss-txt 
                              scores best-c best-score te ted h bb pt-t max-gap 
                              best-e min-d ce d ec cand-c cur-score cv txt-c ss-dims 
                              c-pref item vk
                             ) 
  (setq ss-cont-ents nil
        col-counts   nil
        circle-cols  nil
        closed-cols  nil
        i            0
  )
  (while (< i (sslength ss)) 
    (setq e  (ssname ss i)
          ed (entget e)
          i  (1+ i)
    )
    (if (and (assoc 8 ed) (= (strcase (cdr (assoc 8 ed))) (strcase lay-goc))) 
      (progn 
        (setq etype (cdr (assoc 0 ed)))
        (setq c (gro--entity-color e))
        (cond 
          ((= etype "CIRCLE")
           (if (not (member c circle-cols)) 
             (setq circle-cols (cons c circle-cols))
           )
          )
          ((and (member etype '("LWPOLYLINE" "POLYLINE")) (gro--pline-closed-p e))
           (if (not (member c closed-cols)) 
             (setq closed-cols (cons c closed-cols))
           )
          )
        )
        (if (member etype '("LINE" "LWPOLYLINE" "POLYLINE" "ARC" "SPLINE")) 
          (progn 
            (setq lt (cdr (assoc 6 ed)))
            (if (or (null lt) (= (strcase lt) "BYLAYER")) 
              (setq lt (cdr (assoc 6 (tblsearch "LAYER" lay-goc))))
            )
            (if (null lt) (setq lt "Continuous"))
            (if (= (strcase lt) "CONTINUOUS") 
              (progn 
                (setq ss-cont-ents (cons e ss-cont-ents))
                (setq v (assoc c col-counts))
                (if v 
                  (setq col-counts (subst (cons c (1+ (cdr v))) v col-counts))
                  (setq col-counts (cons (cons c 1) col-counts))
                )
              )
            )
          )
        )
      )
    )
  )

  (foreach vk (gro--es-vong-kin ss-cont-ents)
    (setq c (gro--entity-color vk))
    (if (not (member c closed-cols)) (setq closed-cols (cons c closed-cols)))
  )
  (if (or (null col-counts) (<= (length col-counts) 1)) 
    nil
    (progn 
      (setq scores nil)
      (foreach item col-counts 
        (setq cand-c    (car item)
              cur-score 0.0
        )
        (if (member cand-c circle-cols) 
          (setq cur-score (- cur-score 1000.0))
        )
        (if (member cand-c closed-cols) 
          (setq cur-score (- cur-score 500.0))
        )
        (cond 
          ((or (= cand-c 8) (= cand-c 9))
           (setq cur-score (+ cur-score 15.0))
          )
          ((= cand-c 4)
           (setq cur-score (+ cur-score 5.0))
          )
          ((= cand-c 7)
           (setq cur-score (- cur-score 20.0))
          )
        )
        (setq scores (cons (cons cand-c cur-score) scores))
      )

      (setq dim-texts nil
            i         0
      )
      (while (< i (sslength ss)) 
        (setq e  (ssname ss i)
              ed (entget e)
              i  (1+ i)
        )
        (setq etype (cdr (assoc 0 ed)))
        (if (member etype '("TEXT" "MTEXT")) 
          (progn 
            (setq txt (cdr (assoc 1 ed)))
            (if txt (setq txt (bg--mtext-strip txt)))
            (if 
              (and txt 
                   (wcmatch txt "*#*")
                   (not 
                     (wcmatch (strcase txt) 
                              "*T=*,*T =*,*JASM*,*NO.*,*SCALE*,*DWG*"
                     )
                   )
                   (not (or (member 26522 (bg--codes txt)) (member 26412 (bg--codes txt))))
                   (< (strlen txt) 20)
              )
              (setq dim-texts (cons e dim-texts))
            )
          )
        )
      )

      (if (null dim-texts) 
        (progn 
          (setq ss-txt (ssget "X" 
                              '((0 . "TEXT,MTEXT") (8 . "1-SUNPOU,0,*DIM*,*TEXT*,*SUNPOU*,DEFPOINTS,*GHI*,*MOJI*,*SUN*"))
                       )
          )
          (if ss-txt 
            (progn 
              (setq i 0)
              (while (< i (sslength ss-txt)) 
                (setq e  (ssname ss-txt i)
                      ed (entget e)
                      i  (1+ i)
                )
                (setq txt (cdr (assoc 1 ed)))
                (if txt (setq txt (bg--mtext-strip txt)))
                (if 
                  (and txt 
                       (wcmatch txt "*#*")
                       (not 
                         (wcmatch (strcase txt) 
                                  "*T=*,*T =*,*JASM*,*NO.*,*SCALE*,*DWG*"
                         )
                       )
                       (not (or (member 26522 (bg--codes txt)) (member 26412 (bg--codes txt))))
                       (< (strlen txt) 20)
                  )
                  (setq dim-texts (cons e dim-texts))
                )
              )
            )
          )
        )
      )

      (foreach te dim-texts 
        (setq ted (entget te)
              h   (cdr (assoc 40 ted))
        )
        (if (or (null h) (<= h 0)) (setq h 5.0))

        (setq txt-c (gro--entity-color te))
        (setq v (assoc txt-c scores))
        (if v 
          (setq scores (subst (cons txt-c (+ (cdr v) 5.0)) v scores))
        )

        (setq bb (gro--bbox te))
        (if bb 
          (setq pt-t (list (/ (+ (nth 0 bb) (nth 2 bb)) 2.0) 
                           (/ (+ (nth 1 bb) (nth 3 bb)) 2.0)
                     )
          )
          (setq pt-t (cdr (assoc 10 ted)))
        )
        (if pt-t 
          (progn 
            (setq max-gap (max 40.0 (* 5.0 h)))
            (setq best-e nil
                  min-d  1e9
            )
            (foreach ce ss-cont-ents 
              (setq d (gro--dist-pt-ent pt-t ce))
              (if (< d min-d) 
                (setq min-d  d
                      best-e ce
                )
              )
            )
            (if (and best-e (< min-d max-gap)) 
              (progn 
                (setq ec (gro--entity-color best-e))
                (setq v (assoc ec scores))
                (if v 
                  (setq scores (subst (cons ec 
                                            (+ (cdr v) 
                                               (if (< min-d (max 15.0 (* 2.0 h))) 
                                                 7.0
                                                 3.0
                                               )
                                            )
                                      ) 
                                      v 
                                      scores
                               )
                  )
                )
              )
            )
          )
        )
      )

      (setq ss-dims (ssget "X" '((0 . "DIMENSION,LEADER,MULTILEADER"))))
      (if (and ss-dims (> (sslength ss-dims) 0)) 
        (progn 
          (setq i 0)
          (while (and (< i (sslength ss-dims)) (< i 100)) 
            (setq e (ssname ss-dims i)
                  c (gro--entity-color e)
                  i (1+ i)
                  v (assoc c scores)
            )
            (if v 
              (setq scores (subst (cons c (+ (cdr v) 20.0)) v scores))
            )
          )
        )
      )

      (setq best-c     nil
            best-score -9999.0
      )
      (foreach item scores 
        (if (> (cdr item) best-score) 
          (setq best-score (cdr item)
                best-c     (car item)
          )
        )
      )

      (if (or (null best-c) (<= best-score 0.0)) 
        (progn 
          (setq best-c nil)
          (foreach c-pref '(8 9 4) 
            (if 
              (and (null best-c) 
                   (assoc c-pref col-counts) 
                   (not (member c-pref circle-cols)) 
                   (not (member c-pref closed-cols))
              )
              (setq best-c c-pref)
            )
          )
        )
      )

      (if (and best-c (assoc best-c col-counts) (not (member best-c circle-cols))) 
        best-c
        nil
      )
    )
  )
)

(defun gro--tat-plot-layer (lay / lay-obj doc d en)
  (if (and lay (/= lay ""))
    (progn
      (vl-catch-all-apply
        (function
          (lambda ()
            (setq doc     (vla-get-activedocument (vlax-get-acad-object))
                  lay-obj (vla-item (vla-get-layers doc) lay)
            )
            (if (vlax-property-available-p lay-obj 'plottable T)
              (vla-put-plottable lay-obj :vlax-false)
            )
          )
        )
       nil)
      (vl-catch-all-apply
        (function
          (lambda ()
            (setq en (tblobjname "LAYER" lay))
            (if en
              (progn
                (setq d (entget en))
                (if (assoc 290 d)
                  (setq d (subst '(290 . 0) (assoc 290 d) d))
                  (setq d (append d '((290 . 0))))
                )
                (entmod d)
              )
            )
          )
        )
       nil)
    )
  )
)

(defun gro--tat-plot-cac-layer-canh-bao (/ doc layers lay-obj name tb)
  (setq tb (tblnext "LAYER" T))
  (while tb
    (setq name (cdr (assoc 2 tb)))
    (if (and name (wcmatch (strcase name) "CANH_BAO_*"))
      (gro--tat-plot-layer name)
    )
    (setq tb (tblnext "LAYER"))
  )
  (vl-catch-all-apply
    (function
      (lambda ()
        (setq doc    (vla-get-activedocument (vlax-get-acad-object))
              layers (vla-get-layers doc)
        )
        (vlax-for lay-obj layers
          (setq name (vla-get-name lay-obj))
          (if (and name (wcmatch (strcase name) "CANH_BAO_*"))
            (if (vlax-property-available-p lay-obj 'plottable T)
              (vla-put-plottable lay-obj :vlax-false)
            )
          )
        )
      )
    )
   nil)
)

(defun gro--ensure-layer (lay col lt / tb is-cb) 
  (setq is-cb (wcmatch (strcase lay) "CANH_BAO_*"))
  (if (null (tblsearch "LAYER" lay)) 
    (vl-catch-all-apply 
      (function entmake)
      (list 
        (list '(0 . "LAYER") 
              '(100 . "AcDbSymbolTableRecord")
              '(100 . "AcDbLayerTableRecord")
              (cons 2 lay)
              (cons 70 0)
              (cons 62 col)
              (cons 6 (if (tblsearch "LTYPE" lt) lt "Continuous"))
              (cons 290 (if is-cb 0 1))
        )
      )
    )
  )
  (if is-cb (gro--tat-plot-layer lay))
  lay
)

(defun gro--chuyen-layer (e lay-moi set-bylayer / d)
  (setq d (entget e))
  (if gro--ab-cl-bat (setq gro--ab-cl (cons (strcat (cdr (assoc 5 d)) "|lop=" lay-moi) gro--ab-cl)))
  (if (assoc 8 d) 
    (setq d (subst (cons 8 lay-moi) (assoc 8 d) d))
    (setq d (append d (list (cons 8 lay-moi))))
  )
  (if set-bylayer 
    (progn 
      (if (assoc 6 d) 
        (setq d (subst (cons 6 "ByLayer") (assoc 6 d) d))
      )
      (if (assoc 62 d) 
        (setq d (subst (cons 62 256) (assoc 62 d) d))
      )
    )
  )
  (entmod d)
  (entupd e)
)

(defun gro--ent-center (e / obj minp maxp p1 p2 d etype) 
  (setq d     (entget e)
        etype (cdr (assoc 0 d))
  )
  (cond 
    ((= etype "LINE")
     (setq p1 (cdr (assoc 10 d))
           p2 (cdr (assoc 11 d))
     )
     (list (/ (+ (car p1) (car p2)) 2.0) 
           (/ (+ (cadr p1) (cadr p2)) 2.0)
           0.0
     )
    )
    ((member etype '("CIRCLE" "ARC" "TEXT" "MTEXT" "POINT"))
     (cdr (assoc 10 d))
    )
    (t
     (setq obj (vl-catch-all-apply (function vlax-ename->vla-object) (list e)))
     (if 
       (and obj 
            (not (vl-catch-all-error-p obj))
            (not 
              (vl-catch-all-error-p 
                (vl-catch-all-apply 
                  (function vla-getboundingbox)
                  (list obj 'minp 'maxp)
                )
              )
            )
       )
       (progn 
         (setq p1 (vlax-safearray->list minp)
               p2 (vlax-safearray->list maxp)
         )
         (list (/ (+ (car p1) (car p2)) 2.0) 
               (/ (+ (cadr p1) (cadr p2)) 2.0)
               0.0
         )
       )
       (cdr (assoc 10 d))
     )
    )
  )
)

(defun gro--group-bbox (enames / bmin bmax e obj minp maxp p1 p2) 
  (setq bmin nil
        bmax nil
  )
  (foreach e enames 
    (if (and e (entget e)) 
      (progn 
        (setq obj (vl-catch-all-apply (function vlax-ename->vla-object) (list e)))
        (if 
          (and obj 
               (not (vl-catch-all-error-p obj))
               (not 
                 (vl-catch-all-error-p 
                   (vl-catch-all-apply 
                     (function vla-getboundingbox)
                     (list obj 'minp 'maxp)
                   )
                 )
               )
          )
          (progn 
            (setq p1 (vlax-safearray->list minp)
                  p2 (vlax-safearray->list maxp)
            )
            (if (null bmin) 
              (setq bmin (list (car p1) (cadr p1))
                    bmax (list (car p2) (cadr p2))
              )
              (setq bmin (list (min (car bmin) (car p1)) 
                               (min (cadr bmin) (cadr p1))
                         )
                    bmax (list (max (car bmax) (car p2)) 
                               (max (cadr bmax) (cadr p2))
                         )
              )
            )
          )
        )
      )
    )
  )
  (if (and bmin bmax) 
    (list bmin bmax)
  )
)

(defun gro--cap-nhat-ds-xln (ds / out grp lt enames enames-alive lay-goc cur-lay e) 
  (setq out nil)
  (foreach grp ds 
    (setq lt           (nth 0 grp)
          enames       (nth 1 grp)
          lay-goc      (nth 2 grp)
          enames-alive nil
    )
    (foreach e enames 
      (if (and e (entget e)) 
        (progn 
          (setq cur-lay (cdr (assoc 8 (entget e))))
          (if (= (strcase cur-lay) (strcase lay-goc)) 
            (setq enames-alive (cons e enames-alive))
          )
        )
      )
    )
    (if enames-alive 
      (setq out (cons (list lt (reverse enames-alive) lay-goc) out))
    )
  )
  (reverse out)
)

(defun gro--hien-dialog-xln (ds / dcl dch n cur-sel grp lt enames ss-grp bb p1 p2 dx 
                             dy margin msg total-cnt res
                            ) 
  (setq ds                          (gro--cap-nhat-ds-xln ds)
        gro--xln-danh-sach-chua-doi ds
        res                         nil
  )
  (if (or (null ds) (= 0 (length ds))) 
    (progn 
      (setq msg "Khong con net nao chua doi!\n(Toan bo cac doi tuong da duoc chuyen sang layer tieu chuan hoac da xoa).")
      (gro--princ (strcat "\n[Xu ly net] " msg))
      (gro--alert msg)
      nil
    )
    (progn 
      (setq dcl (gro--dcl-path))
      (gro--write-dcl dcl)
      (setq dch (load_dialog dcl))
      (if (and (> dch 0) (new_dialog "xln_dlg" dch)) 
        (progn 
          (start_list "xln_list" 3)
          (setq total-cnt 0)
          (foreach grp ds 
            (setq total-cnt (+ total-cnt (length (nth 1 grp))))
            (add_list 
              (strcat "Net: " 
                      (nth 0 grp)
                      "  ---  So luong: "
                      (itoa (length (nth 1 grp)))
                      " doi tuong"
              )
            )
          )
          (end_list)
          (set_tile "xln_list" "0")
          (setq cur-sel 0)
          (action_tile "xln_list" 
                       "(setq cur-sel (atoi $value)) (if (= $reason 4) (done_dialog 2))"
          )
          (action_tile "btn_zoom" "(done_dialog 2)")
          (action_tile "btn_close" "(done_dialog 0)")
          (action_tile "cancel" "(done_dialog 0)")
          (setq n (start_dialog))
          (unload_dialog dch)
          (if (= n 2) 
            (if (and cur-sel (>= cur-sel 0) (< cur-sel (length ds))) 
              (progn 
                (setq grp    (nth cur-sel ds)
                      lt     (nth 0 grp)
                      enames (nth 1 grp)
                      ss-grp (ssadd)
                )
                (foreach e enames 
                  (if (entget e) (ssadd e ss-grp))
                )
                (if (> (sslength ss-grp) 0) 
                  (progn 
                    (sssetfirst ss-grp ss-grp)
                    (gro--princ 
                      (strcat "\nDa SELECT (chon) " 
                              (itoa (sslength ss-grp))
                              " doi tuong thuoc nhom net \""
                              lt
                              "\" tren man hinh CAD (hien Grips san sang sua/chuyen layer)."
                              "\nGo lenh DSN (hoac XLNDS) de mo lai danh sach nay."
                      )
                    )
                    (setq res T)
                  )
                  (gro--princ "\nCac doi tuong trong nhom da khong con tren ban ve.")
                )
              )
            )
          )
        )
        (if (> dch 0) (unload_dialog dch))
      )
      res
    )
  )
)

(defun gro--xu-ly-net (lay-goc ss-in im-lang auto-dim mau-dim / ss i e ed etype lt c 
                       mau-dim-chot dim-geom-set cnt-k cnt-dim cnt-g cnt-t cnt-0 unconverted 
                       grp-tbl found item msg msg-con vong-kin ds-cong che-cl kq-cl
                      )
  (if (or (null lay-goc) (= lay-goc "") (null (tblsearch "LAYER" lay-goc))) 
    (gro--princ 
      (strcat "\n[Xu ly net] Layer goc khong hop le: \"" 
              (if lay-goc lay-goc "")
              "\""
      )
    )
    (progn 
      (if (null ss-in) 
        (setq ss (ssget "X" (list (cons 8 lay-goc) '(-4 . "<NOT") '(-3 ("GRO_CHUP_COPY")) '(-4 . "NOT>"))))
        (setq ss ss-in)
      )
      (if (or (null ss) (= (sslength ss) 0)) 
        (progn 
          (setq msg (strcat "Layer goc \"" 
                            lay-goc
                            "\" khong co doi tuong nao de chuyen!"
                    )
                gro--xln-danh-sach-chua-doi nil
          )
          (gro--princ (strcat "\n[Xu ly net] " msg))
          (gro--alert msg)
        )
        (progn 
          (gro--ensure-layer "0-KAKOU" 7 "Continuous")
          (gro--ensure-layer "3-KEGAKI" 1 "Continuous")
          (gro--ensure-layer "1-SUNPOU" 7 "Continuous")

          (if auto-dim 
            (progn 
              (gro--moc "3b dim: phan loai net")
              (setq dim-geom-set (gro--detect-geom-dims lay-goc ss))
              (if (and dim-geom-set (> (length dim-geom-set) 0))
                (gro--princ (strcat "\n[Xu ly net] Nhan dien theo hinh hoc: Tim thay " 
                               (itoa (length dim-geom-set)) 
                               " net Dim (Dai, Phi/Lo, Goc)."
                        )
                )
                (gro--princ "\n[Xu ly net] Khong phat hien net Dim theo hinh hoc.")
              )
              (setq mau-dim-chot nil)
              (if mau-dim-chot 
                (gro--princ 
                  (strcat "\n[Xu ly net] Mau net Dim bo tro: " 
                          (gro--ten-mau mau-dim-chot)
                  )
                )
                (if (null dim-geom-set)
                  (gro--princ "\n[Xu ly net] Khong co mau net Dim rieng biet (toan bo net Continuous duoc giu lam net cat 0-KAKOU).")
                )
              )
            )
            (progn
              (setq dim-geom-set nil
                    mau-dim-chot mau-dim
              )
              (gro--princ
                (if mau-dim-chot
                  (strcat "\n[Xu ly net] Dung mau net Dim thu cong: " (gro--ten-mau mau-dim-chot))
                  "\n[Xu ly net] Khong xu ly net Dim (tat tu nhan dien)."
                )
              )
            )
          )
          (if mau-dim-chot (setq gro--mau-dim-xln mau-dim-chot))
          (setq vong-kin nil)
          (if (and (null auto-dim) mau-dim-chot)
            (progn
              (setq ds-cong nil i 0)
              (while (< i (sslength ss))
                (setq e (ssname ss i) i (1+ i))
                (if (= (strcase (cdr (assoc 8 (entget e)))) (strcase lay-goc)) (setq ds-cong (cons e ds-cong)))
              )
              (setq vong-kin (gro--es-vong-kin ds-cong))
              (if vong-kin
                (gro--princ (strcat "\n[Xu ly net] Giu " (itoa (length vong-kin))
                               " net ghep thanh vong kin (bien dang) - khong doi theo mau Dim."))
              )
            )
          )

          (gro--moc "3b: chuyen layer tung doi tuong")
          (setq cnt-k                       0
                cnt-dim                     0
                cnt-g                       0
                cnt-t                       0
                cnt-0                       0
                unconverted                 nil
                gro--xln-danh-sach-chua-doi nil
                i                           0
          )
          (setq che-cl (if (and (null auto-dim) mau-dim-chot) "lisp" (gro--che-do-buoc "chuyenlayer3b")))
          (cond
            ((= che-cl "cs")
             (setq kq-cl       (gro--cs-goi "chuyenlayer3b" 'gro_net_chuyen_layer_3b (list lay-goc ss dim-geom-set) 6)
                   cnt-k       (nth 0 kq-cl)
                   cnt-dim     (nth 1 kq-cl)
                   cnt-g       (nth 2 kq-cl)
                   cnt-t       (nth 3 kq-cl)
                   cnt-0       (nth 4 kq-cl)
                   unconverted (nth 5 kq-cl)
                   i           (sslength ss)
             )
            )
            ((= che-cl "ab")
             (vl-catch-all-apply 'gro_net_chuyen_layer_3b (list "ab" lay-goc ss dim-geom-set))
             (setq gro--ab-cl nil gro--ab-cl-bat T)
            )
          )
          (while (< i (sslength ss))
            (setq e  (ssname ss i)
                  ed (entget e '("GRO_CHUP_COPY"))
                  i  (1+ i)
            )
            (if (and (= (strcase (cdr (assoc 8 ed))) (strcase lay-goc))
                     (not (and (assoc -3 ed) (assoc "GRO_CHUP_COPY" (cdr (assoc -3 ed))))))
              (progn 
                (setq etype (cdr (assoc 0 ed)))
                (setq lt (cdr (assoc 6 ed)))
                (if (or (null lt) (= (strcase lt) "BYLAYER")) 
                  (setq lt (cdr (assoc 6 (tblsearch "LAYER" lay-goc))))
                )
                (if (null lt) (setq lt "Continuous"))
                (setq c (gro--entity-color e))
                (cond 
                  ((and dim-geom-set (member e dim-geom-set))
                   (gro--chuyen-layer e "1-SUNPOU" T)
                   (setq cnt-dim (1+ cnt-dim))
                  )
                  ((and 
                     (null auto-dim)
                     mau-dim-chot
                     (member etype 
                             '("LINE" "LWPOLYLINE" "POLYLINE" "ARC" "SPLINE")
                     )
                     (= (strcase lt) "CONTINUOUS")
                     (= c mau-dim-chot)
                     (not (gro--pline-closed-p e))
                     (not (member e vong-kin))
                   )
                   (gro--chuyen-layer e "1-SUNPOU" T)
                   (setq cnt-dim (1+ cnt-dim))
                  )
                  ((and 
                     (member etype 
                             '("LINE" "LWPOLYLINE" "POLYLINE" "ARC" "CIRCLE" "SPLINE" 
                               "ELLIPSE"
                              )
                     )
                     (= (strcase lt) "CONTINUOUS")
                   )
                   (gro--chuyen-layer e "0-KAKOU" T)
                   (setq cnt-k (1+ cnt-k))
                  )
                  ((and 
                     (member etype 
                             '("LINE" "LWPOLYLINE" "POLYLINE" "ARC" "CIRCLE" "SPLINE" 
                               "ELLIPSE"
                              )
                     )
                     (= (strcase lt) "CENTER1")
                    )
                    (gro--chuyen-layer e "3-KEGAKI" T)
                    (setq cnt-g (1+ cnt-g))
                  )
                  ((member etype 
                           '("TEXT" "MTEXT" "DIMENSION" "LEADER" "MULTILEADER")
                   )
                   (gro--chuyen-layer e "1-SUNPOU" T)
                   (setq cnt-t (1+ cnt-t))
                  )
                  (t
                   (setq cnt-0 (1+ cnt-0))
                   (setq unconverted (cons (list e lt) unconverted))
                  )
                )
              )
            )
          )
          (if gro--ab-cl-bat
            (progn
              (setq gro--ab-cl-bat nil)
              (vl-catch-all-apply 'gro_net_ab (cons "chuyenlayer3b" gro--ab-cl))
              (setq gro--ab-cl nil)
            )
          )
          (if unconverted 
            (progn 
              (setq grp-tbl nil)
              (foreach item unconverted 
                (setq e     (car item)
                      lt    (cadr item)
                      found (assoc lt grp-tbl)
                )
                (if found 
                  (setq grp-tbl (subst (list lt (cons e (cadr found))) 
                                       found
                                       grp-tbl
                                )
                  )
                  (setq grp-tbl (cons (list lt (list e)) grp-tbl))
                )
              )
              (setq gro--xln-danh-sach-chua-doi (mapcar 
                                                  '(lambda (x) 
                                                     (list (car x) 
                                                           (reverse (cadr x))
                                                           lay-goc
                                                     )
                                                   )
                                                  (reverse grp-tbl)
                                                )
              )
            )
          )

          (gro--princ 
            (strcat "\n[Xu ly net] Hoan tat chuyen doi layer:" 
                    "\n  + "
                    (itoa cnt-k)
                    " net cat Continuous -> 0-KAKOU"
                    (strcat "\n  + " (itoa cnt-dim) " net Dim"
                            (if mau-dim-chot (strcat " (" (gro--ten-mau mau-dim-chot) ")") " (hinh hoc)")
                            " -> 1-SUNPOU")
                    "\n  + "
                    (itoa cnt-g)
                    " net Center1 -> 3-KEGAKI"
                    "\n  + "
                    (itoa cnt-t)
                    " text -> 1-SUNPOU (Color ByLayer)"
            )
          )
          (if (= cnt-0 0) 
            (progn 
              (setq msg (strcat "DA DOI HET!\n\n" 
                                "Toan bo "
                                (itoa (+ cnt-k cnt-dim cnt-g cnt-t))
                                " doi tuong tren layer goc \""
                                lay-goc
                                "\"\n"
                                "da duoc chuyen thanh cong:\n"
                                "  - "
                                (itoa cnt-k)
                                " net cat Continuous -> 0-KAKOU\n"
                                (strcat "  - " (itoa cnt-dim) " net Dim"
                                  (if mau-dim-chot (strcat " (" (gro--ten-mau mau-dim-chot) ")") " (hinh hoc)")
                                  " -> 1-SUNPOU\n")
                                "  - "
                                (itoa cnt-g)
                                " net Center1 -> 3-KEGAKI\n"
                                "  - "
                                (itoa cnt-t)
                                " text -> 1-SUNPOU\n\n"
                                "Layer goc khong con doi tuong nao."
                        )
              )
              (gro--princ 
                (strcat "\n[Xu ly net] Da doi het! Khong con doi tuong nao tren layer goc \"" 
                        lay-goc
                        "\"."
                )
              )
              (if (null im-lang) (gro--alert msg))
            )
            (progn 
              (setq msg-con (strcat "\nLayer goc \"" 
                                    lay-goc
                                    "\" con lai "
                                    (itoa cnt-0)
                                    " doi tuong giu nguyen (khong doi):"
                            )
              )
              (foreach grp gro--xln-danh-sach-chua-doi 
                (setq msg-con (strcat msg-con 
                                      "\n  * Net "
                                      (nth 0 grp)
                                      ": "
                                      (itoa (length (nth 1 grp)))
                                      " doi tuong"
                              )
                )
              )
              (gro--princ msg-con)
              (if (null im-lang) 
                (progn 
                  (gro--alert 
                    (strcat "THONG BAO: Layer goc \"" 
                            lay-goc
                            "\" con lai "
                            (itoa cnt-0)
                            " doi tuong giu nguyen:\n\n"
                            (apply 'strcat 
                                   (mapcar 
                                     '(lambda (g) 
                                        (strcat "  - Net " 
                                                (nth 0 g)
                                                ": "
                                                (itoa (length (nth 1 g)))
                                                " doi tuong\n"
                                        )
                                      )
                                     gro--xln-danh-sach-chua-doi
                                   )
                            )
                            "\n(Cac doi tuong nay duoc GIU NGUYEN tren layer goc).\n"
                            "Bam OK de mo hop thoai xem kiem tra tung nhom net."
                    )
                  )
                  (if (or (vl-symbol-value 'gro_net_dst) (gro--nap-net))
                    (c:dst)
                    (gro--hien-dialog-xln gro--xln-danh-sach-chua-doi)
                  )
                )
                (gro--princ "\n  -> Go lenh DST de mo bang quan ly kiem tra nhom net (Tab 2: Net Chua Doi).")
              )
            )
          )
          (sssetfirst nil nil)
          (setq gro--xln-ket-qua (list lay-goc cnt-k cnt-g cnt-t cnt-0 
                                       gro--xln-danh-sach-chua-doi "OK"
                                 )
          )
          gro--xln-ket-qua
        )
      )
    )
  )
)

(defun c:xln (/ *error* ent lay ss opt-pick auto-dim mau-dim) 
  (defun *error* (m) 
    (if (and m (not (wcmatch (strcase m) "*BREAK,*CANCEL*,*EXIT*"))) 
      (gro--princ (strcat "\nLoi: " m))
    )
    (princ)
  )
  (gro--princ "\n=== CHUONG TRINH XU LY NET & CHUYEN LAYER ===")
  (setq gro--xln-danh-sach-chua-doi nil
        gro--xln-ket-qua            nil
  )
  (setq ent (entsel "\nChon 1 doi tuong tren layer goc can chuyen <hoac ENTER de nhap ten>: "))
  (if ent 
    (setq lay (cdr (assoc 8 (entget (car ent)))))
    (progn 
      (if 
        (or (null (boundp 'gro--layer-xln)) 
            (null gro--layer-xln)
            (null (tblsearch "LAYER" gro--layer-xln))
        )
        (setq gro--layer-xln (car (car (gro--layer-xln-ds))))
      )
      (setq lay (getstring 
                  (strcat "\nNhap ten layer goc" 
                          (if (and (boundp 'gro--layer-xln) gro--layer-xln) 
                            (strcat " <" gro--layer-xln ">: ")
                            ": "
                          )
                  )
                )
      )
      (if (and (= lay "") (boundp 'gro--layer-xln) gro--layer-xln) 
        (setq lay gro--layer-xln)
      )
    )
  )
  (if (or (null lay) (= lay "") (null (tblsearch "LAYER" lay))) 
    (gro--princ 
      (strcat "\nLayer \"" (if lay lay "") "\" khong hop le hoac khong ton tai.")
    )
    (progn 
      (setq gro--layer-xln lay)
      (gro--reg-write-str "layer_xln" gro--layer-xln)
      (gro--princ (strcat "\nLayer goc da chon: " lay))
      (setq opt-pick (entsel "\nChon 1 net Dim mau (LINE / PLINE / ARC) <hoac ENTER de tu dong nhan dien>: "))
      (if opt-pick 
        (setq auto-dim nil
              mau-dim  (gro--entity-color (car opt-pick))
        )
        (setq auto-dim T
              mau-dim  (if (and (boundp 'gro--mau-dim-xln) gro--mau-dim-xln) 
                         gro--mau-dim-xln
                         4
                       )
        )
      )
      (gro--princ "\nQuet chon cac net can chuyen (hoac bam ENTER de xu ly TOAN BO layer nay): ")
      (setq ss (ssget (list (cons 8 lay))))
      (gro--xu-ly-net lay ss nil auto-dim mau-dim)
    )
  )
  (princ)
)

(defun c:cln () (c:xln))

(defun c:dsn ()
  (gro--princ "\n[DSN] Mo tab Error trong Guro (OHTA TOOL)...")
  (cond
    ((vl-symbol-value 'gro_net_dsn)
     (gro_net_dsn)
    )
    (T (c:dst))
  )
  (princ)
)

(defun c:xlnds () (c:dsn))


(defun gro--khoang-cach-bb (bb1 bb2 / dx dy) 
  (setq dx (max 0.0 
                (max (- (car bb1) (caddr bb2)) 
                     (- (car bb2) (caddr bb1))
                )
           )
        dy (max 0.0 
                (max (- (cadr bb1) (cadddr bb2)) 
                     (- (cadr bb2) (cadddr bb1))
                )
           )
  )
  (sqrt (+ (* dx dx) (* dy dy)))
)

(defun gro--bb-overlap-ratio (bb1 bb2 / x1 y1 x2 y2 x3 y3 x4 y4 w1 h1 w2 h2 xo yo rx 
                              ry
                             ) 
  (setq x1 (car bb1)
        y1 (cadr bb1)
        x2 (caddr bb1)
        y2 (cadddr bb1)
        x3 (car bb2)
        y3 (cadr bb2)
        x4 (caddr bb2)
        y4 (cadddr bb2)
        w1 (- x2 x1)
        h1 (- y2 y1)
        w2 (- x4 x3)
        h2 (- y4 y3)
        xo (- (min x2 x4) (max x1 x3))
        yo (- (min y2 y4) (max y1 y3))
        rx (if (and (> w1 0.0) (> w2 0.0) (> xo 0.0)) 
             (/ (float xo) (min w1 w2))
             0.0
           )
        ry (if (and (> h1 0.0) (> h2 0.0) (> yo 0.0)) 
             (/ (float yo) (min h1 h2))
             0.0
           )
  )
  (list rx ry)
)

(defun gro--bb-gop-2 (b1 b2) 
  (if (null b1) 
    b2
    (if (null b2) 
      b1
      (list (min (car b1) (car b2)) 
            (min (cadr b1) (cadr b2))
            (max (caddr b1) (caddr b2))
            (max (cadddr b1) (cadddr b2))
      )
    )
  )
)

(defun gro--ve-khung-rect (bb lay col / x1 y1 x2 y2 res doc spc pl lay-obj) 
  (gro--ensure-layer lay (if col col 4) "Continuous")
  (vl-catch-all-apply
    (function
      (lambda ()
        (setq lay-obj (vla-item (vla-get-layers (vla-get-activedocument (vlax-get-acad-object))) lay))
        (vla-put-freeze lay-obj :vlax-false)
        (vla-put-layeron lay-obj :vlax-true)
        (vla-put-lock lay-obj :vlax-false)
        (if (wcmatch (strcase lay) "CANH_BAO_*")
          (if (vlax-property-available-p lay-obj 'plottable T)
            (vla-put-plottable lay-obj :vlax-false)
          )
        )
      )
    )
   nil)
  (setq x1 (car bb)
        y1 (cadr bb)
        x2 (caddr bb)
        y2 (cadddr bb)
  )
  (setq res (vl-catch-all-apply 
              (function 
                (lambda () 
                  (setq doc (vla-get-activedocument (vlax-get-acad-object))
                        spc (if (= 1 (getvar "CVPORT")) 
                              (vla-get-paperspace doc)
                              (vla-get-modelspace doc)
                            )
                        pl  (vlax-invoke spc 
                                         'addlightweightpolyline
                                         (list x1 y1 x2 y1 x2 y2 x1 y2)
                            )
                  )
                  (if pl 
                    (progn 
                      (vla-put-closed pl :vlax-true)
                      (vla-put-layer pl lay)
                      (if col (vla-put-color pl col))
                      (vla-update pl)
                      (vlax-vla-object->ename pl)
                    )
                  )
                )
              )
             nil)
  )
  (if (or (vl-catch-all-error-p res) (null res)) 
    (entmakex (list '(0 . "LWPOLYLINE")
                    '(100 . "AcDbEntity")
                    (cons 8 lay)
                    (if col (cons 62 col) '(62 . 4))
                    '(100 . "AcDbPolyline")
                    '(90 . 4)
                    '(70 . 1)
                    (list 10 x1 y1)
                    (list 10 x2 y1)
                    (list 10 x2 y2)
                    (list 10 x1 y2)
              )
    )
    res
  )
)

(defun gro--dong-hang-doc-p (s1 s2 khe / b1 b2 w1 w2 xo rx wr dy)
  (setq b1 (nth 2 s1)
        b2 (nth 2 s2)
        w1 (- (caddr b1) (car b1))
        w2 (- (caddr b2) (car b2))
        xo (- (min (caddr b1) (caddr b2)) (max (car b1) (car b2)))
        rx (if (and (> w1 0.0) (> w2 0.0) (> xo 0.0)) (/ (float xo) (min w1 w2)) 0.0)
        wr (if (> (max w1 w2) 0.0) (/ (min w1 w2) (max w1 w2)) 0.0)
        dy (max 0.0 (max (- (cadr b1) (cadddr b2)) (- (cadr b2) (cadddr b1))))
  )
  (and (>= rx 0.90) (<= dy khe))
)

(defun gro--dong-hang-p (s1 s2 / b1 b2 w1 h1 w2 h2 xo yo rx ry dy dx wr hr) 
  (setq b1 (nth 2 s1)
        b2 (nth 2 s2)
        w1 (- (caddr b1) (car b1))
        h1 (- (cadddr b1) (cadr b1))
        w2 (- (caddr b2) (car b2))
        h2 (- (cadddr b2) (cadr b2))
        xo (- (min (caddr b1) (caddr b2)) (max (car b1) (car b2)))
        yo (- (min (cadddr b1) (cadddr b2)) (max (cadr b1) (cadr b2)))
        rx (if (and (> w1 0.0) (> w2 0.0) (> xo 0.0)) 
             (/ (float xo) (min w1 w2))
             0.0
           )
        ry (if (and (> h1 0.0) (> h2 0.0) (> yo 0.0)) 
             (/ (float yo) (min h1 h2))
             0.0
           )
        dy (max 0.0 (max (- (cadr b1) (cadddr b2)) (- (cadr b2) (cadddr b1))))
        dx (max 0.0 (max (- (car b1) (caddr b2)) (- (car b2) (caddr b1))))
        wr (if (> (max w1 w2) 0.0) (/ (min w1 w2) (max w1 w2)) 0.0)
        hr (if (> (max h1 h2) 0.0) (/ (min h1 h2) (max h1 h2)) 0.0)
  )
  (or (and (>= rx 0.90) (<= dy 100.0))
      (and (>= ry 0.90) (<= dx 100.0))
  )
)

(defun gro--quet-hinh (lay-cat khungs-pham-vi notes / ds kq k s)
  (setq ds nil)
  (foreach k khungs-pham-vi
    (setq ds (cons (strcat "K|" (gro--mk-bb-str (if (listp (car k)) (cadr k) k))) ds))
  )
  (foreach k notes
    (setq ds (cons (strcat "P|" (gro--mk-so (car (gro--it-pt k))) "," (gro--mk-so (cadr (gro--it-pt k)))) ds))
  )
  (setq kq (gro--cs-goi "quethinh" 'gro_net_quet_hinh (reverse ds) nil))
  (if (eq (type kq) 'STR)
    (progn (setq gro--loi-khong-kakou T) nil)
    (progn
      (foreach s (cadr kq)
        (if (not (vl-some '(lambda (k) (gro--bb-trung-p (cadr k) (cadr s))) gro--hinh-loi-khung))
          (setq gro--hinh-loi-khung (cons s gro--hinh-loi-khung))
        )
      )
      (car kq)
    )
  )
)

(defun gro--khoang-cach-hinh-text (s-bb t-bb t-pt / sx1 sy1 sx2 sy2 tx1 ty1 tx2 ty2 
                                   xc yc dx dy
                                  ) 
  (setq sx1 (car s-bb)   sy1 (cadr s-bb)   sx2 (caddr s-bb)   sy2 (cadddr s-bb)
        tx1 (car t-bb)   ty1 (cadr t-bb)   tx2 (caddr t-bb)   ty2 (cadddr t-bb)
        xc  (if (and tx1 tx2) (/ (+ tx1 tx2) 2.0) (if t-pt (car t-pt) 0.0))
        yc  (if (and ty1 ty2) (/ (+ ty1 ty2) 2.0) (if t-pt (cadr t-pt) 0.0))
  )
  (if (and (<= sx1 tx1) (>= sx2 tx2) (<= sy1 ty1) (>= sy2 ty2)) 
    0.0
    (progn 
      (setq dx (cond 
                 ((< xc sx1) (- sx1 xc))
                 ((> xc sx2) (- xc sx2))
                 (t 0.0)
               )
      )
      (setq dy (cond 
                 ((< yc sy1) (- sy1 yc))
                 ((> yc sy2) (- yc sy2))
                 (t 0.0)
               )
      )
      (sqrt (+ (* 4.0 dx dx) (* dy dy)))
    )
  )
)


(defun gro--tim-text-gan-nhat (bb texts / best-t min-d d t-pt) 
  (setq best-t nil
        min-d  1e9
  )
  (foreach t-rep texts 
    (setq t-pt (gro--it-pt (nth 1 t-rep))
          d    (gro--khoang-cach-hinh-text bb (nth 2 t-rep) t-pt)
    )
    (if (< d min-d) 
      (setq min-d  d
            best-t (nth 0 t-rep)
      )
    )
  )
  (cons best-t min-d)
)


(defun gro--bao-loi-hinh-cat (/ e-bb)
  (if gro--loi-khong-kakou
    (gro--alert "Khong tim thay bat ky net cat nao tren layer 0-KAKOU!\nToan bo ban ve la text khong tim duoc hinh bien dang.\nChuong trinh da bo qua phan tao Khung_IN.\n(Luu y: Hay chay lenh XLN de chuyen net sang 0-KAKOU truoc).")
  )
  (if gro--hinh-loi-khung
    (progn
      (foreach s gro--hinh-loi-khung
        (setq e-bb (cadr s))
        (gro--ve-khung-rect e-bb "CANH_BAO_KHUNG_CAT" 6)
        (gro--princ (strcat "\n*** CANH BAO: Phat hien KHUNG CAT CHUA NHIEU GHI CHU tai (X="
                       (rtos (car e-bb) 2 1) ", Y=" (rtos (cadr e-bb) 2 1) ") - da khoanh tim."))
      )
      (gro--alert (strcat "Phat hien " (itoa (length gro--hinh-loi-khung))
                     " hinh co chua tu 2 ghi chu tro len tren layer 0-KAKOU!\nNghi ngo day la Khung ban ve bi de nham layer.\nDa khoanh tim tren layer CANH_BAO_KHUNG_CAT."))
      (gro--zoom-vung (cadar gro--hinh-loi-khung))
    )
  )
)

(defun gro--bb-giao-nhau-p (b1 b2)
  (not (or (< (caddr b1) (car b2))
           (> (car b1) (caddr b2))
           (< (cadddr b1) (cadr b2))
           (> (cadr b1) (cadddr b2))
       )
  )
)

(defun gro--bbox-no-text (t-bb h / p)
  (setq p (* 2.0 (if (and h (> h 0.0)) h 5.0)))
  (list (- (car t-bb) p)
        (- (cadr t-bb) p)
        (+ (caddr t-bb) p)
        (+ (cadddr t-bb) p)
  )
)

(defun gro--bbox-no-hinh (s-bb v-bb / w-tam h-tam off-x off-y max-x max-y)
  (setq w-tam (- (caddr s-bb) (car s-bb))
        h-tam (- (cadddr s-bb) (cadr s-bb))
        off-x (max 120.0 (/ w-tam 5.0))
        off-y (max 120.0 (/ h-tam 5.0))
  )
  (if v-bb
    (progn
      (setq max-x (max 120.0 (/ (- (caddr v-bb) (car v-bb)) 10.0))
            max-y (max 120.0 (/ (- (cadddr v-bb) (cadr v-bb)) 10.0))
      )
      (if (> max-x 0.0) (setq off-x (min off-x max-x)))
      (if (> max-y 0.0) (setq off-y (min off-y max-y)))
    )
  )
  (list (- (car s-bb) off-x)
        (- (cadr s-bb) off-y)
        (+ (caddr s-bb) off-x)
        (+ (cadddr s-bb) off-y)
  )
)

(defun gro--vec-make (len val / out)
  (setq out nil)
  (repeat len (setq out (cons val out)))
  out
)

(defun gro--vec-set (vec idx val / i out)
  (setq i 0 out nil)
  (foreach x vec
    (setq out (cons (if (= i idx) val x) out)
          i   (1+ i)
    )
  )
  (reverse out)
)

(defun gro--mat-get (mat r c)
  (nth c (nth r mat))
)

(defun gro--uf-find (parent x / p)
  (setq p (nth x parent))
  (while (/= x p)
    (setq x p
          p (nth x parent)
    )
  )
  x
)

(defun gro--uf-union (parent a b / ra rb)
  (setq ra (gro--uf-find parent a)
        rb (gro--uf-find parent b)
  )
  (if (/= ra rb)
    (gro--vec-set parent ra rb)
    parent
  )
)

(defun gro--hungarian (cost-matrix n / u v p way i j j0 j1 i0 delta cur minv used 
                                       stop-inner stop-way ans
                                      )
  (setq u   (gro--vec-make (1+ n) 0.0)
        v   (gro--vec-make (1+ n) 0.0)
        p   (gro--vec-make (1+ n) 0)
        way (gro--vec-make (1+ n) 0)
  )
  (setq i 1)
  (while (<= i n)
    (setq p    (gro--vec-set p 0 i)
          j0   0
          minv (gro--vec-make (1+ n) 10000000000.0)
          used (gro--vec-make (1+ n) nil)
    )
    (setq stop-inner nil)
    (while (not stop-inner)
      (setq used  (gro--vec-set used j0 T)
            i0    (nth j0 p)
            delta 10000000000.0
            j1    0
            j     1
      )
      (while (<= j n)
        (if (not (nth j used))
          (progn
            (setq cur (- (gro--mat-get cost-matrix (1- i0) (1- j))
                         (+ (nth i0 u) (nth j v))
                      )
            )
            (if (< cur (nth j minv))
              (setq minv (gro--vec-set minv j cur)
                    way  (gro--vec-set way j j0)
              )
            )
            (if (< (nth j minv) delta)
              (setq delta (nth j minv)
                    j1    j
              )
            )
          )
        )
        (setq j (1+ j))
      )
      (setq j 0)
      (while (<= j n)
        (if (nth j used)
          (progn
            (setq u (gro--vec-set u (nth j p) (+ (nth (nth j p) u) delta))
                  v (gro--vec-set v j (- (nth j v) delta))
            )
          )
          (setq minv (gro--vec-set minv j (- (nth j minv) delta)))
        )
        (setq j (1+ j))
      )
      (setq j0 j1)
      (if (= (nth j0 p) 0)
        (setq stop-inner T)
      )
    )
    (setq stop-way nil)
    (while (not stop-way)
      (setq j1 (nth j0 way)
            p  (gro--vec-set p j0 (nth j1 p))
            j0 j1
      )
      (if (= j0 0)
        (setq stop-way T)
      )
    )
    (setq i (1+ i))
  )
  (setq ans (gro--vec-make n -1))
  (setq j 1)
  (while (<= j n)
    (if (/= (nth j p) 0)
      (setq ans (gro--vec-set ans (1- (nth j p)) (1- j)))
    )
    (setq j (1+ j))
  )
  ans
)

(defun gro--ghep-hinh-chinh (shapes text-reps co-vung khungs-pham-vi max-dist /
                             assigned-primary v-list s-cur t-cur v-bb v-idx
                             res-v s-exp t-exp m-cnt k-cnt uf-parent
                             i j ti sj cls c-root c-entry c-t
                             c-s m k n mat row r c c-ans cost tr s d
                            )
  (if (or (null max-dist) (<= max-dist 0.0))
    (setq max-dist 800.0)
  )
  (setq assigned-primary nil)
  (if co-vung
    (progn
      (setq v-idx 0 v-list nil)
      (while (< v-idx (length khungs-pham-vi))
        (setq v-list (cons v-idx v-list)
              v-idx  (1+ v-idx)
        )
      )
      (setq v-list (reverse v-list))
    )
    (setq v-list '(ALL))
  )

  (foreach v-item v-list
    (if (equal v-item 'ALL)
      (setq s-cur shapes
            t-cur text-reps
            v-bb  nil
      )
      (progn
        (setq s-cur (vl-remove-if-not '(lambda (s) (equal (nth 4 s) v-item)) shapes)
              t-cur (vl-remove-if-not '(lambda (tr) (equal (nth 3 tr) v-item)) text-reps)
              v-bb  (if (and khungs-pham-vi (nth v-item khungs-pham-vi))
                      (nth v-item khungs-pham-vi)
                      nil
                    )
        )
      )
    )
    (if (and v-bb (listp (car v-bb)))
      (setq v-bb (cadr v-bb))
    )

    (if (and s-cur t-cur)
      (progn
        (setq s-exp (mapcar '(lambda (s) (list s (gro--bbox-no-hinh (nth 2 s) v-bb))) s-cur)
              t-exp (mapcar '(lambda (tr) (list tr (gro--bbox-no-text (nth 1 tr) (nth 4 tr)))) t-cur)
              m-cnt (length t-exp)
              k-cnt (length s-exp)
        )

        (setq uf-parent (gro--vec-make (+ m-cnt k-cnt) 0)
              i 0
        )
        (while (< i (+ m-cnt k-cnt))
          (setq uf-parent (gro--vec-set uf-parent i i)
                i (1+ i)
          )
        )

        (setq i 0)
        (while (< i m-cnt)
          (setq ti (nth i t-exp)
                j  0
          )
          (while (< j k-cnt)
            (setq sj (nth j s-exp))
            (if (gro--bb-giao-nhau-p (cadr ti) (cadr sj))
              (setq uf-parent (gro--uf-union uf-parent i (+ m-cnt j)))
            )
            (setq j (1+ j))
          )
          (setq i (1+ i))
        )

        (setq cls nil
              i   0
        )
        (while (< i m-cnt)
          (setq c-root  (gro--uf-find uf-parent i)
                c-entry (assoc c-root cls)
          )
          (if (null c-entry)
            (setq cls (cons (list c-root (list i) nil) cls))
            (setq cls (subst (list c-root (cons i (cadr c-entry)) (caddr c-entry))
                             c-entry
                             cls
                      )
            )
          )
          (setq i (1+ i))
        )

        (setq j 0)
        (while (< j k-cnt)
          (setq c-root  (gro--uf-find uf-parent (+ m-cnt j))
                c-entry (assoc c-root cls)
          )
          (if (null c-entry)
            (setq cls (cons (list c-root nil (list j)) cls))
            (setq cls (subst (list c-root (cadr c-entry) (cons j (caddr c-entry)))
                             c-entry
                             cls
                      )
            )
          )
          (setq j (1+ j))
        )

        (foreach c-item cls
          (setq c-t (reverse (cadr c-item))
                c-s (reverse (caddr c-item))
                m   (length c-t)
                k   (length c-s)
          )
          (if (and (> m 0) (> k 0))
            (if (and (= m 1) (= k 1))
              (progn
                (setq tr (nth (car c-t) t-cur)
                      s  (nth (car c-s) s-cur)
                      d  (gro--khoang-cach-hinh-text (nth 2 s) (nth 1 tr) (nth 2 tr))
                )
                (if (<= d max-dist)
                  (setq assigned-primary (cons (cons (nth 0 tr) s) assigned-primary))
                )
              )
              (progn
                (setq n   (max m k)
                      mat nil
                      r   0
                )
                (while (< r n)
                  (setq row nil
                        c   0
                  )
                  (while (< c n)
                    (if (and (< r m) (< c k))
                      (progn
                        (setq tr (nth (nth r c-t) t-cur)
                              s  (nth (nth c c-s) s-cur)
                        )
                        (if (gro--bb-giao-nhau-p (cadr (nth (nth r c-t) t-exp))
                                                 (cadr (nth (nth c c-s) s-exp))
                            )
                          (progn
                            (setq d (gro--khoang-cach-hinh-text (nth 2 s) (nth 1 tr) (nth 2 tr)))
                            (if (<= d max-dist)
                              (setq row (cons d row))
                              (setq row (cons 10000000.0 row))
                            )
                          )
                          (setq row (cons 10000000.0 row))
                        )
                      )
                      (setq row (cons 1000000.0 row))
                    )
                    (setq c (1+ c))
                  )
                  (setq mat (cons (reverse row) mat)
                        r   (1+ r)
                  )
                )
                (setq mat (reverse mat))
                (setq c-ans (gro--hungarian mat n))
                (setq r 0)
                (while (< r m)
                  (setq c (nth r c-ans))
                  (if (and (< c k) (< (gro--mat-get mat r c) 990000.0))
                    (progn
                      (setq tr (nth (nth r c-t) t-cur)
                            s  (nth (nth c c-s) s-cur)
                      )
                      (setq assigned-primary (cons (cons (nth 0 tr) s) assigned-primary))
                    )
                  )
                  (setq r (1+ r))
                )
              )
            )
          )
        )
      )
    )
  )
  assigned-primary
)

(defun gro--it-la-tam-be-p (it cand-items / check-codes check-ent is-bent items e txt L fld el txt-val cd-val) 
  (setq check-codes 
        (lambda (codes / L fld) 
          (if codes 
            (progn 
              (setq L (bg--so-ascii codes))
              (setq fld (gro--fields codes))
              (or (and fld (member (caddr fld) '("m" "k" "*"))) 
                  (member 26354 L)
                  (bg--chua L '(139 200))
                  (bg--chua L '(26354))
                  (bg--chua L '(77 65 71 69))
                  (bg--chua L '(109 97 103 101))
                  (bg--chua L '(66 69 78 68))
                  (bg--chua L '(98 101 110 100))
                  (bg--chua L '(65398 65394 65403 65399))
                  (bg--chua L '(12459 12452 12469 12461))
                  (bg--chua L '(12363 12356 12373 12365))
                  (bg--chua L '(38283 20808))
                  (bg--chua L '(182 178 187 183))
                  (bg--chua L '(131 74 131 67 131 84 131 76))
                  (bg--chua L '(75 65 73 83 65 75 73))
                  (bg--chua L '(107 97 105 115 97 107 105))
              )
            )
          )
        )
  )
  (setq check-ent 
        (lambda (en / el txt-val cd-val) 
          (if (and en (setq el (entget en))) 
            (progn 
              (setq txt-val (cdr (assoc 1 el)))
              (if txt-val 
                (progn
                  (setq cd-val (bg--codes txt-val))
                  (or (member 26354 cd-val)
                      (bg--chua cd-val '(139 200))
                      (bg--chua cd-val '(26354))
                      (bg--chua cd-val '(12459 12452 12469 12461))
                      (bg--chua cd-val '(65398 65394 65403 65399))
                      (bg--chua cd-val '(12363 12356 12373 12365))
                      (bg--chua cd-val '(38283 20808))
                      (vl-string-search "MAGE" (strcase txt-val)) 
                      (vl-string-search "BEND" (strcase txt-val))
                      (vl-string-search "KAISAKI" (strcase txt-val))
                      (vl-string-search "CHAMFER" (strcase txt-val))
                      (vl-string-search "BEVEL" (strcase txt-val))
                  )
                )
              )
            )
          )
        )
  )
  (setq items   (append (cons it cand-items) (gro--gc-cua (gro--it-stt it)))
        is-bent nil
  )
  (foreach item items 
    (if (null is-bent) 
      (if 
        (or (check-codes (gro--it-codes item)) 
            (check-ent (gro--it-ename item))
        )
        (setq is-bent T)
      )
    )
  )
  is-bent
)

(defun gro--tach-tu-nhau-p (b1 b2 / c kq xd g x1 y1 x2 y2)
  (setq kq nil)
  (foreach c gro--ds-cat
    (if (not kq)
      (progn
        (setq xd (nth 0 c)
              g  (nth 1 c)
              x1 (nth 2 c)
              y1 (nth 3 c)
              x2 (+ (nth 4 c) (nth 1 c))
              y2 (nth 5 c)
        )
        (if (and (>= (cadr b1) (- y1 2.0)) (<= (cadddr b1) (+ y2 2.0))
                 (>= (cadr b2) (- y1 2.0)) (<= (cadddr b2) (+ y2 2.0))
                 (or (and (>= (car b1) (- x1 2.0)) (<= (caddr b1) (+ xd 1.0))
                          (>= (car b2) (- (+ xd g) 1.0)) (<= (caddr b2) (+ x2 2.0)))
                     (and (>= (car b2) (- x1 2.0)) (<= (caddr b2) (+ xd 1.0))
                          (>= (car b1) (- (+ xd g) 1.0)) (<= (caddr b1) (+ x2 2.0))))
            )
          (setq kq T)
        )
      )
    )
  )
  kq
)

(defun gro--ray-chieu-duoc-p (b-bb a-bb obstacles max-dist)
  (if (and gro--ds-cat (gro--tach-tu-nhau-p b-bb a-bb))
    nil
    (gro--ray-chieu-goc b-bb a-bb obstacles max-dist)
  )
)

(defun gro--ray-chieu-goc (b-bb a-bb obstacles max-dist / bx1 by1 bx2 by2 ax1 
                              ay1 ax2 ay2 y-min y-max x-min x-max dist valid-dists 
                              blocked c-s c-bb cx1 cy1 cx2 cy2
                             ) 
  (if (or (null max-dist) (<= max-dist 0.0)) 
    (setq max-dist 400.0)
  )
  (setq bx1         (car b-bb)
        by1         (cadr b-bb)
        bx2         (caddr b-bb)
        by2         (cadddr b-bb)
        ax1         (car a-bb)
        ay1         (cadr a-bb)
        ax2         (caddr a-bb)
        ay2         (cadddr a-bb)
        valid-dists nil
  )
  (setq y-min (max by1 ay1)
        y-max (min by2 ay2)
  )
  (if (>= (- y-max y-min) 2.0) 
    (progn 
      (if (>= ax1 (- bx2 1.0)) 
        (progn 
          (setq dist (max 0.0 (- ax1 bx2)))
          (if (<= dist max-dist) 
            (progn 
              (setq blocked nil)
              (foreach c-s obstacles 
                (if (null blocked) 
                  (progn 
                    (setq c-bb (nth 2 c-s))
                    (if 
                      (not 
                        (or (equal c-bb b-bb 0.001) (equal c-bb a-bb 0.001))
                      )
                      (progn 
                        (setq cx1 (car c-bb)
                              cy1 (cadr c-bb)
                              cx2 (caddr c-bb)
                              cy2 (cadddr c-bb)
                        )
                        (if (> (- (min cy2 y-max) (max cy1 y-min)) 1.0) 
                          (if (and (< cx1 (- ax1 0.5)) (> cx2 (+ bx2 0.5))) 
                            (setq blocked T)
                          )
                        )
                      )
                    )
                  )
                )
              )
              (if (null blocked) 
                (setq valid-dists (cons dist valid-dists))
              )
            )
          )
        )
        (if (>= bx1 (- ax2 1.0)) 
          (progn 
            (setq dist (max 0.0 (- bx1 ax2)))
            (if (<= dist max-dist) 
              (progn 
                (setq blocked nil)
                (foreach c-s obstacles 
                  (if (null blocked) 
                    (progn 
                      (setq c-bb (nth 2 c-s))
                      (if 
                        (not 
                          (or (equal c-bb b-bb 0.001) 
                              (equal c-bb a-bb 0.001)
                          )
                        )
                        (progn 
                          (setq cx1 (car c-bb)
                                cy1 (cadr c-bb)
                                cx2 (caddr c-bb)
                                cy2 (cadddr c-bb)
                          )
                          (if (> (- (min cy2 y-max) (max cy1 y-min)) 1.0) 
                            (if (and (< cx1 (- bx1 0.5)) (> cx2 (+ ax2 0.5))) 
                              (setq blocked T)
                            )
                          )
                        )
                      )
                    )
                  )
                )
                (if (null blocked) 
                  (setq valid-dists (cons dist valid-dists))
                )
              )
            )
          )
        )
      )
    )
  )
  (setq x-min (max bx1 ax1)
        x-max (min bx2 ax2)
  )
  (if (>= (- x-max x-min) 2.0) 
    (progn 
      (if (>= ay1 (- by2 1.0)) 
        (progn 
          (setq dist (max 0.0 (- ay1 by2)))
          (if (<= dist max-dist) 
            (progn 
              (setq blocked nil)
              (foreach c-s obstacles 
                (if (null blocked) 
                  (progn 
                    (setq c-bb (nth 2 c-s))
                    (if 
                      (not 
                        (or (equal c-bb b-bb 0.001) (equal c-bb a-bb 0.001))
                      )
                      (progn 
                        (setq cx1 (car c-bb)
                              cy1 (cadr c-bb)
                              cx2 (caddr c-bb)
                              cy2 (cadddr c-bb)
                        )
                        (if (> (- (min cx2 x-max) (max cx1 x-min)) 1.0) 
                          (if (and (< cy1 (- ay1 0.5)) (> cy2 (+ by2 0.5))) 
                            (setq blocked T)
                          )
                        )
                      )
                    )
                  )
                )
              )
              (if (null blocked) 
                (setq valid-dists (cons dist valid-dists))
              )
            )
          )
        )
        (if (>= by1 (- ay2 1.0)) 
          (progn 
            (setq dist (max 0.0 (- by1 ay2)))
            (if (<= dist max-dist) 
              (progn 
                (setq blocked nil)
                (foreach c-s obstacles 
                  (if (null blocked) 
                    (progn 
                      (setq c-bb (nth 2 c-s))
                      (if 
                        (not 
                          (or (equal c-bb b-bb 0.001) 
                              (equal c-bb a-bb 0.001)
                          )
                        )
                        (progn 
                          (setq cx1 (car c-bb)
                                cy1 (cadr c-bb)
                                cx2 (caddr c-bb)
                                cy2 (cadddr c-bb)
                          )
                          (if (> (- (min cx2 x-max) (max cx1 x-min)) 1.0) 
                            (if (and (< cy1 (- by1 0.5)) (> cy2 (+ ay2 0.5))) 
                              (setq blocked T)
                            )
                          )
                        )
                      )
                    )
                  )
                )
                (if (null blocked) 
                  (setq valid-dists (cons dist valid-dists))
                )
              )
            )
          )
        )
      )
    )
  )
  (if valid-dists 
    (apply 'min valid-dists)
    nil
  )
)

(defun gro--d-hinh-cum (b-s cl-shapes all-shapes max-ray-dist / co a-s ids obstacles d m)
  (foreach a-s cl-shapes
    (if (and (null co) (gro--ray-chieu-duoc-p (nth 2 b-s) (nth 2 a-s) nil max-ray-dist))
      (setq co T)
    )
  )
  (if co
    (progn
      (setq ids       (mapcar 'car cl-shapes)
            obstacles (vl-remove-if
                        '(lambda (s) (or (= (nth 0 s) (nth 0 b-s)) (member (nth 0 s) ids)))
                        all-shapes
                      )
      )
      (foreach a-s cl-shapes
        (setq d (gro--ray-chieu-duoc-p (nth 2 b-s) (nth 2 a-s) obstacles max-ray-dist))
        (if (and d (or (null m) (< d m))) (setq m d))
      )
    )
  )
  m
)

(defun gro--ghep-hinh-chieu-phu (pending bent all-shapes max-ray-dist co-vung
                                 / bang b-s cl k d best r p tid cl-moi)
  (foreach b-s pending
    (setq k nil)
    (if (or (null co-vung) (nth 4 b-s))
      (foreach cl bent
        (if (and (or (null co-vung) (equal (nth 4 b-s) (nth 3 cl)))
                 (setq d (gro--d-hinh-cum b-s (nth 1 cl) all-shapes max-ray-dist))
            )
          (setq k (cons (cons (nth 0 cl) d) k))
        )
      )
    )
    (setq bang (cons (list b-s (reverse k)) bang))
  )
  (setq bang (reverse bang))
  (while
    (progn
      (setq best nil)
      (foreach r bang
        (foreach p (cadr r)
          (if (or (null best) (< (cdr p) (nth 2 best)))
            (setq best (list (car r) (car p) (cdr p)))
          )
        )
      )
      best
    )
    (setq b-s     (nth 0 best)
          tid     (nth 1 best)
          pending (vl-remove-if '(lambda (s) (= (nth 0 s) (nth 0 b-s))) pending)
          bent    (mapcar
                    '(lambda (cl)
                       (if (= (nth 0 cl) tid)
                         (list (nth 0 cl)
                               (cons b-s (nth 1 cl))
                               (gro--bb-gop-2 (nth 2 cl) (nth 2 b-s))
                               (nth 3 cl)
                         )
                         cl
                       )
                     )
                    bent
                  )
          bang    (vl-remove-if '(lambda (r) (= (nth 0 (car r)) (nth 0 b-s))) bang)
          cl-moi  nil
    )
    (foreach cl bent (if (= (nth 0 cl) tid) (setq cl-moi cl)))
    (gro--princ
      (strcat "\n  [CHIEU TIA] Da ghep Hinh chieu/Mat cat #"
              (itoa (nth 0 b-s))
              " vao Tam #"
              (itoa tid)
              " (khoang cach: "
              (rtos (nth 2 best) 2 1)
              "mm)"
      )
    )
    (setq bang
      (mapcar
        '(lambda (r / ds d2)
           (setq ds (vl-remove-if '(lambda (p) (= (car p) tid)) (cadr r))
                 d2 (if (and (or (null co-vung) (equal (nth 4 (car r)) (nth 3 cl-moi))) (or (null co-vung) (nth 4 (car r))))
                      (gro--d-hinh-cum (car r) (nth 1 cl-moi) all-shapes max-ray-dist)
                    )
           )
           (list (car r) (if d2 (append ds (list (cons tid d2))) ds))
         )
        bang
      )
    )
  )
  (list pending bent)
)

(defun gro--tim-ghep-hinh-chieu-tot-nhat (pending-shapes bent-clusters all-shapes 
                                          max-ray-dist co-vung / cand-matches b-s b-bb 
                                          b-vid best-cl min-d cl a-s d best-cand 
                                          cl-shapes cl-vid obstacles
                                         ) 
  (setq cand-matches nil)
  (foreach b-s pending-shapes 
    (setq b-bb    (nth 2 b-s)
          b-vid   (nth 4 b-s)
          best-cl nil
          min-d   1e9
    )
    (if (or (null co-vung) b-vid) 
      (progn 
        (foreach cl bent-clusters 
          (setq cl-vid (nth 3 cl))
          (if (or (null co-vung) (equal b-vid cl-vid)) 
            (progn 
              (setq d (gro--d-hinh-cum b-s (nth 1 cl) all-shapes max-ray-dist))
              (if (and d (< d min-d))
                (setq min-d   d
                      best-cl cl
                )
              )
            )
          )
        )
        (if best-cl 
          (setq cand-matches (cons (list min-d b-s best-cl) cand-matches))
        )
      )
    )
  )
  (if cand-matches 
    (progn 
      (setq cand-matches (vl-sort cand-matches 
                                  '(lambda (m1 m2) (< (car m1) (car m2)))
                         )
      )
      (setq best-cand (car cand-matches))
      (list (nth 1 best-cand) (nth 2 best-cand) (nth 0 best-cand))
    )
    nil
  )
)

(defun gro--vid-so (v) (if (numberp v) v -1))

(defun gro--ep-sach (v / bad)
  (cond
    ((null v) nil)
    ((numberp v)
      (if (< (abs v) 1e12) v (progn (setq gro--ep-bad (1+ gro--ep-bad)) 0.0))
    )
    ((listp v)
      (if (vl-list-length v)
        (mapcar 'gro--ep-sach v)
        (progn (setq gro--ep-bad (1+ gro--ep-bad)) nil)
      )
    )
    (t (setq gro--ep-bad (1+ gro--ep-bad)) -1)
  )
)

(defun gro--ep-dem (v)
  (if (listp v)
    (apply '+ 2 (mapcar 'gro--ep-dem v))
    1
  )
)

(defun gro--ep-ghi-chan-doan (kq / f)
  (gro--princ
    (strcat "\n[GHEPHC] doi so: " (itoa (length (nth 0 kq))) " hinh, "
            (itoa (length (nth 1 kq))) " cho, " (itoa (length (nth 2 kq))) " cum, "
            (itoa (length (nth 6 kq))) " vet cat, tong " (itoa (gro--ep-dem kq)) " phan tu resbuf."))
  (if (setq f (open (strcat (getenv "TEMP") "\\gro_ghephc_args.txt") "w"))
    (progn (write-line (vl-prin1-to-string kq) f) (close f))
  )
)

(defun gro--ghep-hc-tham-so (pending bent all-shapes max-ray-dist co-vung khungs-pham-vi / kq)
  (setq gro--ep-bad 0)
  (setq kq (gro--ghep-hc-tham-so-tho pending bent all-shapes max-ray-dist co-vung khungs-pham-vi))
  (setq kq (gro--ep-sach kq))
  (gro--ep-ghi-chan-doan kq)
  (if (> gro--ep-bad 0)
    (gro--princ (strcat "\n[GHEPHC] Da sua " (itoa gro--ep-bad) " gia tri khong hop le (NaN/Inf/ename/cap cham) truoc khi goi C#."))
  )
  (gro--ghep-hc-ra-chuoi kq)
)

(defun gro--ghep-hc-ra-chuoi (kq / out s b c ids)
  (setq out nil)
  (foreach s (nth 0 kq)
    (setq out (cons (strcat "S|" (gro--mk-so (nth 0 s)) "|" (gro--mk-so (nth 1 s)) "|" (gro--mk-so (nth 2 s)) "|"
                            (gro--mk-so (nth 3 s)) "|" (gro--mk-so (nth 4 s)) "|" (gro--mk-so (nth 5 s)))
                    out))
  )
  (foreach s (nth 1 kq) (setq out (cons (strcat "P|" (gro--mk-so s)) out)))
  (foreach b (nth 2 kq)
    (setq ids "")
    (foreach s (nth 2 b) (setq ids (strcat ids (if (= ids "") "" ",") (gro--mk-so s))))
    (setq out (cons (strcat "B|" (gro--mk-so (nth 0 b)) "|" (gro--mk-so (nth 1 b)) "|" ids) out))
  )
  (foreach c (nth 6 kq)
    (setq out (cons (strcat "C|" (gro--mk-so (nth 0 c)) "|" (gro--mk-so (nth 1 c)) "|" (gro--mk-so (nth 2 c)) "|"
                            (gro--mk-so (nth 3 c)) "|" (gro--mk-so (nth 4 c)) "|" (gro--mk-so (nth 5 c)))
                    out))
  )
  (setq out (cons (strcat "M|" (gro--mk-so (nth 3 kq)) "|" (gro--mk-so (nth 4 kq)) "|" (gro--mk-so (nth 5 kq))) out))
  (reverse out)
)

(defun gro--ghep-hc-tham-so-tho(pending bent all-shapes max-ray-dist co-vung khungs-pham-vi)
  (list
    (mapcar '(lambda (s) (append (list (nth 0 s)) (nth 2 s) (list (gro--vid-so (nth 4 s))))) all-shapes)
    (mapcar 'car pending)
    (mapcar '(lambda (cl) (list (nth 0 cl) (gro--vid-so (nth 3 cl)) (mapcar 'car (nth 1 cl)))) bent)
    max-ray-dist
    (if co-vung 1 0)
    (length khungs-pham-vi)
    (if (boundp 'gro--ds-cat) gro--ds-cat nil)
  )
)

(defun gro--ap-ghep-hc (lan pending bent / g s)
  (foreach g lan
    (setq s (vl-some '(lambda (x) (if (= (nth 0 x) (nth 0 g)) x)) pending))
    (if s
      (progn
        (setq pending (vl-remove-if '(lambda (x) (= (nth 0 x) (nth 0 s))) pending)
              bent    (mapcar
                        '(lambda (cl)
                           (if (= (nth 0 cl) (nth 1 g))
                             (list (nth 0 cl) (cons s (nth 1 cl)) (gro--bb-gop-2 (nth 2 cl) (nth 2 s)) (nth 3 cl))
                             cl
                           )
                         )
                        bent
                      )
        )
        (if (not gro--im-chieu)
          (gro--princ
            (strcat "\n  [" (if (= (nth 3 g) 1) "HUNGARIAN 1-1" "CHIEU TIA")
                    "] Da ghep Hinh chieu/Mat cat #" (itoa (nth 0 g))
                    " vao Tam #" (itoa (nth 1 g))
                    " (khoang cach: " (rtos (nth 2 g) 2 1) "mm)"
            )
          )
        )
      )
    )
  )
  (list pending bent)
)

(defun gro--ghep-hc-ban-ghi (bent / cl s r)
  (foreach cl bent
    (foreach s (cdr (reverse (nth 1 cl)))
      (setq r (cons (strcat "H" (itoa (nth 0 s)) "|tam=" (itoa (nth 0 cl))) r))
    )
  )
  r
)

(defun gro--ghep-hinh-chieu-hungarian (pending-shapes-in bent-clusters-in all-shapes 
                                      max-ray-dist co-vung khungs-pham-vi / 
                                      pending-shapes bent-clusters v-list v-idx v-item 
                                      s-cur cl-cur m k n mat row r c cl s cl-shapes obstacles 
                                      best-d d a-s c-ans cl-r s-c
                                     ) 
  (setq pending-shapes pending-shapes-in
        bent-clusters  bent-clusters-in
  )
  (if (and pending-shapes bent-clusters) 
    (progn 
      (if co-vung 
        (progn 
          (setq v-idx 0 v-list nil)
          (while (< v-idx (length khungs-pham-vi)) 
            (setq v-list (cons v-idx v-list)
                  v-idx  (1+ v-idx)
            )
          )
          (setq v-list (reverse v-list))
        )
        (setq v-list '(ALL))
      )

      (foreach v-item v-list 
        (if (equal v-item 'ALL) 
          (setq cl-cur bent-clusters
                s-cur  pending-shapes
          )
          (setq cl-cur (vl-remove-if-not '(lambda (cl) (equal (nth 3 cl) v-item)) bent-clusters)
                s-cur  (vl-remove-if-not '(lambda (s) (equal (nth 4 s) v-item)) pending-shapes)
          )
        )

        (if (and cl-cur s-cur (> (length cl-cur) 0) (> (length s-cur) 0)) 
          (progn 
            (setq m (length cl-cur)
                  k (length s-cur)
                  n (max m k)
                  mat nil
                  r 0
            )
            (while (< r n) 
              (setq row nil
                    c   0
              )
              (while (< c n) 
                (if (and (< r m) (< c k)) 
                  (progn 
                    (setq cl     (nth r cl-cur)
                          s      (nth c s-cur)
                          best-d (gro--d-hinh-cum s (nth 1 cl) all-shapes max-ray-dist)
                    )
                    (if best-d
                      (setq row (cons best-d row))
                      (setq row (cons 10000000.0 row))
                    )
                  )
                  (setq row (cons 1000000.0 row))
                )
                (setq c (1+ c))
              )
              (setq mat (cons (reverse row) mat)
                    r   (1+ r)
              )
            )
            (setq mat (reverse mat))

            (setq c-ans (gro--hungarian mat n))
            (setq r 0)
            (while (< r m) 
              (setq c (nth r c-ans))
              (if (and (< c k) (< (gro--mat-get mat r c) 990000.0)) 
                (progn 
                  (setq cl-r (nth r cl-cur)
                        s-c  (nth c s-cur)
                  )
                  (setq bent-clusters 
                        (mapcar 
                          '(lambda (target-cl) 
                             (if (= (nth 0 target-cl) (nth 0 cl-r)) 
                               (list (nth 0 target-cl) 
                                     (cons s-c (nth 1 target-cl)) 
                                     (gro--bb-gop-2 (nth 2 target-cl) (nth 2 s-c)) 
                                     (nth 3 target-cl)
                               )
                               target-cl
                             )
                           )
                          bent-clusters
                        )
                  )
                  (setq pending-shapes 
                        (vl-remove-if '(lambda (x) (= (nth 0 x) (nth 0 s-c))) pending-shapes)
                  )
                  (if (not gro--im-chieu)
                    (gro--princ 
                    (strcat "\n  [HUNGARIAN 1-1] Da ghep Hinh chieu/Mat cat #" 
                            (itoa (nth 0 s-c)) 
                            " vao Tam #" 
                            (itoa (nth 0 cl-r)) 
                            " (khoang cach: " 
                            (rtos (gro--mat-get mat r c) 2 1) 
                            "mm)"
                    )
                  ))
                )
              )
              (setq r (1+ r))
            )
          )
        )
      )
    )
  )
  (list pending-shapes bent-clusters)
)

(defun gro--tim-duong-chia-cat-kem-ename (s-host x-left x-right lay-cat / 
                                          s-bb sx1 sy1 sx2 sy2 sh enames best-x best-e best-len 
                                          x-min-b x-max-b e ebb ew eh emx ss-div i-div
                                         ) 
  (setq s-bb     (nth 2 s-host)
        sx1      (car s-bb)   sy1 (cadr s-bb)
        sx2      (caddr s-bb) sy2 (cadddr s-bb)
        sh       (- sy2 sy1)
        enames   (nth 1 s-host)
        x-min-b  (min x-left x-right)
        x-max-b  (max x-left x-right)
        best-x   nil
        best-e   nil
        best-len 0.0
  )
  (foreach e enames 
    (setq ebb (gro--bbox e))
    (if ebb 
      (progn 
        (setq ew  (- (caddr ebb) (car ebb))
              eh  (- (cadddr ebb) (cadr ebb))
              emx (/ (+ (car ebb) (caddr ebb)) 2.0)
        )
        (if (and (<= ew 3.0) 
                 (>= eh (* 0.5 sh)) 
                 (>= emx (- x-min-b 10.0)) 
                 (<= emx (+ x-max-b 10.0)) 
                 (> eh best-len)
            )
          (setq best-len eh
                best-x   emx
                best-e   e
          )
        )
      )
    )
  )
  (if (null best-x) 
    (progn 
      (setq ss-div (ssget "C" 
                          (list x-min-b (- sy1 5.0)) 
                          (list x-max-b (+ sy2 5.0)) 
                          '((-4 . "<OR")
                            (0 . "LINE")
                            (0 . "LWPOLYLINE")
                            (-4 . "OR>")
                            (8 . "0-KAKOU")
                           )
                   )
      )
      (if ss-div 
        (progn 
          (setq i-div 0)
          (while (< i-div (sslength ss-div)) 
            (setq e     (ssname ss-div i-div)
                  ebb   (gro--bbox e)
                  i-div (1+ i-div)
            )
            (if ebb 
              (progn 
                (setq ew  (- (caddr ebb) (car ebb))
                      eh  (- (cadddr ebb) (cadr ebb))
                      emx (/ (+ (car ebb) (caddr ebb)) 2.0)
                )
                (if (and (<= ew 3.0) 
                         (>= eh (* 0.5 sh)) 
                         (>= emx (- x-min-b 10.0)) 
                         (<= emx (+ x-max-b 10.0)) 
                         (> eh best-len)
                    )
                  (setq best-len eh
                        best-x   emx
                        best-e   e
                  )
                )
              )
            )
          )
        )
      )
    )
  )
  (if best-x (list best-x best-e) nil)
)

(defun gro--tim-duong-chia-cat (s-host x-left x-right lay-cat / res)
  (setq res (gro--tim-duong-chia-cat-kem-ename s-host x-left x-right lay-cat))
  (if res (car res) nil)
)

(defun gro--tim-khoang-cach-doi-an-toan (bb-right other-shapes other-notes / 
                                         gap-cand bb-cand collides other-bb s t-it
                                        ) 
  (setq gap-cand 20.0)
  (setq bb-cand (list (+ (car bb-right) gap-cand)
                      (cadr bb-right)
                      (+ (caddr bb-right) gap-cand)
                      (cadddr bb-right)
                )
  )
  (setq collides nil)
  (foreach s other-shapes 
    (setq other-bb (nth 2 s))
    (if (and other-bb (<= (gro--khoang-cach-bb bb-cand other-bb) 10.0)) 
      (setq collides T)
    )
  )
  (if (null collides) 
    (foreach t-it other-notes 
      (setq other-bb (gro--it-bbox t-it))
      (if (and other-bb (<= (gro--khoang-cach-bb bb-cand other-bb) 10.0)) 
        (setq collides T)
      )
    )
  )
  (if collides 10.0 20.0)
)

(defun gro--cat-line-cad (e-line x-div gap / edata p1 p2 cur x1 y1 z1 x2 y2 z2 t-ratio y-div z-div)
  (if (and e-line (entget e-line) (= (cdr (assoc 0 (entget e-line))) "LINE"))
    (progn
      (setq edata (entget e-line)
            p1    (cdr (assoc 10 edata))
            p2    (cdr (assoc 11 edata))
      )
      (if (> (car p1) (car p2)) 
        (setq cur p1 p1 p2 p2 cur)
      )
      (setq x1 (car p1) y1 (cadr p1) z1 (caddr p1)
            x2 (car p2) y2 (cadr p2) z2 (caddr p2)
      )
      (if (/= x2 x1) 
        (setq t-ratio (/ (- x-div x1) (- x2 x1)))
        (setq t-ratio 0.5)
      )
      (setq y-div (+ y1 (* t-ratio (- y2 y1)))
            z-div (+ z1 (* t-ratio (- z2 z1)))
      )
      (setq edata (subst (cons 10 (list x1 y1 z1)) (assoc 10 edata) edata))
      (setq edata (subst (cons 11 (list x-div y-div z-div)) (assoc 11 edata) edata))
      (entmod edata)
      (entmake 
        (list '(0 . "LINE")
              (assoc 8 edata)
              (if (assoc 6 edata) (assoc 6 edata) '(6 . "BYLAYER"))
              (if (assoc 62 edata) (assoc 62 edata) '(62 . 256))
              (cons 10 (list (+ x-div gap) y-div z-div))
              (cons 11 (list (+ x2 gap) y2 z2))
        )
      )
    )
  )
)

;;; Tham khao ky thuat tach CIRCLE thanh 2 ARC cua Lee Mac trong ObjectBreak (c:brko / LM:breakobject)
(defun gro--cat-circle-cad (e x-div gap / 
                            edata cen-ocs rad cen-wcs dx dy 
                            p1-wcs p2-wcs p1-ocs p2-ocs a1 a2 
                            clean-dxf arc1 arc2 mid1 arc-right arc-left
                           )
  (if (and e (entget e) (= (cdr (assoc 0 (entget e))) "CIRCLE"))
    (progn
      (setq edata   (entget e)
            cen-ocs (cdr (assoc 10 edata))
            rad     (cdr (assoc 40 edata))
            cen-wcs (trans cen-ocs e 0)
            dx      (- x-div (car cen-wcs))
      )
      (if (and rad (< (abs dx) (- rad 0.001)))
        (progn
          (setq dy     (sqrt (- (* rad rad) (* dx dx)))
                p1-wcs (list x-div (+ (cadr cen-wcs) dy) (caddr cen-wcs))
                p2-wcs (list x-div (- (cadr cen-wcs) dy) (caddr cen-wcs))
                p1-ocs (trans p1-wcs 0 e)
                p2-ocs (trans p2-wcs 0 e)
                a1     (angle cen-ocs p1-ocs)
                a2     (angle cen-ocs p2-ocs)
          )
          (setq clean-dxf
                (vl-remove-if 
                  '(lambda (x) (member (car x) '(-1 0 5 69 100 102 330)))
                  edata
                )
          )
          (setq arc1 (entmakex (append '((0 . "ARC")) (list (cons 50 a1) (cons 51 a2)) clean-dxf)))
          (if (not arc1)
            (if (entmake (append '((0 . "ARC")) (list (cons 50 a1) (cons 51 a2)) clean-dxf))
              (setq arc1 (entlast))
            )
          )
          (setq arc2 (entmakex (append '((0 . "ARC")) (list (cons 50 a2) (cons 51 a1)) clean-dxf)))
          (if (not arc2)
            (if (entmake (append '((0 . "ARC")) (list (cons 50 a2) (cons 51 a1)) clean-dxf))
              (setq arc2 (entlast))
            )
          )
          (if (and arc1 arc2)
            (progn
              (setq mid1 (vl-catch-all-apply
                           'vlax-curve-getpointatdist
                           (list arc1 (/ (vlax-curve-getdistatparam arc1 (vlax-curve-getendparam arc1)) 2.0))
                         )
              )
              (if (and (not (vl-catch-all-error-p mid1)) (> (car mid1) x-div))
                (setq arc-right arc1 arc-left arc2)
                (setq arc-right arc2 arc-left arc1)
              )
              (vla-move (vlax-ename->vla-object arc-right)
                        (vlax-3d-point '(0 0 0))
                        (vlax-3d-point (list gap 0.0 0.0))
              )
              (entdel e)
            )
          )
        )
      )
    )
  )
)

(defun gro--cat-tim-giao-diem-x-div (e x-div sy1 sy2 / 
                                      tmp-line v-pts raw-coords int-pts 
                                      sp ep n-samples step prev-p prev-pt prev-dx 
                                      cur-p cur-pt cur-dx k p-low p-high iter 
                                      p-mid mid-pt mid-dx found-pt unique-pts
                                     )
  (setq int-pts nil)
  (setq tmp-line 
        (entmakex 
          (list '(0 . "LINE")
                '(8 . "0")
                (cons 10 (list x-div (- sy1 500.0) 0.0))
                (cons 11 (list x-div (+ sy2 500.0) 0.0))
          )
        )
  )
  (if tmp-line
    (progn
      (setq v-pts (vl-catch-all-apply 
                    'vla-IntersectWith 
                    (list (vlax-ename->vla-object e) 
                          (vlax-ename->vla-object tmp-line) 
                          0
                    )
                  )
      )
      (if (and tmp-line (entget tmp-line)) (entdel tmp-line))
      (if (and (not (vl-catch-all-error-p v-pts))
               (= (type v-pts) 'VARIANT)
          )
        (progn
          (setq raw-coords (vl-catch-all-apply 'vlax-safearray->list (list (vlax-variant-value v-pts))))
          (if (and (not (vl-catch-all-error-p raw-coords)) (listp raw-coords))
            (progn
              (while (>= (length raw-coords) 3)
                (setq int-pts (cons (list (car raw-coords) (cadr raw-coords) (caddr raw-coords)) int-pts)
                      raw-coords (cdddr raw-coords)
                )
              )
              (setq int-pts (reverse int-pts))
            )
          )
        )
      )
    )
  )
  (if (null int-pts)
    (progn
      (setq sp (vl-catch-all-apply 'vlax-curve-getStartParam (list e))
            ep (vl-catch-all-apply 'vlax-curve-getEndParam (list e))
      )
      (if (and (not (vl-catch-all-error-p sp)) 
               (not (vl-catch-all-error-p ep)) 
               (numberp sp) (numberp ep) (< sp ep)
          )
        (progn
          (setq n-samples 60
                step (/ (- ep sp) (float n-samples))
                prev-p sp
                prev-pt (vl-catch-all-apply 'vlax-curve-getPointAtParam (list e prev-p))
          )
          (if (and (not (vl-catch-all-error-p prev-pt)) prev-pt)
            (progn
              (setq prev-dx (- (car prev-pt) x-div)
                    k 1
              )
              (while (<= k n-samples)
                (setq cur-p (+ sp (* k step))
                      cur-pt (vl-catch-all-apply 'vlax-curve-getPointAtParam (list e cur-p))
                )
                (if (and (not (vl-catch-all-error-p cur-pt)) cur-pt)
                  (progn
                    (setq cur-dx (- (car cur-pt) x-div))
                    (if (or (and (<= prev-dx 0.0) (>= cur-dx 0.0))
                            (and (>= prev-dx 0.0) (<= cur-dx 0.0))
                        )
                      (progn
                        (setq p-low prev-p
                              p-high cur-p
                              iter 0
                        )
                        (while (< iter 16)
                          (setq p-mid (/ (+ p-low p-high) 2.0)
                                mid-pt (vl-catch-all-apply 'vlax-curve-getPointAtParam (list e p-mid))
                          )
                          (if (and (not (vl-catch-all-error-p mid-pt)) mid-pt)
                            (setq mid-dx (- (car mid-pt) x-div))
                            (setq mid-dx 0.0)
                          )
                          (if (<= (* prev-dx mid-dx) 0.0)
                            (setq p-high p-mid)
                            (setq p-low p-mid)
                          )
                          (setq iter (1+ iter))
                        )
                        (setq found-pt (vl-catch-all-apply 'vlax-curve-getPointAtParam (list e (/ (+ p-low p-high) 2.0))))
                        (if (and (not (vl-catch-all-error-p found-pt)) found-pt)
                          (setq int-pts (cons found-pt int-pts))
                        )
                      )
                    )
                    (setq prev-p cur-p
                          prev-dx cur-dx
                    )
                  )
                )
                (setq k (1+ k))
              )
              (setq int-pts (reverse int-pts))
            )
          )
        )
      )
    )
  )
  (if int-pts
    (progn
      (setq unique-pts nil)
      (foreach p int-pts
        (if (not (vl-some '(lambda (u) (< (distance p u) 1.0)) unique-pts))
          (setq unique-pts (cons p unique-pts))
        )
      )
      (setq int-pts (reverse unique-pts))
    )
  )
  int-pts
)

(defun gro--cat-curve-cad (e x-div sy1 sy2 gap / 
                           int-pts int-pts-with-param item pt 
                           p-start p-end ent-marker old-osm pt-ucs 
                           new-sub-ents cur tail-e tail-bb tail-cx 
                           rem-bb rem-cx did-break
                          )
  (setq int-pts (gro--cat-tim-giao-diem-x-div e x-div sy1 sy2))
  (if int-pts
    (progn
      (setq int-pts-with-param
            (mapcar 
              '(lambda (p / p-on par)
                 (setq p-on (vl-catch-all-apply 'vlax-curve-getClosestPointTo (list e p)))
                 (if (vl-catch-all-error-p p-on) (setq p-on p))
                 (setq par (vl-catch-all-apply 'vlax-curve-getParamAtPoint (list e p-on)))
                 (if (vl-catch-all-error-p par) (setq par 0.0))
                 (cons (if (numberp par) par 0.0) p-on)
               )
              int-pts
            )
      )
      (setq int-pts-with-param
            (vl-sort int-pts-with-param '(lambda (a b) (> (car a) (car b))))
      )
      (setq did-break nil)
      (foreach item int-pts-with-param
        (setq pt (cdr item))
        (if (and pt (entget e))
          (progn
            (setq p-start (vl-catch-all-apply 'vlax-curve-getStartPoint (list e))
                  p-end   (vl-catch-all-apply 'vlax-curve-getEndPoint (list e))
            )
            (if (and (not (vl-catch-all-error-p p-start))
                     (not (vl-catch-all-error-p p-end))
                     p-start p-end
                     (> (distance pt p-start) 0.5) 
                     (> (distance pt p-end) 0.5)
                )
              (progn
                (setq ent-marker (entlast)
                      old-osm    (getvar "OSMODE")
                      pt-ucs     (trans pt 0 1)
                )
                (setvar "OSMODE" 0)
                (setvar "CMDECHO" 0)
                (if (not (vl-cmdf "_.BREAK" (list e pt-ucs) "_F" pt-ucs "@"))
                  (if (not (vl-cmdf "_.BREAK" e "_F" pt-ucs "@"))
                    (if (not (vl-cmdf "_.BREAK" (list e pt-ucs) "_F" pt-ucs pt-ucs))
                      (vl-catch-all-apply 'vl-cmdf (list "_.BREAK" e "_F" pt-ucs pt-ucs))
                    )
                  )
                )
                (setvar "OSMODE" old-osm)

                (setq new-sub-ents nil cur ent-marker)
                (while (setq cur (entnext cur))
                  (setq new-sub-ents (cons cur new-sub-ents))
                )
                (if new-sub-ents
                  (progn
                    (setq did-break T)
                    (foreach tail-e new-sub-ents
                      (if (entget tail-e)
                        (progn
                          (setq tail-bb (gro--bbox tail-e))
                          (if tail-bb
                            (progn
                              (setq tail-cx (/ (+ (car tail-bb) (caddr tail-bb)) 2.0))
                              (if (> tail-cx (+ x-div 0.05))
                                (vla-move (vlax-ename->vla-object tail-e)
                                          (vlax-3d-point '(0 0 0))
                                          (vlax-3d-point (list gap 0.0 0.0))
                                )
                              )
                            )
                          )
                        )
                      )
                    )
                  )
                )
              )
            )
          )
        )
      )
      (if (entget e)
        (progn
          (setq rem-bb (gro--bbox e))
          (if rem-bb
            (progn
              (setq rem-cx (/ (+ (car rem-bb) (caddr rem-bb)) 2.0))
              (if (> rem-cx (+ x-div 0.05))
                (vla-move (vlax-ename->vla-object e)
                          (vlax-3d-point '(0 0 0))
                          (vlax-3d-point (list gap 0.0 0.0))
                )
              )
            )
          )
        )
      )
      (if (and (null did-break) (entget e) (= (cdr (assoc 0 (entget e))) "SPLINE"))
        (progn
          (setvar "CMDECHO" 0)
          (if (vl-cmdf "_.SPLINEDIT" e "_P" "10")
            (gro--cat-lwpolyline-cad e x-div sy1 sy2 gap)
          )
        )
      )
    )
  )
)

(defun gro--cat-lwpolyline-cad (e x-div sy1 sy2 gap / 
                                ent-marker new-sub-ents cur sub-e 
                                sub-bb sub-cx sub-type
                               )
  (setq ent-marker (entlast))
  (setvar "CMDECHO" 0)
  (vl-cmdf "_.EXPLODE" e)
  (setq new-sub-ents nil cur ent-marker)
  (while (setq cur (entnext cur)) 
    (setq new-sub-ents (cons cur new-sub-ents))
  )
  (foreach sub-e new-sub-ents 
    (if (entget sub-e) 
      (progn 
        (setq sub-bb (gro--bbox sub-e))
        (if sub-bb 
          (progn 
            (setq sub-cx (/ (+ (car sub-bb) (caddr sub-bb)) 2.0))
            (cond 
              ((and (< (car sub-bb) (- x-div 0.5)) (> (caddr sub-bb) (+ x-div 0.5)))
               (setq sub-type (cdr (assoc 0 (entget sub-e))))
               (cond 
                 ((= sub-type "LINE")
                  (gro--cat-line-cad sub-e x-div gap)
                 )
                 ((or (= sub-type "ARC") (= sub-type "SPLINE"))
                  (gro--cat-curve-cad sub-e x-div sy1 sy2 gap)
                 )
               )
              )
              ((> sub-cx (+ x-div 0.1))
               (vla-move (vlax-ename->vla-object sub-e) 
                         (vlax-3d-point '(0 0 0)) 
                         (vlax-3d-point (list gap 0.0 0.0))
               )
              )
            )
          )
        )
      )
    )
  )
)

(defun gro--hinh-chieu-cua-cum (h-tid text-reps assigned-primary shapes co-vung khungs-pham-vi bang
                                / gro--im-chieu bent pending used tr it s-prim res-hg changed bm cl
                                  sid-chinh out)
  (setq gro--im-chieu T
        bent          nil
        out           nil
  )
  (foreach tr text-reps
    (setq it     (nth 1 tr)
          s-prim (cdr (assoc (nth 0 tr) assigned-primary))
    )
    (if (and s-prim (gro--it-la-tam-be-p it (gro--sl-cua (nth 0 tr) bang)))
      (setq bent (cons (list (nth 0 tr) (list s-prim) (nth 2 s-prim) (nth 4 s-prim)) bent))
    )
  )
  (if (assoc h-tid bent)
    (progn
      (setq used    (mapcar '(lambda (x) (nth 0 (cdr x))) assigned-primary)
            pending (vl-remove-if '(lambda (s) (member (nth 0 s) used)) shapes)
            res-hg  (gro--ghep-hinh-chieu-hungarian pending bent shapes 400.0 co-vung khungs-pham-vi)
            pending (nth 0 res-hg)
            bent    (nth 1 res-hg)
            changed T
      )
      (while (and changed pending bent)
        (setq bm (gro--tim-ghep-hinh-chieu-tot-nhat pending bent shapes 400.0 co-vung))
        (if bm
          (setq pending (vl-remove-if '(lambda (s) (= (nth 0 s) (nth 0 (nth 0 bm)))) pending)
                bent    (mapcar '(lambda (c)
                                   (if (= (nth 0 c) (nth 0 (nth 1 bm)))
                                     (list (nth 0 c) (cons (nth 0 bm) (nth 1 c))
                                           (gro--bb-gop-2 (nth 2 c) (nth 2 (nth 0 bm))) (nth 3 c))
                                     c
                                   )
                                 )
                                bent)
          )
          (setq changed nil)
        )
      )
      (setq cl        (assoc h-tid bent)
            sid-chinh (nth 0 (cdr (assoc h-tid assigned-primary)))
            out       (vl-remove-if '(lambda (s) (= (nth 0 s) sid-chinh)) (nth 1 cl))
      )
    )
  )
  out
)

(defun gro--cat-hinh-phu (s-host x-div e-div gap lay-cat /
                          s-bb sx1 sy1 sx2 sy2 sh ediv-data e-div-copy
                          lay-filter ss-cut i e ebb cx cy etype)
  (setq s-bb (nth 2 s-host)
        sx1  (car s-bb)   sy1 (cadr s-bb)
        sx2  (caddr s-bb) sy2 (cadddr s-bb)
        sh   (- sy2 sy1)
  )
  (setq gro--ds-cat (cons (list x-div gap sx1 sy1 sx2 sy2) gro--ds-cat))
  (gro--zoom-vung (list (- sx1 50.0) (- sy1 50.0) (+ sx2 (+ gap 100.0)) (+ sy2 50.0)))
  (setq e-div-copy nil)
  (if (and e-div (entget e-div)) 
    (progn 
      (setq ediv-data (entget e-div))
      (setq e-div-copy 
            (entmakex 
              (list '(0 . "LINE")
                    (assoc 8 ediv-data)
                    (if (assoc 6 ediv-data) (assoc 6 ediv-data) '(6 . "BYLAYER"))
                    (if (assoc 62 ediv-data) (assoc 62 ediv-data) '(62 . 256))
                    (cons 10 (list (+ (car (cdr (assoc 10 ediv-data))) gap)
                                   (cadr (cdr (assoc 10 ediv-data)))
                                   (caddr (cdr (assoc 10 ediv-data)))
                             )
                    )
                    (cons 11 (list (+ (car (cdr (assoc 11 ediv-data))) gap)
                                   (cadr (cdr (assoc 11 ediv-data)))
                                   (caddr (cdr (assoc 11 ediv-data)))
                             )
                    )
              )
            )
      )
    )
  )

  (setq lay-filter (strcat "0-KAKOU,3-KEGAKI" 
                           (if (and lay-cat (/= lay-cat "") (/= lay-cat "0-KAKOU") (/= lay-cat "3-KEGAKI"))
                             (strcat "," lay-cat)
                             ""
                           )
                   )
  )
  (setq ss-cut (ssget "C" 
                      (trans (list (- x-div 5.0) (- sy1 5.0) 0.0) 0 1) 
                      (trans (list (+ sx2 5.0) (+ sy2 5.0) 0.0) 0 1) 
                      (list (cons 8 lay-filter))
               )
  )
  (if ss-cut 
    (progn 
      (setq i 0)
      (while (< i (sslength ss-cut)) 
        (setq e (ssname ss-cut i)
              i (1+ i)
        )
        (if (and (entget e) 
                 (/= e e-div) 
                 (or (null e-div-copy) (/= e e-div-copy))
            ) 
          (progn 
            (setq ebb (gro--bbox e))
            (if ebb 
              (progn 
                (setq cx (/ (+ (car ebb) (caddr ebb)) 2.0)
                      cy (/ (+ (cadr ebb) (cadddr ebb)) 2.0)
                )
                (if (and (>= cy (- sy1 5.0)) (<= cy (+ sy2 5.0))) 
                  (cond 
                    ((and (< (car ebb) (- x-div 0.5)) (> (caddr ebb) (+ x-div 0.5)))
                     (setq etype (cdr (assoc 0 (entget e))))
                     (cond 
                       ((= etype "LINE")
                        (gro--cat-line-cad e x-div gap)
                       )
                       ((= etype "CIRCLE")
                        (gro--cat-circle-cad e x-div gap)
                       )
                       ((or (= etype "LWPOLYLINE") (= etype "POLYLINE"))
                        (gro--cat-lwpolyline-cad e x-div sy1 sy2 gap)
                       )
                       ((or (= etype "SPLINE") (= etype "ARC") (= etype "ELLIPSE"))
                        (gro--cat-curve-cad e x-div sy1 sy2 gap)
                       )
                     )
                    )
                    ((> cx (+ x-div 0.1))
                     (vla-move (vlax-ename->vla-object e) 
                               (vlax-3d-point '(0 0 0)) 
                               (vlax-3d-point (list gap 0.0 0.0))
                     )
                    )
                  )
                )
              )
            )
          )
        )
      )
    )
  )
  T
)

(defun gro--cat-va-doi-thuc-the-cad (s-host x-div e-div gap notes-in bang-in lay-cat y-band / 
                                     s-bb sx1 sy1 sx2 sy2 sh ediv-data e-div-copy 
                                     lay-filter ss-cut i e ebb cx cy etype 
                                     t-pt t-ename cd-ename notes-out bang-out
                                     dz bo-qua-e ss-dim n-dim-cat yb da-doi
                                    ) 
  (setq s-bb (nth 2 s-host)
        sx1  (car s-bb)   sy1 (cadr s-bb)
        sx2  (caddr s-bb) sy2 (cadddr s-bb)
        sh   (- sy2 sy1)
  )
  (setq gro--ds-cat (cons (list x-div gap sx1 sy1 sx2 sy2) gro--ds-cat))
  (gro--zoom-vung (list (- sx1 50.0) (- sy1 1200.0) (+ sx2 (+ gap 100.0)) (+ sy2 350.0)))

  (setq e-div-copy nil)
  (if (and e-div (entget e-div)) 
    (progn 
      (setq ediv-data (entget e-div))
      (setq e-div-copy 
            (entmakex 
              (list '(0 . "LINE")
                    (assoc 8 ediv-data)
                    (if (assoc 6 ediv-data) (assoc 6 ediv-data) '(6 . "BYLAYER"))
                    (if (assoc 62 ediv-data) (assoc 62 ediv-data) '(62 . 256))
                    (cons 10 (list (+ (car (cdr (assoc 10 ediv-data))) gap)
                                   (cadr (cdr (assoc 10 ediv-data)))
                                   (caddr (cdr (assoc 10 ediv-data)))
                             )
                    )
                    (cons 11 (list (+ (car (cdr (assoc 11 ediv-data))) gap)
                                   (cadr (cdr (assoc 11 ediv-data)))
                                   (caddr (cdr (assoc 11 ediv-data)))
                             )
                    )
              )
            )
      )
    )
  )

  (setq lay-filter (strcat "0-KAKOU,3-KEGAKI" 
                           (if (and lay-cat (/= lay-cat "") (/= lay-cat "0-KAKOU") (/= lay-cat "3-KEGAKI"))
                             (strcat "," lay-cat)
                             ""
                           )
                   )
  )
  (setq ss-cut (ssget "C" 
                      (trans (list (- x-div 5.0) (- sy1 5.0) 0.0) 0 1) 
                      (trans (list (+ sx2 5.0) (+ sy2 5.0) 0.0) 0 1) 
                      (list (cons 8 lay-filter))
               )
  )
  (if ss-cut 
    (progn 
      (setq i 0)
      (while (< i (sslength ss-cut)) 
        (setq e (ssname ss-cut i)
              i (1+ i)
        )
        (if (and (entget e) 
                 (/= e e-div) 
                 (or (null e-div-copy) (/= e e-div-copy))
            ) 
          (progn 
            (setq ebb (gro--bbox e))
            (if ebb 
              (progn 
                (setq cx (/ (+ (car ebb) (caddr ebb)) 2.0)
                      cy (/ (+ (cadr ebb) (cadddr ebb)) 2.0)
                )
                (if (and (>= cy (- sy1 5.0)) (<= cy (+ sy2 5.0))) 
                  (cond 
                    ((and (< (car ebb) (- x-div 0.5)) (> (caddr ebb) (+ x-div 0.5)))
                     (setq etype (cdr (assoc 0 (entget e))))
                     (cond 
                       ((= etype "LINE")
                        (gro--cat-line-cad e x-div gap)
                       )
                       ((= etype "CIRCLE")
                        (gro--cat-circle-cad e x-div gap)
                       )
                       ((or (= etype "LWPOLYLINE") (= etype "POLYLINE"))
                        (gro--cat-lwpolyline-cad e x-div sy1 sy2 gap)
                       )
                       ((or (= etype "SPLINE") (= etype "ARC") (= etype "ELLIPSE"))
                        (gro--cat-curve-cad e x-div sy1 sy2 gap)
                       )
                     )
                    )
                    ((> cx (+ x-div 0.1))
                     (vla-move (vlax-ename->vla-object e) 
                               (vlax-3d-point '(0 0 0)) 
                               (vlax-3d-point (list gap 0.0 0.0))
                     )
                    )
                  )
                )
              )
            )
          )
        )
      )
    )
  )

  (setq dz      300.0
        bo-qua-e (append (mapcar 'gro--it-ename notes-in)
                         (mapcar '(lambda (bp) (nth 5 (cdr bp))) bang-in))
        ss-dim  (ssget "C"
                       (trans (list (- x-div 5.0) (- sy1 dz) 0.0) 0 1)
                       (trans (list (+ sx2 5.0) (+ sy2 dz) 0.0) 0 1)
                       '((8 . "1-SUNPOU"))
                )
        n-dim-cat 0
  )
  (if ss-dim
    (progn
      (setq i 0)
      (while (< i (sslength ss-dim))
        (setq e (ssname ss-dim i)
              i (1+ i)
        )
        (if (and (entget e) (not (member e bo-qua-e)))
          (progn
            (setq ebb (gro--bbox e))
            (if (and ebb
                     (>= (car ebb) (- sx1 50.0)) (<= (caddr ebb) (+ sx2 50.0))
                     (>= (cadr ebb) (- sy1 dz)) (<= (cadddr ebb) (+ sy2 dz)))
              (progn
                (setq cx    (/ (+ (car ebb) (caddr ebb)) 2.0)
                      etype (cdr (assoc 0 (entget e)))
                )
                (cond
                  ((and (< (car ebb) (- x-div 0.5)) (> (caddr ebb) (+ x-div 0.5))
                        (member etype '("LINE" "LWPOLYLINE" "POLYLINE")))
                   (if (= etype "LINE")
                     (gro--cat-line-cad e x-div gap)
                     (gro--cat-lwpolyline-cad e x-div (cadr ebb) (cadddr ebb) gap)
                   )
                   (setq n-dim-cat (1+ n-dim-cat))
                  )
                  ((> cx (+ x-div 0.1))
                   (vl-catch-all-apply 'vla-move
                                       (list (vlax-ename->vla-object e)
                                             (vlax-3d-point '(0 0 0))
                                             (vlax-3d-point (list gap 0.0 0.0))))
                  )
                )
              )
            )
          )
        )
      )
      (if (> n-dim-cat 0)
        (gro--princ (strcat "\n  -> Cat " (itoa n-dim-cat) " net dim bang qua duong chia."))
      )
    )
  )

  (setq yb     (if y-band y-band (list sx1 (- sy1 1200.0) sx2 (+ sy2 200.0)))
        da-doi nil
  )
  (foreach it-note notes-in 
    (setq t-pt (gro--it-pt it-note))
    (if (and (> (car t-pt) x-div)
             (<= (car t-pt) (+ sx2 50.0))
             (>= (cadr t-pt) (- (cadr yb) 100.0))
             (<= (cadr t-pt) (+ (cadddr yb) 100.0))
        )
      (progn
        (setq da-doi (cons (gro--it-stt it-note) da-doi))
        (setq t-ename (nth 5 it-note))
        (setq gro--dich-tach (cons (cons (gro--it-stt it-note) gap) gro--dich-tach))
        (if (and t-ename (entget t-ename)) 
          (vla-move (vlax-ename->vla-object t-ename) 
                    (vlax-3d-point '(0 0 0)) 
                    (vlax-3d-point (list gap 0.0 0.0))
          )
        )
        (foreach cd (gro--gc-cua (gro--it-stt it-note))
          (setq cd-ename (nth 5 cd))
          (if (and cd-ename (entget cd-ename))
            (vla-move (vlax-ename->vla-object cd-ename)
                      (vlax-3d-point '(0 0 0))
                      (vlax-3d-point (list gap 0.0 0.0))
            )
          )
        )
        (foreach cd (gro--sl-cua (gro--it-stt it-note) bang-in) 
          (setq cd-ename (nth 5 cd))
          (if (and cd-ename (entget cd-ename)) 
            (vla-move (vlax-ename->vla-object cd-ename) 
                      (vlax-3d-point '(0 0 0)) 
                      (vlax-3d-point (list gap 0.0 0.0))
            )
          )
        )
      )
    )
  )

  (setq notes-out 
        (mapcar 
          '(lambda (it / pt ebb) 
             (setq pt (gro--it-pt it))
             (if (member (gro--it-stt it) da-doi)
               (progn 
                 (setq pt  (list (+ (car pt) gap) (cadr pt) (caddr pt))
                       ebb (gro--it-bbox it)
                       ebb (if ebb (list (+ (car ebb) gap) (cadr ebb) (+ (caddr ebb) gap) (cadddr ebb)) nil)
                 )
                 (list (nth 0 it) pt (nth 2 it) (nth 3 it) ebb (nth 5 it))
               )
               it
             )
           )
          notes-in
        )
  )
  (setq bang-out 
        (mapcar 
          '(lambda (bp / cd pt ebb) 
             (setq cd (cdr bp)
                   pt (gro--it-pt cd)
             )
             (if (member (car bp) da-doi)
               (progn 
                 (setq pt  (list (+ (car pt) gap) (cadr pt) (caddr pt))
                       ebb (gro--it-bbox cd)
                       ebb (if ebb (list (+ (car ebb) gap) (cadr ebb) (+ (caddr ebb) gap) (cadddr ebb)) nil)
                 )
                 (cons (car bp) (list (nth 0 cd) pt (nth 2 cd) (nth 3 cd) ebb (nth 5 cd)))
               )
               bp
             )
           )
          bang-in
        )
  )
  (list notes-out bang-out)
)

(defun gro--kc-hop (b1 b2 / dx dy)
  (if (or (null b1) (null b2))
    1e99
    (progn
      (setq dx (max 0.0 (- (car b2) (caddr b1)) (- (car b1) (caddr b2)))
            dy (max 0.0 (- (cadr b2) (cadddr b1)) (- (cadr b1) (cadddr b2)))
      )
      (sqrt (+ (* dx dx) (* dy dy)))
    )
  )
)

(defun gro--text-ke-hinh-p (tb sb / cx)
  (and tb
       sb
       (setq cx (/ (+ (car tb) (caddr tb)) 2.0))
       (>= cx (- (car sb) 50.0))
       (<= cx (+ (caddr sb) 50.0))
       (or (and (<= (- (cadr sb) (cadddr tb)) 800.0) (>= (- (cadr sb) (cadddr tb)) -100.0))
           (and (<= (- (cadr tb) (cadddr sb)) 800.0) (>= (- (cadr tb) (cadddr sb)) -100.0))
           (and (<= (cadr tb) (cadddr sb)) (>= (cadddr tb) (cadr sb)))
       )
  )
)

(defun gro--hinh-co-text-thieu-p (o-s bo-qua text-reps assigned-primary co-vung / ob u ub kq)
  (setq ob (nth 2 o-s)
        kq nil
  )
  (if ob
    (foreach u text-reps
      (if (and (not kq)
               (not (member (nth 0 u) bo-qua))
               (null (assoc (nth 0 u) assigned-primary))
               (setq ub (nth 2 u))
               (<= (gro--kc-hop ub ob) 800.0)
               (or (null co-vung) (equal (nth 4 u) (nth 4 o-s)))
          )
        (setq kq (nth 0 u))
      )
    )
  )
  kq
)

(defun gro--co-vach-chia-p (h-s x1 x2 / sb sx1 sx2 sh xa xb kq e ebb eh ex)
  (setq sb  (nth 2 h-s)
        kq  nil
  )
  (if sb
    (progn
      (setq sx1 (car sb)
            sx2 (caddr sb)
            sh  (- (cadddr sb) (cadr sb))
            xa  (- (min x1 x2) 10.0)
            xb  (+ (max x1 x2) 10.0)
      )
      (foreach e (nth 1 h-s)
        (if (and (not kq) (= (type e) 'ENAME) (setq ebb (gro--bbox e)))
          (progn
            (setq eh (- (cadddr ebb) (cadr ebb)))
            (if (>= eh (* 0.9 sh))
              (foreach ex (list (car ebb) (caddr ebb))
                (if (and (> ex (+ sx1 5.0)) (< ex (- sx2 5.0)) (>= ex xa) (<= ex xb))
                  (setq kq T)
                )
              )
            )
          )
        )
      )
    )
  )
  kq
)

(defun gro--hinh-doan (enames / out e d typ pts bs x i n p q b kin)
  (foreach e enames
    (if (= (type e) 'ENAME)
      (progn
        (setq d   (entget e)
              typ (cdr (assoc 0 d))
        )
        (cond
          ((= typ "LINE")
           (setq p   (cdr (assoc 10 d))
                 q   (cdr (assoc 11 d))
                 out (cons (list (car p) (cadr p) (car q) (cadr q) e) out)
           )
          )
          ((= typ "LWPOLYLINE")
           (setq pts nil
                 bs  nil
           )
           (foreach x d
             (cond
               ((= (car x) 10) (setq pts (cons (list (cadr x) (caddr x)) pts) bs (cons 0.0 bs)))
               ((and (= (car x) 42) bs) (setq bs (cons (cdr x) (cdr bs))))
             )
           )
           (setq pts (reverse pts)
                 bs  (reverse bs)
                 kin (= 1 (logand 1 (cdr (assoc 70 d))))
                 n   (length pts)
                 i   0
           )
           (while (< i (if kin n (1- n)))
             (setq p (nth i pts)
                   q (nth (if (= (1+ i) n) 0 (1+ i)) pts)
                   b (nth i bs)
             )
             (if (and p q (< (abs b) 1e-9))
               (setq out (cons (list (car p) (cadr p) (car q) (cadr q) e) out))
             )
             (setq i (1+ i))
           )
          )
        )
      )
    )
  )
  out
)

(defun gro--diem-noi-so-phia (doans px py / trai phai s xa xb)
  (setq trai nil
        phai nil
  )
  (foreach s doans
    (if (and (< (abs (- (nth 1 s) (nth 3 s))) 0.5)
             (< (abs (- (nth 1 s) py)) 0.5)
        )
      (progn
        (setq xa (min (nth 0 s) (nth 2 s))
              xb (max (nth 0 s) (nth 2 s))
        )
        (if (and (<= xa (- px 1.0)) (>= xb (- px 0.5))) (setq trai T))
        (if (and (>= xb (+ px 1.0)) (<= xa (+ px 0.5))) (setq phai T))
      )
    )
  )
  (+ (if trai 1 0) (if phai 1 0))
)

(defun gro--tim-vach-chia-noi (s-host x-left x-right chat / sb c doans ngang dung s xm ya yb len
                               na nb diem best best-len best-diem)
  (setq sb        (nth 2 s-host)
        best      nil
        best-len  0.0
        best-diem 0
  )
  (if (setq c (assoc (nth 0 s-host) gro--vach-cache))
    (setq ngang (cadr c)
          dung  (caddr c)
    )
    (progn
      (setq doans (gro--hinh-doan (nth 1 s-host))
            ngang nil
            dung  nil
      )
      (foreach s doans
        (cond
          ((< (abs (- (nth 1 s) (nth 3 s))) 0.5) (setq ngang (cons s ngang)))
          ((< (abs (- (nth 0 s) (nth 2 s))) 0.5) (setq dung (cons s dung)))
        )
      )
      (setq ngang           (reverse ngang)
            dung            (reverse dung)
            gro--vach-cache (cons (list (nth 0 s-host) ngang dung) gro--vach-cache)
      )
    )
  )
  (if sb
    (foreach s dung
        (progn
          (setq xm  (/ (+ (nth 0 s) (nth 2 s)) 2.0)
                ya  (min (nth 1 s) (nth 3 s))
                yb  (max (nth 1 s) (nth 3 s))
                len (- yb ya)
          )
          (if (and (>= len 3.0)
                   (> xm (+ (car sb) 5.0))
                   (< xm (- (caddr sb) 5.0))
                   (>= xm (- (min x-left x-right) 10.0))
                   (<= xm (+ (max x-left x-right) 10.0))
              )
            (progn
              (setq na   (gro--diem-noi-so-phia ngang xm ya)
                    nb   (gro--diem-noi-so-phia ngang xm yb)
                    diem (cond ((and (= na 2) (= nb 2)) 2)
                               ((and (not chat) (>= (+ na nb) 3)) 1)
                               (t 0))
              )
              (if (and (> diem 0)
                       (or (> diem best-diem) (and (= diem best-diem) (> len best-len)))
                  )
                (setq best-diem diem
                      best-len  len
                      best      (list xm (if (= (cdr (assoc 0 (entget (nth 4 s)))) "LINE") (nth 4 s) nil) diem)
                )
              )
            )
          )
        )
    )
  )
  best
)

(defun gro--chon-vach-chia (h-s x1 x2 lay-cat / dv)
  (cond
    ((setq dv (gro--tim-vach-chia-noi h-s x1 x2 nil))
     (list (car dv) (cadr dv)
           (if (= (caddr dv) 2) "vach chia noi 2 dau" "vach chia o BAC (2 phan cao khac nhau)"))
    )
    ((setq dv (gro--tim-duong-chia-cat-kem-ename h-s x1 x2 lay-cat))
     (list (car dv) (cadr dv) "net dung cao >= 50% hinh")
    )
  )
)

(defun gro--t-cua-tr (tr / f)
  (if (and tr
           (setq f (nth 0 (gro--fields (gro--it-codes (nth 1 tr)))))
           (= (type f) 'STR)
           (/= f "")
      )
    (atof f)
  )
)

(defun gro--ly-do-khong-cat (tr h-tr h-s dv / sb t-bb t-cx xd p-t p-h t1 t2 d1 d2)
  (setq sb   (nth 2 h-s)
        t-bb (nth 2 tr)
        t-cx (/ (+ (car t-bb) (caddr t-bb)) 2.0)
  )
  (cond
    ((null dv) "khong tim thay vach chia that (khong cat o trung diem 2 text nua)")
    ((and (setq t1 (gro--t-cua-tr tr))
          (setq t2 (gro--t-cua-tr h-tr))
          (not (equal t1 t2 1e-3))
     )
     (strcat "do day khac nhau (t=" (rtos t1 2 1) " / t=" (rtos t2 2 1) ")")
    )
    (t
     (setq xd (car dv))
     (if (< t-cx xd)
       (setq p-t (list (car sb) (cadr sb) xd (cadddr sb))
             p-h (list xd (cadr sb) (caddr sb) (cadddr sb))
       )
       (setq p-t (list xd (cadr sb) (caddr sb) (cadddr sb))
             p-h (list (car sb) (cadr sb) xd (cadddr sb))
       )
     )
     (setq d1 (gro--kc-hop t-bb p-t)
           d2 (gro--kc-hop t-bb p-h)
     )
     (cond
       ((< (min (- xd (car sb)) (- (caddr sb) xd)) 200.0)
        (strcat "doan cat ra qua ngan (< 200mm) tai X = " (rtos xd 2 1))
       )
       ((> d1 800.0)
        (strcat "text cach doan hinh cua no " (rtos d1 2 0) "mm (> 800 - ghep hinh se khong nhan)")
       )
       ((> d1 (+ d2 0.5))
        (strcat "text khong gan doan hinh cua no hon doan con lai (" (rtos d1 2 0) " / " (rtos d2 2 0) "mm)")
       )
     )
    )
  )
)

(defun gro--tt-in (s / g i)
  (gro--princ s)
  (setq g s)
  (while (setq i (vl-string-search "\n" g))
    (setq g (strcat (substr g 1 i) (if (= i 0) "" " | ") (substr g (+ i 2))))
  )
  (vl-catch-all-apply 'ohta_net_log (list "GRO" g))
  (princ)
)

(defun gro--tach-tam-gop-cad (notes-in bang-in lay-cat khungs-pham-vi / 
                              notes bang shapes co-vung text-reps assigned-primary 
                              changed host-match tr tid t-it t-bb t-pt tr-vid t-cx t-cy 
                              pair h-tid h-s h-bb h-vid h-w h-tr h-it h-cy h-h-text 
                              x-left x-right div-info x-div e-div gap bb-right 
                              other-shapes other-notes kq-cut t-own n-lap ds-thieu u-can h-cx o ob div-phu cum-h
                              gro--vach-cache md div-nguon dv ly-do ds-tu-choi h-cx2 h-chong tol-hang
                             )
  (setq notes   notes-in
        bang    bang-in
        co-vung (and khungs-pham-vi 
                     (listp khungs-pham-vi) 
                     (> (length khungs-pham-vi) 0) 
                     (listp (car (car khungs-pham-vi)))
                )
        changed T
  )
  (setq n-lap 0)
  (while (and changed (< n-lap 30))
    (setq changed         nil
          n-lap           (1+ n-lap)
          gro--vach-cache nil
    )
    (gro--moc "4d: quet hinh (cat tam gop)")
    (setq shapes (gro--quet-hinh lay-cat khungs-pham-vi notes))
    (gro--moc "4d: cat tam gop")
    (if shapes
      (progn 
        (setq shapes 
              (mapcar 
                '(lambda (s) 
                   (append s 
                           (list 
                             (if co-vung 
                               (gro--vung-cua (nth 3 s) (nth 2 s) khungs-pham-vi)
                               nil
                             )
                           )
                   )
                 )
                shapes
              )
        )
        (setq text-reps nil)
        (foreach it notes 
          (setq stt        (gro--it-stt it)
                cand-items (gro--sl-cua stt bang)
                bb-rep     (gro--it-bbox it)
          )
          (foreach cd cand-items (setq bb-rep (gro--bb-gop-2 bb-rep (gro--it-bbox cd))))
          (setq tr-vid (if co-vung (gro--vung-cua (gro--it-pt it) bb-rep khungs-pham-vi) nil))
          (setq text-reps (cons (list stt it bb-rep (gro--it-pt it) tr-vid) text-reps))
        )
        (setq text-reps (reverse text-reps))

        (gro--moc "4d: ghep hinh (Hungarian)")
        (setq assigned-primary
              (gro--ghep-hinh-chinh shapes 
                                   (mapcar '(lambda (tr) 
                                              (list (nth 0 tr) (nth 2 tr) (nth 3 tr) (nth 4 tr) (gro--it-h (nth 1 tr)))
                                            ) 
                                           text-reps
                                   ) 
                                   co-vung khungs-pham-vi 800.0
              )
        )

        (gro--moc "4d: tim tam gop")
        (setq host-match nil
              ds-tu-choi nil
              ds-thieu   (vl-remove-if '(lambda (x) (assoc (nth 0 x) assigned-primary)) text-reps)
        )
        (foreach tr (if ds-thieu text-reps nil)
          (if (null host-match)
            (progn 
              (setq tid (nth 0 tr))
              (if (or (setq t-own (cdr (assoc tid assigned-primary))) T)
                (progn 
                  (setq t-it   (nth 1 tr)
                        t-bb   (nth 2 tr)
                        t-pt   (gro--it-pt t-it)
                        tr-vid (nth 4 tr)
                        t-cx   (/ (+ (car t-bb) (caddr t-bb)) 2.0)
                        t-cy   (/ (+ (cadr t-bb) (cadddr t-bb)) 2.0)
                  )
                  (foreach md '(1 2)
                  (foreach pair assigned-primary
                    (if (null host-match)
                      (progn
                        (setq h-tid    (car pair)
                              h-s      (cdr pair)
                              h-bb     (nth 2 h-s)
                              h-vid    (nth 4 h-s)
                              h-w      (- (caddr h-bb) (car h-bb))
                              h-tr     (assoc h-tid text-reps)
                              h-it     (if h-tr (nth 1 h-tr) nil)
                              h-cy     (if h-tr 
                                         (/ (+ (cadr (nth 2 h-tr)) (cadddr (nth 2 h-tr))) 2.0)
                                         t-cy
                                       )
                              h-h-text (if h-it (gro--it-h h-it) 5.0)
                              h-chong  (if h-tr
                                         (max 0.0 (- (min (cadddr (nth 2 h-tr)) (cadddr h-bb))
                                                     (max (cadr (nth 2 h-tr)) (cadr h-bb))))
                                         0.0
                                       )
                              tol-hang (+ (max 5.0 h-h-text) h-chong)
                        )
                        (if (and (gro--text-ke-hinh-p t-bb h-bb)
                                 (or (null co-vung) (equal tr-vid h-vid))
                                 (if (= md 1)
                                   (<= (abs (- t-cy h-cy)) tol-hang)
                                   (> (abs (- t-cy h-cy)) tol-hang)
                                 )
                                 (or (null t-own)
                                     (and (/= (nth 0 t-own) (nth 0 h-s))
                                          (setq u-can (gro--hinh-co-text-thieu-p t-own (list tid h-tid) text-reps assigned-primary co-vung))
                                          (gro--co-vach-chia-p h-s t-cx
                                                               (if h-tr
                                                                 (/ (+ (car (nth 2 h-tr)) (caddr (nth 2 h-tr))) 2.0)
                                                                 (/ (+ (car h-bb) (caddr h-bb)) 2.0)
                                                               )
                                          )
                                     )
                                 )
                                 (or (= md 1)
                                     (gro--tim-vach-chia-noi h-s t-cx
                                                             (if h-tr
                                                               (/ (+ (car (nth 2 h-tr)) (caddr (nth 2 h-tr))) 2.0)
                                                               (/ (+ (car h-bb) (caddr h-bb)) 2.0)
                                                             )
                                                             T
                                     )
                                 )
                            )
                          (progn
                            (setq h-cx2 (if h-tr
                                          (/ (+ (car (nth 2 h-tr)) (caddr (nth 2 h-tr))) 2.0)
                                          (/ (+ (car h-bb) (caddr h-bb)) 2.0)
                                        )
                                  dv    (gro--chon-vach-chia h-s (min t-cx h-cx2) (max t-cx h-cx2) lay-cat)
                                  ly-do (gro--ly-do-khong-cat tr h-tr h-s dv)
                            )
                            (if ly-do
                              (if (not (assoc tid ds-tu-choi))
                                (setq ds-tu-choi (cons (list tid h-tid ly-do) ds-tu-choi))
                              )
                              (setq host-match (list tr pair h-tr t-own (if t-own u-can nil) dv))
                            )
                          )
                        )
                      )
                    )
                  )
                  )
                )
              )
            )
          )
        )

        (if (null host-match)
          (foreach u (reverse ds-tu-choi)
            (gro--tt-in (strcat "\n[TACH TAM CAD] KHONG cat Tam #" (itoa (cadr u)) " cho Text #" (itoa (car u))
                           ": " (caddr u) " (muc 186b)."))
          )
        )
        (if (and ds-thieu (null host-match))
          (foreach tr (vl-remove-if '(lambda (x) (assoc (nth 0 x) ds-tu-choi)) ds-thieu)
            (foreach pair assigned-primary
              (setq h-s  (cdr pair)
                    h-bb (nth 2 h-s)
              )
              (if (and h-bb
                       (>= (- (caddr h-bb) (car h-bb)) 400.0)
                       (gro--text-ke-hinh-p (nth 2 tr) h-bb)
                       (or (null co-vung) (equal (nth 4 tr) (nth 4 h-s)))
                  )
                (gro--tt-in (strcat "\n[TACH TAM CAD] Text #" (itoa (nth 0 tr)) " THIEU HINH, canh hinh gop cua Tam #"
                               (itoa (car pair)) " (X" (rtos (car h-bb) 2 0) ".." (rtos (caddr h-bb) 2 0)
                               " Y" (rtos (cadr h-bb) 2 0) ".." (rtos (cadddr h-bb) 2 0) ") nhung KHONG cat:"
                               "\n  -> lech hang Y voi text chu va khong co vach chia noi giua 2 text (muc 186)."))
              )
            )
          )
        )

        (if host-match 
          (progn 
            (setq tr       (nth 0 host-match)
                  pair     (nth 1 host-match)
                  h-tr     (nth 2 host-match)
                  t-own    (nth 3 host-match)
                  u-can    (nth 4 host-match)
                  tid      (nth 0 tr)
                  h-tid    (car pair)
                  h-s      (cdr pair)
                  h-bb     (nth 2 h-s)
                  t-cx     (/ (+ (car (nth 2 tr)) (caddr (nth 2 tr))) 2.0)
                  h-cx     (if h-tr 
                             (/ (+ (car (nth 2 h-tr)) (caddr (nth 2 h-tr))) 2.0)
                             (/ (+ (car h-bb) (caddr h-bb)) 2.0)
                           )
                  x-left   (min t-cx h-cx)
                  x-right  (max t-cx h-cx)
            )
            (gro--moc "4d: cat + doi CAD")
            (setq div-info  (nth 5 host-match)
                  x-div     (car div-info)
                  e-div     (cadr div-info)
                  div-nguon (caddr div-info)
            )
            (setq bb-right     (list x-div (cadr h-bb) (caddr h-bb) (cadddr h-bb))
                  other-shapes (vl-remove-if '(lambda (s) (= (nth 0 s) (nth 0 h-s))) shapes)
                  other-notes  (vl-remove-if '(lambda (n) (or (= (gro--it-stt n) tid) (= (gro--it-stt n) h-tid))) notes)
                  gap          (gro--tim-khoang-cach-doi-an-toan bb-right other-shapes other-notes)
            )
            (gro--tt-in (strcat "\n[TACH TAM CAD] Phat hien Tam #" (itoa tid) 
                           " bi gop trong Tam #" (itoa h-tid) 
                           " (Rong " (rtos (- (caddr h-bb) (car h-bb)) 2 1) "mm)." 
                           (if t-own
                             (strcat "\n  -> Text #" (itoa tid) " DA co hinh #" (itoa (nth 0 t-own))
                                     " (canh-canh " (rtos (gro--kc-hop (nth 2 tr) (nth 2 t-own)) 2 0)
                                     "mm), hinh do dang bi Text #" (if u-can (itoa u-can) "?")
                                     " THIEU HINH can - muc 133."
                             )
                             (strcat "\n  -> Text #" (itoa tid) " khong co hinh rieng.")
                           )
                           "\n  -> Hinh chu X" (rtos (car h-bb) 2 0) ".." (rtos (caddr h-bb) 2 0)
                           " Y" (rtos (cadr h-bb) 2 0) ".." (rtos (cadddr h-bb) 2 0) "."
                           "\n  -> Duong chia cat tai X = " (rtos x-div 2 1) "mm (" div-nguon ")."
                           "\n  -> Tien hanh cat dut va DOI sang phai " (rtos gap 2 0) "mm..."
                   )
            )
            (setq cum-h (gro--hinh-chieu-cua-cum h-tid text-reps assigned-primary shapes co-vung khungs-pham-vi bang))
            (setq kq-cut (gro--cat-va-doi-thuc-the-cad h-s x-div e-div gap notes bang lay-cat
                          (gro--bbox-gop (list h-bb (nth 2 tr) (if h-tr (nth 2 h-tr) nil)))))
            (setq notes   (car kq-cut)
                  bang    (cadr kq-cut)
                  changed T
            )
            (foreach o cum-h
              (if (and (setq ob (nth 2 o))
                       (< (car ob) (- x-div 10.0))
                       (> (caddr ob) (+ x-div 10.0))
                  )
                (progn
                  (setq div-phu (gro--tim-duong-chia-cat-kem-ename o (- x-div 30.0) (+ x-div 30.0) lay-cat))
                  (gro--princ (strcat "\n  -> Cat them hinh chieu cung cum X" (rtos (car ob) 2 0) ".." (rtos (caddr ob) 2 0)
                                 " Y" (rtos (cadr ob) 2 0) ".." (rtos (cadddr ob) 2 0)
                                 " tai X = " (rtos (if div-phu (car div-phu) x-div) 2 1) " (muc 151)."))
                  (gro--cat-hinh-phu o (if div-phu (car div-phu) x-div) (if div-phu (cadr div-phu) nil) gap lay-cat)
                )
              )
            )
          )
        )
      )
    )
  )
  (list notes bang shapes assigned-primary)
)

(defun gro--tach-tam-gop-cho-text-thieu (text-reps assigned-primary shapes co-vung lay-cat /)
  assigned-primary
)

(defun gro--bbox-va-cham-p (bb1 bb2 pad-x pad-y / dx dy)
  (if (or (null bb1) (null bb2))
    nil
    (progn
      (setq dx (max 0.0 (max (- (car bb1) (caddr bb2)) (- (car bb2) (caddr bb1))))
            dy (max 0.0 (max (- (cadr bb1) (cadddr bb2)) (- (cadr bb2) (cadddr bb1))))
      )
      (and (<= dx pad-x) (<= dy pad-y))
    )
  )
)

(defun gro--xu-ly-cap-doi-xung-thieu-hinh (notes-in bang-in lay-cat khungs-pham-vi max-dist /
                                           notes bang co-vung text-reps shapes pairs s s-vid s-bb
                                           tr tr-vid tr-bb tr-pt d assigned-primary used-sids used-tids
                                           p sid tid cand-items stt bb-rep shapeless-notes sn kind
                                           target-kind cands h pad-x pad-y c-it cand-it sorted-cands
                                           pair-cand honzu-note gyakuzu-note prim-stt sec-stt s-sec
                                           unmatched-notes sn-vid cd-vid t-sn t-cd
                                          )
  (setq notes notes-in
        bang  bang-in
  )
  (if (or (null max-dist) (<= max-dist 0.0))
    (setq max-dist 800.0)
  )
  (setq co-vung (and khungs-pham-vi 
                     (listp khungs-pham-vi) 
                     (> (length khungs-pham-vi) 0) 
                     (listp (car (car khungs-pham-vi)))
                )
  )
  (gro--moc "4d: cat tam gop")
  (setq kq-cad-tach (gro--tach-tam-gop-cad notes bang lay-cat khungs-pham-vi))
  (setq notes            (nth 0 kq-cad-tach)
        bang             (nth 1 kq-cad-tach)
        shapes           (nth 2 kq-cad-tach)
        assigned-primary (nth 3 kq-cad-tach)
  )

  (gro--moc "4d: ghep cap doi xung")
  (setq shapeless-notes nil)
  (foreach it notes
    (setq stt (gro--it-stt it))
    (if (null (assoc stt assigned-primary))
      (setq shapeless-notes (cons it shapeless-notes))
    )
  )
  (setq shapeless-notes (reverse shapeless-notes))

  (foreach sn shapeless-notes
    (if (member (gro--it-stt sn) (mapcar 'gro--it-stt notes))
      (progn
        (setq kind (gro--it-loai-sl sn))
        (if (or (equal kind "HONZU") (equal kind "GYAKUZU"))
          (progn
            (setq target-kind (if (equal kind "HONZU") "GYAKUZU" "HONZU")
                  cands       nil
                  h           (gro--it-h sn)
            )
            (if (or (null h) (<= h 0)) (setq h 5.0))
            (setq pad-x  (max 80.0 (* 5.0 h))
                  pad-y  (max 50.0 (* 5.0 h))
                  c-it   (gro--it-center sn)
                  sn-vid (if co-vung (gro--vung-cua (gro--it-pt sn) (gro--it-bbox sn) khungs-pham-vi) nil)
                  t-sn   (nth 0 (gro--fields (gro--it-codes sn)))
            )
            (foreach cand-it notes
              (if (/= (gro--it-stt cand-it) (gro--it-stt sn))
                (if (equal (gro--it-loai-sl cand-it) target-kind)
                  (progn
                    (setq cd-vid (if co-vung (gro--vung-cua (gro--it-pt cand-it) (gro--it-bbox cand-it) khungs-pham-vi) nil)
                          t-cd   (nth 0 (gro--fields (gro--it-codes cand-it)))
                    )
                    (if (and (or (null co-vung) (equal sn-vid cd-vid))
                             (or (null t-sn) (null t-cd) (= t-sn "") (= t-cd "") (equal (atof t-sn) (atof t-cd) 1e-3))
                        )
                      (if (gro--bbox-va-cham-p (gro--it-bbox sn) (gro--it-bbox cand-it) pad-x pad-y)
                        (setq cands (cons cand-it cands))
                      )
                    )
                  )
                )
              )
            )
            (if cands
              (progn
                (setq sorted-cands
                      (vl-sort cands
                               '(lambda (c1 c2)
                                  (< (distance c-it (gro--it-center c1))
                                     (distance c-it (gro--it-center c2))
                                  )
                                )
                      )
                      pair-cand (car sorted-cands)
                )
                (if (equal kind "HONZU")
                  (setq honzu-note   sn
                        gyakuzu-note pair-cand
                  )
                  (setq honzu-note   pair-cand
                        gyakuzu-note sn
                  )
                )
                (setq prim-stt (gro--it-stt honzu-note)
                      sec-stt  (gro--it-stt gyakuzu-note)
                )
                (if (setq s-sec (cdr (assoc sec-stt assigned-primary)))
                  (setq assigned-primary (cons (cons prim-stt s-sec)
                                               (vl-remove-if '(lambda (x) (= (car x) sec-stt)) assigned-primary)
                                         )
                  )
                )
                (setq bang (mapcar '(lambda (bp) (if (= (car bp) sec-stt) (cons prim-stt (cdr bp)) bp)) bang))
                (setq gro--gc-gan (mapcar '(lambda (bp) (if (= (car bp) sec-stt) (cons prim-stt (cdr bp)) bp)) gro--gc-gan))
                (setq bang (cons (cons prim-stt gyakuzu-note) bang))
                (setq notes (vl-remove-if '(lambda (x) (= (gro--it-stt x) sec-stt)) notes))
                (gro--princ (strcat "\n[DOI XUNG] Da ghep cap text doi xung: Honzu #"
                               (itoa prim-stt) " va Gyakuzu #" (itoa sec-stt)
                               " thanh 1 cum dung chung hinh!"
                       )
                )
              )
            )
          )
        )
      )
    )
  )

  (setq unmatched-notes nil)
  (foreach it notes
    (setq stt (gro--it-stt it))
    (if (null (assoc stt assigned-primary))
      (setq unmatched-notes (cons it unmatched-notes))
    )
  )
  (setq unmatched-notes (reverse unmatched-notes))
  (if unmatched-notes
    (progn
      (gro--princ (strcat "\n*** CANH BAO: Phat hien " (itoa (length unmatched-notes))
                     " text ghi chu KHONG TIM THAY HINH VE CAT GIA CONG:"
             )
      )
      (foreach it unmatched-notes
        (gro--princ (strcat "\n    -> Text #" (itoa (gro--it-stt it))
                       " [" (bg--codes-str (gro--it-codes it)) "]"
                       " tai toa do (X=" (rtos (car (gro--it-pt it)) 2 1)
                       ", Y=" (rtos (cadr (gro--it-pt it)) 2 1) ")"
               )
        )
      )
      (gro--princ "\n    (Vui long kiem tra lai layer net cat hoac hinh ve tuong ung!)")
    )
  )
  (list notes bang unmatched-notes)
)


(defun gro--tia-cat-bb-p (p0 dir bb / x0 y0 dx dy x1 y1 x2 y2 tmin tmax tx1 tx2 ty1 ty2 tmp)
  (setq x0   (car p0)   y0   (cadr p0)
        dx   (car dir)  dy   (cadr dir)
        x1   (car bb)   y1   (cadr bb)
        x2   (caddr bb) y2   (cadddr bb)
        tmin 0.0
        tmax 1e9
  )
  (if (> (abs dx) 1e-6)
    (progn
      (setq tx1 (/ (- x1 x0) dx)
            tx2 (/ (- x2 x0) dx)
      )
      (if (> tx1 tx2) (setq tmp tx1 tx1 tx2 tx2 tmp))
      (if (> tx1 tmin) (setq tmin tx1))
      (if (< tx2 tmax) (setq tmax tx2))
    )
    (if (or (< x0 x1) (> x0 x2)) (setq tmin 1e9 tmax -1e9))
  )
  (if (> (abs dy) 1e-6)
    (progn
      (setq ty1 (/ (- y1 y0) dy)
            ty2 (/ (- y2 y0) dy)
      )
      (if (> ty1 ty2) (setq tmp ty1 ty1 ty2 ty2 tmp))
      (if (> ty1 tmin) (setq tmin ty1))
      (if (< ty2 tmax) (setq tmax ty2))
    )
    (if (or (< y0 y1) (> y0 y2)) (setq tmin 1e9 tmax -1e9))
  )
  (if (and (<= tmin tmax) (>= tmax 0.0))
    (max 0.0 tmin)
    nil
  )
)

(defun gro--bb-overlap-p (bb1 bb2)
  (and (<= (car bb1) (caddr bb2))
       (>= (caddr bb1) (car bb2))
       (<= (cadr bb1) (cadddr bb2))
       (>= (cadddr bb1) (cadr bb2))
  )
)

(defun gro--pt-trong-bb-p (pt bb tol / t-val)
  (setq t-val (if tol tol 0.0))
  (and (>= (car pt) (- (car bb) t-val))
       (<= (car pt) (+ (caddr bb) t-val))
       (>= (cadr pt) (- (cadr bb) t-val))
       (<= (cadr pt) (+ (cadddr bb) t-val))
  )
)

(defun gro--bango-ent-p (e / ed str st)
  (if (and e (setq ed (entget e)))
    (or
      (assoc -3 ed)
      (and (setq st (cdr (assoc 7 ed)))
           (wcmatch (strcase st) "*GURO*"))
      (and (member (cdr (assoc 0 ed)) '("TEXT" "MTEXT"))
           (= (cdr (assoc 62 ed)) 1)
           (setq str (cdr (assoc 1 ed)))
           (wcmatch str "#*,#*-#*")
           (not (wcmatch (strcase str) "*%%C*,*R*,*DIA*,*X*,*T=*")))
    )
  )
)

(defun gro--bb-trong-ghi-chu-p (bb nbbs / c)
  (if bb
    (progn
      (setq c (list (/ (+ (car bb) (caddr bb)) 2.0) (/ (+ (cadr bb) (cadddr bb)) 2.0)))
      (vl-some '(lambda (nb) (and nb (gro--pt-trong-bb-p c nb 1.0))) nbbs)
    )
  )
)

(defun gro--diem-xa-nhat (pt ents / e ed q best dmax d)
  (setq dmax -1.0)
  (foreach e ents
    (setq ed (entget e))
    (if (= (cdr (assoc 0 ed)) "LINE")
      (foreach q (list (cdr (assoc 10 ed)) (cdr (assoc 11 ed)))
        (setq d (distance (list (car pt) (cadr pt)) (list (car q) (cadr q))))
        (if (> d dmax)
          (setq dmax d
                best (list (car q) (cadr q))
          )
        )
      )
    )
  )
  best
)

(defun gro--goc-gan-p (a b tol / d)
  (setq d (abs (rem (- a b) (* 2.0 pi))))
  (if (> d pi) (setq d (- (* 2.0 pi) d)))
  (<= d tol)
)
(defun gro--net-gong-goc-p (ed c r a1 a2 / p1 p2 dx dy len d-line d1 d2 pf dn df ang)
  (setq p1 (cdr (assoc 10 ed))
        p2 (cdr (assoc 11 ed))
  )
  (if (and p1 p2 c r (> r 0.0))
    (progn
      (setq p1  (list (car p1) (cadr p1))
            p2  (list (car p2) (cadr p2))
            c   (list (car c) (cadr c))
            dx  (- (car p2) (car p1))
            dy  (- (cadr p2) (cadr p1))
            len (sqrt (+ (* dx dx) (* dy dy)))
      )
      (if (> len 1e-6)
        (progn
          (setq d-line (/ (abs (- (* dx (- (cadr c) (cadr p1))) (* dy (- (car c) (car p1))))) len)
                d1     (distance c p1)
                d2     (distance c p2)
                pf     (if (> d1 d2) p1 p2)
                dn     (min d1 d2)
                df     (max d1 d2)
                ang    (angle c pf)
          )
          (and (<= d-line (max 1.0 (* 0.05 r)))
               (>= df (* 0.5 r))
               (<= dn (* 1.3 r))
               (or (gro--goc-gan-p ang a1 0.105) (gro--goc-gan-p ang a2 0.105))
          )
        )
      )
    )
  )
)

(defun gro--dim-dai (texts-lin lines-cont)
  (if (null texts-lin)
    nil
    (gro--cs-goi "dimdai" 'gro_net_dim_dai
      (list (mapcar '(lambda (x) (list (nth 0 x) (nth 2 x) (nth 3 x) (nth 4 x) (nth 5 x) (nth 6 x)))
                    texts-lin)
            lines-cont)
      (length texts-lin))
  )
)

(defun gro--loc-dim-net (ss-all-dims notes note-bbs all-k-ents)
  (gro--cs-goi "locdim" 'gro_net_loc_dim_net (list ss-all-dims note-bbs all-k-ents) 3)
)

(defun gro--thu-thap-dim-units (shapes khungs-pham-vi co-vung notes cum-khois-map /
                                note-bbs all-k-ents
                                ss-all-dims i e ed etype lay d-bb w h
                                lines-cont arcs-cont native-dims parsed-texts
                                texts-lin texts-hole texts-ang used-ents dim-units
                                item e-txt str v pt-t rot h-txt bb-txt bb-15 tol
                                best-line min-dist e-line ed-line p1 p2 len-line
                                ang-line da-line cand-ticks cand-e ced cp1 cp2
                                c-ang diff-ang c-len d-seg1 d-seg2 d1 d2 p-near p-far
                                v-dx v-dy len-v ray-dir p-mid dim-ents sub-bb
                                e-arc ed-arc c-arc r-arc a-start a-end sweep a-mid
                                shelf-lines s-ang sh-e sh-ed sp1 sp2 lp-len is-joint other-p
                                pt10 pt13 pt14 ray-d r-hole best-mem best-pts cand-dim chuoi kq-dd r-dd kq-loc)
  (setq note-bbs    (mapcar 'gro--it-bbox notes)
        all-k-ents  (if cum-khois-map
                      (apply 'append (mapcar '(lambda (pair) (apply 'append (cdr pair))) cum-khois-map))
                      nil
                    )
        dim-units   nil
        used-ents   nil
        lines-cont  nil
        arcs-cont   nil
        native-dims nil
  )
  (setq ss-all-dims
        (ssget "X"
               '((-4 . "<OR")
                 (8 . "1-SUNPOU")
                 (8 . "*DIM*")
                 (8 . "*SUNPOU*")
                 (0 . "DIMENSION")
                 (-4 . "OR>")
                )
        )
  )
  (if (and ss-all-dims (> (sslength ss-all-dims) 0))
    (progn
      (setq kq-loc      (gro--loc-dim-net ss-all-dims notes note-bbs all-k-ents)
            lines-cont  (nth 0 kq-loc)
            arcs-cont   (nth 1 kq-loc)
            native-dims (nth 2 kq-loc)
      )

      (gro--moc "khung: dim doc text so")
      (setq parsed-texts (gro--geom-parse-dim-texts "1-SUNPOU" ss-all-dims))
      (setq texts-lin  (vl-remove-if '(lambda (x) (or (gro--bb-trong-ghi-chu-p (nth 6 x) note-bbs)
                                                      (gro--bango-ent-p (car x))
                                                      (member (car x) all-k-ents)))
                                     (nth 0 parsed-texts))
            texts-hole (vl-remove-if '(lambda (x) (or (gro--bb-trong-ghi-chu-p (nth 6 x) note-bbs)
                                                      (gro--bango-ent-p (car x))
                                                      (member (car x) all-k-ents)))
                                     (nth 1 parsed-texts))
            texts-ang  (vl-remove-if '(lambda (x) (or (gro--bb-trong-ghi-chu-p (nth 6 x) note-bbs)
                                                      (gro--bango-ent-p (car x))
                                                      (member (car x) all-k-ents)))
                                     (nth 2 parsed-texts))
      )

      (gro--moc "khung: dim 2 net")
      (foreach item texts-hole
        (setq e-txt  (nth 0 item)
              r-hole (gro--geom-match-hole-leaders (list item) lines-cont nil nil)
        )
        (if r-hole
          (progn
            (setq dim-ents (cons e-txt r-hole)
                  sub-bb   (gro--bbox-gop (mapcar 'gro--bbox dim-ents))
                  other-p  (gro--diem-xa-nhat (nth 3 item) r-hole)
            )
            (if sub-bb
              (setq dim-units (cons (list 'HOLE_RADIAL dim-ents sub-bb nil nil other-p) dim-units)
                    used-ents (append dim-ents used-ents)
              )
            )
          )
          (if (nth 7 item) (setq texts-lin (cons item texts-lin)))
        )
      )

      (gro--moc "khung: dim dai")
      (setq kq-dd (gro--dim-dai texts-lin lines-cont))
      (foreach item texts-lin
        (setq e-txt (nth 0 item)
              r-dd  (car kq-dd)
              kq-dd (cdr kq-dd)
        )
        (if r-dd
          (progn
            (setq dim-ents (append (list e-txt) (nth 0 r-dd) (nth 1 r-dd))
                  sub-bb   (gro--bbox-gop (mapcar 'gro--bbox dim-ents))
            )
            (if sub-bb
              (progn
                (setq dim-units (cons (list 'LINEAR dim-ents sub-bb (nth 2 r-dd) (nth 3 r-dd) nil) dim-units))
                (setq used-ents (append dim-ents used-ents))
              )
            )
          )
        )
      )

      (gro--moc "khung: dim goc")
      (foreach item texts-ang
        (setq e-txt  (nth 0 item)
              str    (nth 1 item)
              a-deg  (nth 2 item)
              pt-t   (nth 3 item)
              rot    (nth 4 item)
              h-txt  (nth 5 item)
              bb-txt (nth 6 item)
        )
        (foreach e-arc arcs-cont
          (setq ed-arc  (entget e-arc)
                c-arc   (cdr (assoc 10 ed-arc))
                r-arc   (cdr (assoc 40 ed-arc))
                a-start (cdr (assoc 50 ed-arc))
                a-end   (cdr (assoc 51 ed-arc))
          )
          (if (and c-arc r-arc a-start a-end (<= (gro--dist-pt-arc pt-t ed-arc) (max 65.0 (* 8.0 h-txt))))
            (progn
              (if (>= a-end a-start)
                (setq sweep (- a-end a-start))
                (setq sweep (+ (* 2.0 pi) (- a-end a-start)))
              )
              (if (or (<= (abs (- (/ (* sweep 180.0) pi) a-deg)) 7.5)
                      (<= (abs (- (abs (- 180.0 (/ (* sweep 180.0) pi))) a-deg)) 7.5))
                (progn
                  (setq a-mid   (+ a-start (/ sweep 2.0))
                        p-mid   (list (+ (car c-arc) (* r-arc (cos a-mid)))
                                      (+ (cadr c-arc) (* r-arc (sin a-mid)))
                                )
                        ray-dir (list (- (cos a-mid)) (- (sin a-mid)))
                        dim-ents (append (list e-txt e-arc)
                                         (vl-remove-if-not
                                           '(lambda (l)
                                              (and (not (member l used-ents))
                                                   (gro--net-gong-goc-p (entget l) c-arc r-arc a-start a-end)))
                                           lines-cont))
                        sub-bb   (gro--bbox-gop (mapcar 'gro--bbox dim-ents))
                  )
                  (if sub-bb
                    (progn
                      (setq dim-units (cons (list 'ANGULAR dim-ents sub-bb p-mid ray-dir nil) dim-units))
                      (setq used-ents (append dim-ents used-ents))
                    )
                  )
                )
              )
            )
          )
        )
      )

      (gro--moc "khung: dim native + net le")
      (foreach e-dim native-dims
        (setq d-bb (gro--bbox e-dim)
              ed   (entget e-dim)
              pt10 (cdr (assoc 10 ed))
              pt13 (cdr (assoc 13 ed))
        )
        (if d-bb
          (progn
            (setq dim-units (cons (list 'NATIVE_DIM (list e-dim) d-bb pt10 nil pt13) dim-units))
            (setq used-ents (cons e-dim used-ents))
          )
        )
      )

      (setq i 0)
      (while (< i (sslength ss-all-dims))
        (setq e (ssname ss-all-dims i)
              i (1+ i)
        )
        (if (not (member e used-ents))
          (progn
            (setq ed   (entget e)
                  d-bb (gro--bbox e)
            )
            (if (and d-bb
                     (not (gro--giay-p ed))
                     (not (gro--layer-dau-ra-p e))
                     (not (gro--bango-ent-p e))
                     (not (member e all-k-ents))
                     (not (vl-some '(lambda (it) (equal e (gro--it-ename it))) notes))
                     (not (gro--bb-trong-ghi-chu-p d-bb note-bbs))
                     (not (and (member (cdr (assoc 0 ed)) '("TEXT" "MTEXT"))
                               (cdr (assoc 1 ed))
                               (wcmatch (strcase (cdr (assoc 1 ed))) "*T=*,*T =*")))
                )
              (setq dim-units (cons (list 'LOOSE (list e) d-bb
                                          (list (/ (+ (car d-bb) (caddr d-bb)) 2.0)
                                                (/ (+ (cadr d-bb) (cadddr d-bb)) 2.0))
                                          nil nil)
                                    dim-units
                              )
              )
            )
          )
        )
      )
    )
  )
  dim-units
)

(defun gro--gan-dim-cho-hinh (dim-units shapes khungs-pham-vi co-vung /
                              shape-dims-map u kind ents dim-bb p-mid ray-dir p-tip
                              d-center d-vid best-s min-t min-d s s-bb s-center
                              s-vid t-hit dist cd sid cur-dims
                              cnt-lin cnt-ang cnt-hole cnt-other min-a s-a chac)
  (setq shape-dims-map nil
        cnt-lin        0
        cnt-ang        0
        cnt-hole       0
        cnt-other      0
  )
  (if (and dim-units shapes)
    (progn
      (foreach u dim-units
        (setq kind    (nth 0 u)
              ents    (nth 1 u)
              dim-bb  (nth 2 u)
              p-mid   (nth 3 u)
              ray-dir (nth 4 u)
              p-tip   (nth 5 u)
              d-center (list (/ (+ (car dim-bb) (caddr dim-bb)) 2.0)
                             (/ (+ (cadr dim-bb) (cadddr dim-bb)) 2.0)
                       )
              d-vid   (if co-vung (gro--vung-cua d-center dim-bb khungs-pham-vi) nil)
              best-s  nil
              min-t   1e9
              min-a   1e30
              min-d   1e9
              chac    nil
        )

        (cond
          ((= kind 'LINEAR)
           (if (and p-mid ray-dir)
             (foreach s shapes
               (setq s-bb  (nth 2 s)
                     s-vid (nth 4 s)
               )
               (if (or (null co-vung) (equal d-vid s-vid))
                 (progn
                   (setq t-hit (gro--tia-cat-bb-p p-mid ray-dir s-bb)
                         s-a   (* (- (caddr s-bb) (car s-bb)) (- (cadddr s-bb) (cadr s-bb)))
                   )
                   (if (and t-hit
                            (<= t-hit 250.0)
                            (or (< t-hit (- min-t 1e-6))
                                (and (equal t-hit min-t 1e-6) (< s-a min-a))
                            )
                       )
                     (setq min-t  t-hit
                           min-a  s-a
                           best-s s
                     )
                   )
                 )
               )
             )
           )
           (setq chac (if best-s T nil))
           (if (null best-s)
             (foreach s shapes
               (setq s-bb  (nth 2 s)
                     s-vid (nth 4 s)
               )
               (if (or (null co-vung) (equal d-vid s-vid))
                 (progn
                   (setq dist (gro--khoang-cach-bb dim-bb s-bb))
                   (if (and (< dist min-d) (<= dist 180.0))
                     (setq min-d  dist
                           best-s s
                     )
                   )
                 )
               )
             )
           )
           (if best-s (setq cnt-lin (1+ cnt-lin)))
          )

          ((= kind 'ANGULAR)
           (if (and p-mid ray-dir)
             (foreach s shapes
               (setq s-bb  (nth 2 s)
                     s-vid (nth 4 s)
               )
               (if (or (null co-vung) (equal d-vid s-vid))
                 (progn
                   (setq t-hit (gro--tia-cat-bb-p p-mid ray-dir s-bb))
                   (if (and t-hit (< t-hit min-t) (<= t-hit 250.0))
                     (setq min-t  t-hit
                           best-s s
                     )
                   )
                 )
               )
             )
           )
           (setq chac (if best-s T nil))
           (if (null best-s)
             (foreach s shapes
               (setq s-bb  (nth 2 s)
                     s-vid (nth 4 s)
               )
               (if (or (null co-vung) (equal d-vid s-vid))
                 (progn
                   (setq dist (gro--khoang-cach-bb dim-bb s-bb))
                   (if (and (< dist min-d) (<= dist 180.0))
                     (setq min-d  dist
                           best-s s
                     )
                   )
                 )
               )
             )
           )
           (if best-s (setq cnt-ang (1+ cnt-ang)))
          )

          ((= kind 'HOLE_RADIAL)
           (if p-tip
             (foreach s shapes
               (setq s-bb  (nth 2 s)
                     s-vid (nth 4 s)
               )
               (if (and (or (null co-vung) (equal d-vid s-vid))
                        (gro--pt-trong-bb-p p-tip s-bb 4.0)
                   )
                 (progn
                   (setq cd (* (- (caddr s-bb) (car s-bb)) (- (cadddr s-bb) (cadr s-bb))))
                   (if (< cd min-d)
                     (setq min-d  cd
                           best-s s
                     )
                   )
                 )
               )
             )
           )
           (if (null best-s)
             (progn
               (setq min-d 1e9)
               (foreach s shapes
                 (setq s-bb  (nth 2 s)
                       s-vid (nth 4 s)
                 )
                 (if (and (or (null co-vung) (equal d-vid s-vid))
                          (gro--bb-overlap-p dim-bb s-bb)
                     )
                   (progn
                     (setq cd (gro--dist-pt-bb (if p-tip p-tip d-center) s-bb))
                     (if (< cd min-d)
                       (setq min-d  cd
                             best-s s
                       )
                     )
                   )
                 )
               )
               (setq min-d 1e9)
             )
           )
           (setq chac (if best-s T nil))
           (if (null best-s)
             (foreach s shapes
               (setq s-bb  (nth 2 s)
                     s-vid (nth 4 s)
               )
               (if (or (null co-vung) (equal d-vid s-vid))
                 (progn
                   (setq dist (gro--khoang-cach-bb dim-bb s-bb))
                   (if (and (< dist min-d) (<= dist 150.0))
                     (setq min-d  dist
                           best-s s
                     )
                   )
                 )
               )
             )
           )
           (if best-s (setq cnt-hole (1+ cnt-hole)))
          )

          (T
           (foreach s shapes
             (setq s-bb  (nth 2 s)
                   s-vid (nth 4 s)
             )
             (if (or (null co-vung) (equal d-vid s-vid))
               (progn
                 (setq dist (gro--khoang-cach-bb dim-bb s-bb))
                 (if (and (< dist min-d) (<= dist 150.0))
                   (setq min-d  dist
                         best-s s
                   )
                 )
               )
             )
           )
           (if best-s (setq cnt-other (1+ cnt-other)))
          )
        )

        (if best-s
          (progn
            (setq sid      (nth 0 best-s)
                  cur-dims (cdr (assoc sid shape-dims-map))
            )
            (setq shape-dims-map
                  (cons (cons sid (cons (list dim-bb ents chac) cur-dims))
                        (vl-remove-if '(lambda (x) (= (car x) sid)) shape-dims-map)
                  )
            )
          )
        )
      )

      (gro--princ
        (strcat "\n[DIM NHAN HINH] Da gan "
                (itoa (length dim-units)) " cum Dim vao cac Hinh (Chieu tia Linear="
                (itoa cnt-lin) ", Chieu tia Goc=" (itoa cnt-ang)
                ", Va cham Bbox Phi/R=" (itoa cnt-hole)
                ", Khac=" (itoa cnt-other) ")."
        )
      )
    )
  )
  shape-dims-map
)

(defun gro--loc-theo-co (ds co / out x)
  (setq out nil)
  (foreach x ds
    (if (equal (car co) 1) (setq out (cons x out)))
    (setq co (cdr co))
  )
  (reverse out)
)

(defun gro--dong-khung-goi-cs (text-reps cum-khois-map assigned-primary bent-clusters shape-dims-map
                              / ds t-rep tid s-primary cl s-list dims s s-dims k-list)
  (if (null text-reps)
    nil
    (progn
      (setq ds nil)
      (foreach t-rep text-reps
        (setq tid       (nth 0 t-rep)
              s-primary (cdr (assoc tid assigned-primary))
        )
        (if (nth 5 t-rep)
          (setq cl     (vl-some '(lambda (c) (if (= (nth 0 c) tid) c nil)) bent-clusters)
                s-list (if cl (nth 1 cl) (if s-primary (list s-primary) nil))
          )
          (setq s-list (if s-primary (list s-primary) nil))
        )
        (setq dims nil)
        (foreach s s-list
          (setq s-dims (cdr (assoc (nth 0 s) shape-dims-map)))
          (if s-dims (setq dims (append s-dims dims)))
        )
        (setq k-list (if cum-khois-map (cdr (assoc tid cum-khois-map)) nil)
              ds     (cons (list tid (nth 2 t-rep)
                                 (mapcar '(lambda (x) (nth 2 x)) s-list)
                                 (mapcar '(lambda (d) (list (car d) (if (nth 2 d) T nil))) dims)
                                 (if k-list (apply 'append k-list) nil)
                                 (if k-list T nil))
                           ds)
        )
      )
      (gro--cs-goi "dongkhung" 'gro_net_dong_khung (list (reverse ds)) (length text-reps))
    )
  )
)

(defun gro--chan-doan-text-thieu-hinh (text-reps shapes assigned-primary vungs / tr s best-d d bb-gh cd s2 dd)
  (foreach tr text-reps
    (if (null (assoc (nth 0 tr) assigned-primary))
      (progn
        (setq bb-gh (gro--it-bbox (nth 1 tr)))
        (foreach cd (nth 4 tr) (setq bb-gh (gro--bb-gop-2 bb-gh (gro--it-bbox cd))))
        (gro--tt-in (strcat "\n[CHAN DOAN] Text #" (itoa (nth 0 tr)) " khong co hinh chinh: vung=" (vl-princ-to-string (nth 6 tr))
                            " bb=" (gro--mk-bb-str bb-gh) " pt=" (vl-princ-to-string (gro--it-pt (nth 1 tr)))))
        (setq best-d nil)
        (foreach s shapes
          (setq d (gro--khoang-cach-hinh-text (nth 2 s) bb-gh (gro--it-pt (nth 1 tr))))
          (setq best-d (cons (list d s) best-d))
        )
        (setq best-d (vl-sort best-d '(lambda (a b) (< (car a) (car b)))))
        (setq dd 0)
        (foreach s2 best-d
          (if (< dd 3)
            (gro--tt-in (strcat "\n    hinh #" (itoa (nth 0 (cadr s2))) " d=" (rtos (car s2) 2 1)
                                " vung=" (vl-princ-to-string (nth 4 (cadr s2)))
                                " bb=" (gro--mk-bb-str (nth 2 (cadr s2)))
                                " giao(no)=" (if (gro--bb-giao-nhau-p (gro--bbox-no-text bb-gh (gro--it-h (nth 1 tr)))
                                                                     (gro--bbox-no-hinh (nth 2 (cadr s2)) nil)) "co" "khong")
                                " dung=" (if (assoc (nth 0 (cadr s2)) (mapcar '(lambda (x) (cons (nth 0 (cdr x)) (car x))) assigned-primary)) "da co text khac" "chua dung")))
          )
          (setq dd (1+ dd))
        )
      )
    )
  )
)

(defun gro--tao-khung-dong-thuan (notes bang lay-cat max-dist khungs-pham-vi 
                                  cum-khois-map / text-reps it stt cand-items 
                                  bb-rep c-rep is-mage tr-vid co-vung shapes 
                                  ss-old-cb i-cb pairs s tr tr-bb tr-pt d 
                                  s-vid assigned-primary used-sids used-tids p 
                                  sid tid pending-shapes bent-clusters max-ray-dist 
                                  changed best-match b-shape target-cl target-tid 
                                  match-d new-khungs s-primary s-list cl 
                                  cbb-shapes bb-total k-list bb-k
                                  other-t o-bb o-k-list gap-x gap-y pad-x 
                                  pad-y x1 y1 x2 y2 bb-final poly-4 pl-kin n-hinh kind 
                                  o o-vid res-hg che-hc dim-units shape-dims-map dims-cua-tam 
                                  cbb-dims bb-geom s-dims dim-bbs dim-es bb-khoi-tid che-dk kq-dk i-dk r-dk ds-ab-dk
                                 )
  (if (or (null max-dist) (<= max-dist 0.0)) 
    (setq max-dist 800.0)
  )
  (setq ss-old-cb (ssget "X" '((8 . "CANH_BAO_CO_DON"))))
  (if ss-old-cb 
    (progn 
      (setq i-cb 0)
      (while (< i-cb (sslength ss-old-cb)) 
        (entdel (ssname ss-old-cb i-cb))
        (setq i-cb (1+ i-cb))
      )
    )
  )
  (setq co-vung (and khungs-pham-vi 
                     (listp khungs-pham-vi) 
                     (> (length khungs-pham-vi) 0) 
                     (listp (car (car khungs-pham-vi)))
                )
  )
  (if co-vung 
    (gro--princ 
      (strcat "\n[GRO VUNG] Che do danh so theo Vung DANG BAT (" 
              (itoa (length khungs-pham-vi))
              " vung). Cac doi tuong chi tinh toan noi bo cung vung; ngoai vung -> hinh co don."
      )
    )
  )
  (setq text-reps nil)
  (foreach it notes 
    (setq stt        (gro--it-stt it)
          cand-items (gro--sl-cua stt bang)
          bb-rep     (gro--it-bbox it)
          is-mage    (gro--it-la-tam-be-p it cand-items)
    )
    (foreach cd cand-items 
      (setq bb-rep (gro--bb-gop-2 bb-rep (gro--it-bbox cd)))
    )
    (foreach cd (gro--gc-cua stt)
      (if (and (gro--it-ename cd) (entget (gro--it-ename cd)))
        (setq bb-rep (gro--bb-gop-2 bb-rep (gro--bbox (gro--it-ename cd))))
      )
    )
    (setq c-rep (list (/ (+ (car bb-rep) (caddr bb-rep)) 2.0) 
                      (/ (+ (cadr bb-rep) (cadddr bb-rep)) 2.0)
                )
    )
    (setq tr-vid (if co-vung 
                   (gro--vung-cua (gro--it-pt it) bb-rep khungs-pham-vi)
                   nil
                 )
    )
    (setq text-reps (cons (list stt it bb-rep c-rep cand-items is-mage tr-vid) text-reps))
  )
  (setq text-reps (reverse text-reps))

  (gro--moc "khung: quet hinh")
  (setq shapes (gro--quet-hinh lay-cat khungs-pham-vi notes))
  (if (null shapes) 
    (progn 
      (gro--princ "\n[GRO] Khong tim thay bat ky net ve chi tiet nao de tao khung.")
      nil
    )
    (progn 
      (setq shapes 
            (mapcar 
              '(lambda (s) 
                 (append s 
                         (list 
                           (if co-vung 
                             (gro--vung-cua (nth 3 s) (nth 2 s) khungs-pham-vi)
                             nil
                           )
                         )
                 )
               )
              shapes
            )
      )

      (gro--moc "khung: ghep hinh chinh")
      (setq assigned-primary (gro--ghep-hinh-chinh shapes 
                                                   (mapcar '(lambda (tr / bb-gh cd)
                                                              (setq bb-gh (gro--it-bbox (nth 1 tr)))
                                                              (foreach cd (nth 4 tr) (setq bb-gh (gro--bb-gop-2 bb-gh (gro--it-bbox cd))))
                                                              (list (nth 0 tr) 
                                                                    bb-gh 
                                                                    (gro--it-pt (nth 1 tr)) 
                                                                    (nth 6 tr) 
                                                                    (gro--it-h (nth 1 tr))
                                                              )
                                                            ) 
                                                           text-reps
                                                   ) 
                                                   co-vung 
                                                   khungs-pham-vi 
                                                   max-dist
                             )
      )
      (gro--chan-doan-text-thieu-hinh text-reps shapes assigned-primary khungs-pham-vi)
      (gro--moc "khung: tach tam gop text thieu")
      (setq assigned-primary (gro--tach-tam-gop-cho-text-thieu text-reps assigned-primary shapes co-vung lay-cat))
      (setq used-sids (mapcar '(lambda (x) (nth 0 (cdr x))) assigned-primary)
            used-tids (mapcar 'car assigned-primary)
      )

      (setq pending-shapes (vl-remove-if 
                             '(lambda (s) (member (nth 0 s) used-sids))
                             shapes
                           )
      )

      (setq bent-clusters nil)
      (foreach tr text-reps 
        (setq tid     (nth 0 tr)
              is-mage (nth 5 tr)
              s-prim  (cdr (assoc tid assigned-primary))
        )
        (if (and is-mage s-prim) 
          (setq bent-clusters 
                (cons (list tid (list s-prim) (nth 2 s-prim) (nth 4 s-prim)) bent-clusters)
          )
        )
      )

      (setq max-ray-dist (min 400.0 (if (and max-dist (> max-dist 0.0)) max-dist 400.0)))

      (gro--moc "khung: ghep hinh chieu")
      (setq che-hc (if (vl-symbol-value 'gro_net_cong_tac)
                     (vl-catch-all-apply 'gro_net_cong_tac (list "ghephc"))
                     "lisp"
                   )
      )
      (if (not (member che-hc '("ab" "cs"))) (setq che-hc "lisp"))
      (if (= che-hc "cs")
        (if (and pending-shapes bent-clusters)
          (setq res-hg         (gro--ap-ghep-hc
                                 (cadr (gro--cs-goi "ghephc" 'gro_net_ghep_hc
                                         (gro--ghep-hc-tham-so pending-shapes bent-clusters shapes max-ray-dist co-vung khungs-pham-vi)
                                         2))
                                 pending-shapes bent-clusters)
                pending-shapes (nth 0 res-hg)
                bent-clusters  (nth 1 res-hg)
          )
        )
        (progn
          (if (= che-hc "ab")
            (vl-catch-all-apply 'gro_net_ghep_hc
              (cons "ab" (gro--ghep-hc-tham-so pending-shapes bent-clusters shapes max-ray-dist co-vung khungs-pham-vi)))
          )
          (setq res-hg (gro--ghep-hinh-chieu-hungarian pending-shapes bent-clusters shapes max-ray-dist co-vung khungs-pham-vi))
          (setq pending-shapes (nth 0 res-hg)
                bent-clusters  (nth 1 res-hg)
          )

          (if (and pending-shapes bent-clusters)
            (setq res-hg         (gro--ghep-hinh-chieu-phu pending-shapes bent-clusters shapes max-ray-dist co-vung)
                  pending-shapes (nth 0 res-hg)
                  bent-clusters  (nth 1 res-hg)
            )
          )
          (if (= che-hc "ab")
            (vl-catch-all-apply 'gro_net_ab (cons "ghephc" (gro--ghep-hc-ban-ghi bent-clusters)))
          )
        )
      )

      (gro--princ 
        (strcat "\n=======================================================" 
                "\n[PHAN TACH HINH CHIEU & TAM DON] Ket qua phan tich:"
                "\n- Tong so hinh ve tim thay: "
                (itoa (length shapes))
                "\n- Tong so khoi Text thong tin: "
                (itoa (length text-reps))
                "\n- So hinh chinh da ghep vao Text: "
                (itoa (length assigned-primary))
        )
      )

      (gro--moc "khung: canh bao co don")
      (if (and pending-shapes (> (length pending-shapes) 0)) 
        (progn 
          (gro--princ 
            (strcat "\n*** CANH BAO: Phat hien " 
                    (itoa (length pending-shapes))
                    " HINH CO DON (khong thuoc bat ky text hay tam be nao)!"
            )
          )
          (setq pending-shapes 
                (mapcar 
                  '(lambda (o / o-bb o-vid pl-cb) 
                     (setq o-bb  (nth 2 o) 
                           o-vid (nth 4 o)
                     )
                     (gro--princ 
                       (strcat "\n    -> Hinh co don #" 
                               (itoa (nth 0 o)) 
                               " tai toa do (X=" 
                               (rtos (car (nth 3 o)) 2 1) 
                               ", Y=" 
                               (rtos (cadr (nth 3 o)) 2 1) 
                               ")" 
                               (if co-vung 
                                 (if o-vid 
                                   (strcat " [Vung #" (itoa (1+ o-vid)) "]") 
                                   " [NAM NGOAI TAT CA CAC VUNG]"
                                 ) 
                                 ""
                               )
                       )
                     )
                     (setq pl-cb (gro--ve-khung-rect o-bb "CANH_BAO_CO_DON" 1))
                     (list (nth 0 o) (nth 1 o) o-bb (nth 3 o) o-vid pl-cb)
                   )
                  pending-shapes
                )
          )
          (gro--princ "\n    (Da ve khung chu nhat mau DO tren layer \"CANH_BAO_CO_DON\")")
        )
        (gro--princ "\n- Khong co hinh co don nao (100% hinh ve deu co text hoac da ghep vao tam be).")
      )

      (setq new-khungs nil)
      (gro--moc "khung: thu thap dim")
      (setq dim-units (gro--thu-thap-dim-units shapes khungs-pham-vi co-vung notes cum-khois-map))
      (gro--moc "khung: gan dim cho hinh")
      (setq shape-dims-map (gro--gan-dim-cho-hinh dim-units shapes khungs-pham-vi co-vung))

      (gro--moc "khung: dong khung + ve Khung_IN")
      (setq i-dk 0)
      (setq kq-dk (gro--dong-khung-goi-cs text-reps cum-khois-map assigned-primary bent-clusters shape-dims-map))
      (foreach t-rep text-reps
        (setq tid       (nth 0 t-rep)
              it-note   (nth 1 t-rep)
              t-bb      (nth 2 t-rep)
              is-mage   (nth 5 t-rep)
              s-primary (cdr (assoc tid assigned-primary))
        )
        (if is-mage 
          (progn 
            (setq cl (vl-some '(lambda (c) (if (= (nth 0 c) tid) c nil)) bent-clusters))
            (setq s-list (if cl (nth 1 cl) (if s-primary (list s-primary) nil)))
          )
          (setq s-list (if s-primary (list s-primary) nil))
        )
        (setq dims-cua-tam nil)
        (if s-list
          (foreach s s-list
            (setq s-dims (cdr (assoc (nth 0 s) shape-dims-map)))
            (if s-dims
              (setq dims-cua-tam (append s-dims dims-cua-tam))
            )
          )
        )
        (setq r-dk         (nth i-dk kq-dk)
                dims-cua-tam (gro--loc-theo-co dims-cua-tam (nth 2 r-dk))
                dim-es       (if dims-cua-tam (apply 'append (mapcar 'cadr dims-cua-tam)) nil)
                bb-final     (nth 0 r-dk)
                x1           (nth 0 bb-final)
                y1           (nth 1 bb-final)
                x2           (nth 2 bb-final)
                y2           (nth 3 bb-final)
                poly-4       (list (list x1 y1) (list x2 y1) (list x2 y2) (list x1 y2))
          )
        (setq pl-kin     (nth 1 r-dk)
              n-hinh     (length s-list)
              kind       (if is-mage 
                           (strcat "Tam co gia cong (" (itoa n-hinh) " hinh)")
                           "Tam don (1 hinh)"
                         )
              new-khungs (cons (list poly-4 bb-final tid pl-kin kind s-list dim-es) new-khungs)
        )
        (setq i-dk (1+ i-dk))
        (gro--princ 
          (strcat "\n  [Khung " 
                  (itoa (length new-khungs))
                  "] "
                  kind
                  " -> Text #"
                  (itoa tid)
          )
        )
      )
      (setq new-khungs (reverse new-khungs))
      (gro--princ 
        (strcat "\nDa tao thanh cong " 
                (itoa (length new-khungs))
                " khung chu nhat tren layer \"" (gro--layer-khung-tam) "\"."
        )
      )
      (gro--princ "\n=======================================================")
      (vl-catch-all-apply 
        (function 
          (lambda () 
            (vla-regen (vla-get-activedocument (vlax-get-acad-object)) 1)
          )
        )
       nil)
      (list new-khungs pending-shapes)
    )
  )
)

(defun c:grokhung (/ gro--ds-cat *error* ss notes cands hmax i e codes h pt ebb ghep bang kq 
                   old-cmd kq-dx
                  ) 
  (defun *error* (m) 
    (if old-cmd (setvar "CMDECHO" old-cmd))
    (if (and m (not (wcmatch (strcase m) "*BREAK,*CANCEL*,*EXIT*"))) 
      (gro--princ (strcat "\nLoi grokhung: " m))
    )
    (princ)
  )
  (setq old-cmd (getvar "CMDECHO"))
  (setvar "CMDECHO" 0)
  (setq gro--loi-khong-kakou nil
        gro--hinh-loi-khung  nil
  )
  (setq ss-old-ckc (ssget "X" '((8 . "CANH_BAO_KHUNG_CAT"))))
  (if ss-old-ckc 
    (progn 
      (setq i-ckc 0)
      (while (< i-ckc (sslength ss-old-ckc)) 
        (entdel (ssname ss-old-ckc i-ckc))
        (setq i-ckc (1+ i-ckc))
      )
    )
  )
  (gro--princ "\n[GROKHUNG] Chon cac text ghi chu (hoac bam ENTER de quet toan bo ban ve): ")
  (setq ss (ssget '((-4 . "<OR") (0 . "TEXT") (0 . "MTEXT") (-4 . "OR>"))))
  (if (null ss) 
    (setq ss (ssget "X" '((-4 . "<OR") (0 . "TEXT") (0 . "MTEXT") (-4 . "OR>"))))
  )
  (if (null ss) 
    (progn (gro--princ "\nKhong tim thay text ghi chu nao.") (exit))
  )
  (setq notes nil
        cands nil
        hmax  0.0
        i     0
  )
  (while (< i (sslength ss)) 
    (setq e     (ssname ss i)
          codes (bg--ent-codes e)
          h     (cdr (assoc 40 (entget e)))
          pt    (cdr (assoc 10 (entget e)))
          ebb   (gro--bbox e)
          i     (1+ i)
    )
    (if (and codes ebb (not (gro--layer-dau-ra-p e))) 
      (cond 
        ((gro--tim-day (bg--so-ascii codes))
         (setq notes (cons (list (1+ (length notes)) pt h codes ebb e) notes))
         (if (> h hmax) (setq hmax h))
        )
        ((gro--tim-sl (bg--so-ascii codes))
         (setq cands (cons (list (1+ (length cands)) pt h codes ebb e) cands))
         (if (> h hmax) (setq hmax h))
        )
      )
    )
  )
  (setq notes (reverse notes)
        cands (reverse cands)
  )
  (if (null notes) 
    (progn (gro--princ "\nKhong tim thay ghi chu nao co mau \"t=\".") (exit))
  )
  (setq ghep (gro--ghep-sl notes cands hmax nil)
        bang (nth 0 ghep)
  )
  (setq ghep  (gro--gop-cap-dong-doi-xung notes bang nil)
        notes (nth 0 ghep)
        bang  (nth 1 ghep)
  )
  (setq gro--loi-trung-sl (gro--kiem-tra-trung-loai-sl notes bang))
  (if gro--loi-trung-sl (gro--bao-canh-bao-trung-sl gro--loi-trung-sl))
  (setq kq-dx (gro--xu-ly-cap-doi-xung-thieu-hinh notes bang "0-KAKOU" nil 800.0)
        notes (nth 0 kq-dx)
        bang  (nth 1 kq-dx)
  )
  (setq kq (gro--tao-khung-dong-thuan notes bang "0-KAKOU" 800.0 nil nil))
  (if (and kq (car kq) kq-dx (nth 2 kq-dx))
    (setq kq-dx (list (nth 0 kq-dx)
                      (nth 1 kq-dx)
                      (vl-remove-if 
                        '(lambda (it) 
                           (vl-some '(lambda (k) (= (nth 2 k) (gro--it-stt it))) (car kq))
                         )
                        (nth 2 kq-dx)
                      )
                )
    )
  )
  (if (and kq-dx (nth 2 kq-dx))
    (gro--alert (strcat "CANH BAO: Co " (itoa (length (nth 2 kq-dx)))
                   " ghi chu KHONG TIM THAY HINH VE CAT GIA CONG!\n"
                   "Xem dong lenh de biet chi tiet toa do."
           )
    )
  )
  (gro--bao-loi-hinh-cat)
  (setvar "CMDECHO" old-cmd)
  (princ)
)
(defun c:grotam () (c:grokhung))


(defun gro--pad-str (str len / s) 
  (setq s (if str (vl-princ-to-string str) ""))
  (while (< (strlen s) len) (setq s (strcat s " ")))
  (if (> (strlen s) len) (substr s 1 len) s)
)

(defun gro--fmt-tam-item (idx it / is-tam bg-s t-s q-s m-s kd-s stt-s bg-raw q-raw) 
  (setq is-tam (eq (car it) 'TAM)
        stt-s  (gro--pad-str (itoa idx) 4)
  )
  (if is-tam 
    (progn
      (setq bg-raw (nth 1 it)
            q-raw  (nth 3 it)
      )
      (setq bg-s (cond
                   ((listp bg-raw)
                    (gro--pad-str (strcat "No." (vl-string-trim "()" (vl-prin1-to-string bg-raw))) 12)
                   )
                   ((numberp bg-raw)
                    (gro--pad-str (strcat "No. " (if (< bg-raw 10) "0" "") (itoa bg-raw)) 10)
                   )
                   (T (gro--pad-str (vl-princ-to-string bg-raw) 10))
                 )
            t-s  (gro--pad-str (strcat "t=" (if (nth 2 it) (vl-princ-to-string (nth 2 it)) "-")) 9)
            q-s  (gro--pad-str (strcat "SL:" (if q-raw (vl-princ-to-string q-raw) "-")) 8)
            m-s  (gro--pad-str (if (nth 4 it) (vl-princ-to-string (nth 4 it)) "-") 9)
            kd-s (if (nth 5 it) (vl-princ-to-string (nth 5 it)) "")
      )
    )
    (setq bg-s (gro--pad-str (if (nth 1 it) (nth 1 it) "[!] CO DON") 10)
          t-s  (gro--pad-str "t=---" 9)
          q-s  (gro--pad-str "SL:-" 8)
          m-s  (gro--pad-str "---" 9)
          kd-s (if (nth 5 it) (nth 5 it) "[!] Hinh co don")
    )
  )
  (strcat stt-s "| " bg-s "| " t-s "| " q-s "| " m-s "| " kd-s)
)

(defun gro--dist-pt-to-bbox (pt bb / x y x1 y1 x2 y2 dx dy)
  (setq x (car pt) y (cadr pt)
        x1 (nth 0 bb) y1 (nth 1 bb)
        x2 (nth 2 bb) y2 (nth 3 bb)
        dx (cond ((< x x1) (- x1 x)) ((> x x2) (- x x2)) (T 0.0))
        dy (cond ((< y y1) (- y1 y)) ((> y y2) (- y y2)) (T 0.0))
  )
  (sqrt (+ (* dx dx) (* dy dy)))
)

(defun gro--ds-ct-chia-net (ss ds-ct / kq)
  (if (null ds-ct)
    ds-ct
    (progn
      (setq kq (gro--cs-goi "dsct" 'gro_net_ds_chi_tiet
                 (list ss (mapcar '(lambda (x) (list (nth 11 x) (nth 12 x) (nth 13 x) (nth 8 x))) ds-ct))
                 2))
      (if (/= (length (cadr kq)) (length ds-ct))
        (gro--cs-dung "dsct" "so tam C# tra khac so tam lisp")
      )
      (mapcar '(lambda (x p9)
                 (list (nth 0 x) (nth 1 x) (nth 2 x) (nth 3 x) (nth 4 x)
                       (nth 5 x) (nth 6 x) (nth 7 x) p9
                       (nth 9 x) (nth 10 x) (nth 11 x) (nth 12 x) (nth 13 x)))
              ds-ct (cadr kq))
    )
  )
)

(defun gro--tao-danh-sach-chi-tiet (notes bang raw-tam-list new-khungs cum-khois-map xep-cum
                                   / ss-cd cd-items ss-kakou-keg kakou-keg-items i e ed lay ed-x
                                   bb-e pt-e ins-pt n tid tams-cua-tid k-item pl-kin bb-final
                                   s-list dim-es xc-info pt1 pt2 pt3 pt4 pt5 pt6 pt7 pt8 pt9 pt10 pt11
                                   kakou-es bb-cut ds-ct ki e-k bb-k pt-k cands-tid min-d d-cand
                                   best-c bb-c bb-f cdi pt-cd-cen e-cd cand)
  (setq cd-items nil)
  (setq ss-cd (if (and (boundp 'gro--xln-danh-sach-chua-doi) gro--xln-danh-sach-chua-doi)
                (apply 'append (mapcar 'cadr gro--xln-danh-sach-chua-doi))
                nil
              )
  )
  (if ss-cd
    (foreach e ss-cd
      (setq bb-cd (gro--bbox e))
      (if bb-cd
        (setq cd-items (cons (list e bb-cd (list (/ (+ (car bb-cd) (caddr bb-cd)) 2.0)
                                                  (/ (+ (cadr bb-cd) (cadddr bb-cd)) 2.0)))
                             cd-items))
      )
    )
  )

  (setq kakou-keg-items nil)
  (setq ss-kakou-keg
        (ssget "X"
               '((-4 . "<OR")
                   (8 . "0-KAKOU")
                   (8 . "3-KEGAKI")
                   (8 . "TAPU_TMT")
                 (-4 . "OR>")
                 (-4 . "<OR")
                   (0 . "LINE")
                   (0 . "CIRCLE")
                   (0 . "ARC")
                   (0 . "ELLIPSE")
                   (0 . "SPLINE")
                   (0 . "LWPOLYLINE")
                   (0 . "POLYLINE")
                   (0 . "INSERT")
                   (0 . "SOLID")
                   (0 . "TRACE")
                   (0 . "HATCH")
                   (0 . "REGION")
                   (0 . "3DFACE")
                 (-4 . "OR>")
                 (-4 . "<NOT") (67 . 1) (-4 . "NOT>")
                )
        )
  )

  (setq ds-ct nil)
  (foreach n notes
    (setq tid          (gro--it-stt n)
          tams-cua-tid (vl-remove-if-not '(lambda (x) (= (nth 4 x) tid)) (reverse raw-tam-list))
          k-item       (if new-khungs (vl-some '(lambda (k) (if (= (nth 2 k) tid) k nil)) new-khungs) nil)
          pl-kin       (if k-item (nth 3 k-item) nil)
          bb-final     (if k-item (nth 1 k-item) nil)
          s-list       (if k-item (nth 5 k-item) nil)
          dim-es       (if (and k-item (> (length k-item) 6)) (nth 6 k-item) nil)
          xc-info      (if xep-cum (assoc tid xep-cum) nil)
    )
    (setq pt1 (if (> (length tams-cua-tid) 1)
                (mapcar 'car tams-cua-tid)
                (if tams-cua-tid (nth 0 (car tams-cua-tid)) tid)
              )
    )
    (setq pt2 (if (> (length tams-cua-tid) 1)
                (mapcar '(lambda (x) (nth 2 x)) tams-cua-tid)
                (if tams-cua-tid (nth 2 (car tams-cua-tid)) "")
              )
    )
    (setq pt3 (if tams-cua-tid (nth 3 (car tams-cua-tid)) ""))
    (setq pt4 (if tams-cua-tid (nth 1 (car tams-cua-tid)) ""))
    (setq pt5 (if xc-info (nth 2 xc-info) ""))
    (setq pt6 (cons (gro--it-ename n) (append (mapcar 'gro--it-ename (gro--sl-cua tid bang))
                                              (mapcar 'gro--it-ename (gro--gc-cua tid))
                                      )))
    (setq pt7 pl-kin)
    (setq pt8 (apply 'append (mapcar '(lambda (x) (nth 6 x)) tams-cua-tid)))
    (setq kakou-es (if s-list (apply 'append (mapcar 'cadr s-list)) nil)
          bb-cut   (if s-list (gro--bbox-gop (mapcar '(lambda (x) (nth 2 x)) s-list)) nil)
    )
    (if (null bb-cut) (setq bb-cut bb-final))
    (setq pt9 kakou-es)
    (setq pt10 nil)
    (setq pt11 (if dim-es (gro--remove-duplicates dim-es) nil))

    (setq ds-ct (cons (list pt1 pt2 pt3 pt4 pt5 pt6 pt7 pt8 pt9 pt10 pt11 tid bb-final bb-cut) ds-ct))
  )
  (setq ds-ct (reverse ds-ct))

  (setq ds-ct (gro--ds-ct-chia-net ss-kakou-keg ds-ct))

  (if (and cd-items ds-ct)
    (progn
      (foreach cdi cd-items
        (setq pt-cd-cen (nth 2 cdi)
              e-cd      (nth 0 cdi)
              cands-tid nil
        )
        (foreach ct ds-ct
          (setq bb-f (nth 12 ct))
          (if (and bb-f (gro--pt-trong-bb-p pt-cd-cen bb-f 2.0)
                   (gro--bb-chua-p (list (- (nth 0 bb-f) 5.0) (- (nth 1 bb-f) 5.0)
                                         (+ (nth 2 bb-f) 5.0) (+ (nth 3 bb-f) 5.0))
                                   (nth 1 cdi)))
            (setq cands-tid (cons ct cands-tid))
          )
        )
        (setq best-c nil)
        (cond
          ((= (length cands-tid) 1)
           (setq best-c (car cands-tid))
          )
          ((> (length cands-tid) 1)
           (setq min-d 1e9)
           (foreach cand cands-tid
             (setq bb-c (nth 13 cand))
             (if bb-c
               (progn
                 (setq d-cand (if (gro--pt-trong-bb-p pt-cd-cen bb-c 2.0)
                                0.0
                                (gro--dist-pt-to-bbox pt-cd-cen bb-c)
                              )
                 )
                 (if (< d-cand min-d)
                   (setq min-d d-cand
                         best-c cand
                   )
                 )
               )
             )
           )
          )
        )
        (if best-c
          (setq ds-ct
                (mapcar
                  '(lambda (x)
                     (if (equal (nth 11 x) (nth 11 best-c))
                       (list (nth 0 x) (nth 1 x) (nth 2 x) (nth 3 x) (nth 4 x)
                             (nth 5 x) (nth 6 x) (nth 7 x) (nth 8 x)
                             (cons e-cd (nth 9 x))
                             (nth 10 x) (nth 11 x) (nth 12 x) (nth 13 x)
                       )
                       x
                     )
                   )
                  ds-ct
                )
          )
        )
      )
      (setq ds-ct
            (mapcar
              '(lambda (x)
                 (list (nth 0 x) (nth 1 x) (nth 2 x) (nth 3 x) (nth 4 x)
                       (nth 5 x) (nth 6 x) (nth 7 x) (nth 8 x)
                       (gro--remove-duplicates (nth 9 x))
                       (nth 10 x) (nth 11 x) (nth 12 x) (nth 13 x)
                 )
               )
              ds-ct
            )
      )
    )
  )
  ds-ct
)

(defun gro--tong-hop-ds-tam (raw-tams new-khungs pending-shapes / ds it tid k-info 
                              bb pl-e kd khoi o o-id o-bb o-vid pl-cb o-prims ct) 
  (setq ds nil)
  (foreach it raw-tams 
    (setq tid    (nth 4 it)
          khoi   (nth 6 it)
          ct     (if (and (boundp 'gro--danh-sach-chi-tiet) gro--danh-sach-chi-tiet)
                   (cond
                     ((vl-some '(lambda (c) (if (and (= (nth 11 c) tid) (gro--ct-co-bango-p c (nth 0 it))) c nil))
                               gro--danh-sach-chi-tiet))
                     (T (vl-some '(lambda (c) (if (= (nth 11 c) tid) c nil)) gro--danh-sach-chi-tiet))
                   )
                   nil
                 )
          k-info (if new-khungs 
                   (vl-some '(lambda (k) (if (= (nth 2 k) tid) k nil)) new-khungs)
                   nil
                 )
    )
    (cond
      (ct
       (setq bb   (nth 12 ct)
             pl-e (nth 6 ct)
             khoi (nth 8 ct)
             kd   (cond
                    ((and (nth 4 ct) (/= (nth 4 ct) ""))
                     (strcat "Gia cong: " (nth 4 ct))
                    )
                    (T (if (nth 5 it) "Tam co gia cong" "Tam don (1 hinh)"))
                  )
       )
      )
      (k-info 
       (setq bb   (nth 1 k-info)
             pl-e (nth 3 k-info)
             kd   (nth 4 k-info)
       )
      )
      (T
       (setq bb   (if khoi (gro--bbox-gop (mapcar 'gro--bbox khoi)) nil)
             pl-e nil
             kd   (if (nth 5 it) "Tam co gia cong" "Tam don (1 hinh)")
       )
      )
    )
    (setq ds (cons (list 'TAM (nth 0 it) (nth 1 it) (nth 2 it) (nth 3 it) kd bb pl-e khoi tid) ds))
  )
  (setq ds (reverse ds))
  (setq ds (vl-sort ds '(lambda (a b) (< (nth 1 a) (nth 1 b)))))
  (if pending-shapes 
    (foreach o pending-shapes 
      (setq o-id    (nth 0 o)
            o-prims (nth 1 o)
            o-bb    (nth 2 o)
            o-vid   (nth 4 o)
            pl-cb   (nth 5 o)
            kd      (strcat "[!] Hinh co don" 
                            (if o-vid 
                              (strcat " [Vung #" (itoa (1+ o-vid)) "]") 
                              " [Ngoai vung]"
                            )
                    )
      )
      (setq ds (cons (list 'CO_DON 
                           (strcat "[!] CD " (itoa o-id)) 
                           "---" 
                           "-" 
                           "---" 
                           kd 
                           o-bb 
                           pl-cb 
                           o-prims 
                           nil
                     )
                     ds
               )
      )
    )
  )
  (reverse ds)
)

(defun gro--quet-lai-ds-tam (/ ss-kin ss-cbd i j e bb txts ent str bg-val t-val 
                              q-val m-val ds o-id pl-bb) 
  (setq ds nil)
  (setq ss-kin (ssget "X" (list '(0 . "LWPOLYLINE") (cons 8 (gro--layer-khung-tam)))))
  (if ss-kin 
    (progn 
      (setq i 0)
      (while (< i (sslength ss-kin)) 
        (setq e  (ssname ss-kin i)
              bb (gro--bbox e)
              i  (1+ i)
        )
        (if bb 
          (progn 
            (setq txts   (ssget "C" 
                                (list (car bb) (cadr bb)) 
                                (list (caddr bb) (cadddr bb)) 
                                '((-4 . "<OR") (0 . "TEXT") (0 . "MTEXT") (-4 . "OR>"))
                         )
                  bg-val 0
                  t-val  ""
                  q-val  ""
                  m-val  ""
            )
            (if txts 
              (progn 
                (setq j 0)
                (while (< j (sslength txts)) 
                  (setq ent (ssname txts j)
                        j   (1+ j)
                        str (cdr (assoc 1 (entget ent)))
                  )
                  (if (and str (= (cdr (assoc 8 (entget ent))) "0")) 
                    (if (and (distof str 2) (> (atoi str) 0) (= bg-val 0)) 
                      (setq bg-val (atoi str))
                    )
                  )
                  (if (and str (= (cdr (assoc 8 (entget ent))) "2-F-NAME")) 
                    (progn 
                      (if (wcmatch (strcase str) "T=*") 
                        (setq t-val (substr str 3))
                      )
                      (if (wcmatch (strcase str) "Q=*") 
                        (setq q-val (substr str 3))
                      )
                      (if (wcmatch (strcase str) "M=*") 
                        (setq m-val (substr str 3))
                      )
                    )
                  )
                )
              )
            )
            (if (> bg-val 0) 
              (setq ds (cons (list 'TAM 
                                   bg-val 
                                   t-val 
                                   q-val 
                                   m-val 
                                   (gro--layer-khung-tam)
                                   bb  
                                   e 
                                   nil 
                                   nil
                             )
                             ds
                       )
              )
            )
          )
        )
      )
    )
  )
  (setq ss-cbd (ssget "X" '((0 . "LWPOLYLINE") (8 . "CANH_BAO_CO_DON"))))
  (if ss-cbd 
    (progn 
      (setq i 0 o-id 1)
      (while (< i (sslength ss-cbd)) 
        (setq e     (ssname ss-cbd i)
              pl-bb (gro--bbox e)
              i     (1+ i)
        )
        (if pl-bb 
          (progn 
            (setq ds (cons (list 'CO_DON 
                                 (strcat "[!] CD " (itoa o-id)) 
                                 "---" 
                                 "-" 
                                 "---" 
                                 "[!] Hinh co don" 
                                 pl-bb 
                                 e 
                                 nil 
                                 nil
                           )
                           ds
                     )
                  o-id (1+ o-id)
            )
          )
        )
      )
    )
  )
  (if ds 
    (vl-sort ds 
             '(lambda (a b) 
                (if (and (eq (car a) 'TAM) (eq (car b) 'TAM)) 
                  (< (nth 1 a) (nth 1 b))
                  (if (eq (car a) 'TAM) T nil)
                )
              )
    )
    nil
  )
)

(defun gro--hien-dialog-ds-tam (ds / dcl dch act cur-sel str-list idx s cur-item 
                                     bb ss-item old-cmd) 
  (if (or (null ds) (= (length ds) 0)) 
    (setq ds (gro--quet-lai-ds-tam))
  )
  (if (or (null ds) (= (length ds) 0)) 
    (progn 
      (gro--alert "Chua co danh sach tam nao tren ban ve.\n(Hay chay lenh GRO truoc de tu dong nhan dien cac tam gia cong).")
      nil
    )
    (progn 
      (setq gro--danh-sach-tam ds
            str-list           nil
            idx                1
      )
      (foreach it ds 
        (setq str-list (cons (gro--fmt-tam-item idx it) str-list)
              idx      (1+ idx)
        )
      )
      (setq str-list (reverse str-list)
            cur-sel  0
            act      2
            dcl      (gro--dcl-path)
      )
      (gro--write-dcl dcl)
      (while (= act 2) 
        (setq dch (load_dialog dcl))
        (if (and (> dch 0) (new_dialog "gro_ds_dlg" dch)) 
          (progn 
            (set_tile "ds_tieude" 
                      (strcat "Danh sach gom " 
                              (itoa (length ds)) 
                              " doi tuong (Tam gia cong & Hinh co don):"
                      )
            )
            (start_list "ds_list" 3)
            (foreach s str-list (add_list s))
            (end_list)
            (set_tile "ds_list" (itoa cur-sel))
            (action_tile "ds_list" 
                         "(setq cur-sel (atoi $value)) (if (= $reason 4) (done_dialog 2))"
            )
            (action_tile "btn_zoom" "(done_dialog 2)")
            (action_tile "btn_select" "(done_dialog 3)")
            (action_tile "btn_close" "(done_dialog 0)")
            (action_tile "cancel" "(done_dialog 0)")
            (setq act (start_dialog))
            (unload_dialog dch)
            (if (or (= act 2) (= act 3)) 
              (if (and cur-sel (>= cur-sel 0) (< cur-sel (length ds))) 
                (progn 
                  (setq cur-item (nth cur-sel ds)
                        bb       (nth 6 cur-item)
                  )
                  (if bb (gro--zoom-vung bb))
                  (setq ss-item (ssadd))
                  (if (and (nth 7 cur-item) (entget (nth 7 cur-item))) 
                    (ssadd (nth 7 cur-item) ss-item)
                  )
                  (if (nth 8 cur-item) 
                    (foreach e (nth 8 cur-item) 
                      (if (and e (entget e)) (ssadd e ss-item))
                    )
                  )
                  (if (> (sslength ss-item) 0) 
                    (sssetfirst ss-item ss-item)
                  )
                  (gro--princ (strcat "\n[DST] Da ZOOM & CHON: " 
                                 (vl-princ-to-string (nth 1 cur-item)) 
                                 " | " 
                                 (vl-princ-to-string (nth 5 cur-item))
                         )
                  )
                )
              )
            )
          )
          (progn 
            (if (> dch 0) (unload_dialog dch))
            (gro--princ (strcat "\n[DST] Khong the nap hop thoai DCL tu file: " dcl))
            (setq act 0)
          )
        )
      )
      T
    )
  )
)

(defun c:dst () 
  (cond 
    ((vl-symbol-value 'gro_net_dst)
     (gro_net_dst)
    )
    (T
     (if (and (boundp 'gro--danh-sach-tam) gro--danh-sach-tam) 
       (gro--hien-dialog-ds-tam gro--danh-sach-tam)
       (gro--hien-dialog-ds-tam nil)
     )
    )
  )
  (princ)
)

(defun c:grods () (c:dst))
(defun c:ds () (c:dst))

(defun c:fixfd () 
  (setvar "FILEDIA" 1)
  (setvar "CMDECHO" 1)
  (gro--princ "\n[FIXFD] Da dat lai FILEDIA = 1 va CMDECHO = 1 thanh cong!")
  (princ)
)

(defun gro--la-zwcad-p ( / prod verstr )
  (setq prod   (getvar "PRODUCT")
        verstr (ver)
  )
  (or
    (and prod (wcmatch (strcase prod) "*ZWCAD*"))
    (and verstr (wcmatch (strcase verstr) "*ZWCAD*,*ZWSOFT*"))
  )
)

(defun gro--thu-muc-module ( / f )
  (cond
    ((and *gro-module-dir* (vl-file-directory-p *gro-module-dir*)) *gro-module-dir*)
    ((and *ohta-root-dir* (vl-file-directory-p (strcat *ohta-root-dir* "\\03_Guro")))
      (strcat *ohta-root-dir* "\\03_Guro")
    )
    ((setq f (findfile "guro_gro.lsp"))
      (vl-filename-directory (vl-filename-directory f))
    )
  )
)

(defun gro--tim-dll ( / d f )
  (cond
    ((and (setq d (gro--thu-muc-module))
          (setq f (findfile (strcat d "\\bin\\" (if (gro--la-zwcad-p) "ZwCAD" "AutoCAD") "\\GROTOOL.dll"))))
     f
    )
    ((not (gro--la-zwcad-p)) nil)
    ((findfile "C:/GROZWCAD/GROZWCAD.dll"))
    ((findfile "GROZWCAD.dll"))
  )
)

(defun gro--net-san-sang-p ()
  (cond
    ((vl-symbol-value 'gro_net_cong_tac)
     (not (vl-catch-all-error-p (vl-catch-all-apply 'gro_net_cong_tac (list "x"))))
    )
    ((vl-symbol-value 'gro_net_dsn) T)
  )
)

(defun gro--nap-net (/ dll old-ce old-fd)
  (if (not (gro--net-san-sang-p))
    (progn
      (setq dll (gro--tim-dll))
      (if dll
        (progn
          (setq old-ce (getvar "CMDECHO")
                old-fd (getvar "FILEDIA")
          )
          (setvar "CMDECHO" 0)
          (setvar "FILEDIA" 0)
          (vl-catch-all-apply 'vl-cmdf (list "NETLOAD" (vl-string-translate "/" "\\" dll)))
          (setvar "FILEDIA" old-fd)
          (setvar "CMDECHO" old-ce)
          (cond
            ((gro--net-san-sang-p)
             (gro--princ (strcat "\n[GRO] Da nap ban .NET: " dll))
            )
            ((or (vl-symbol-value 'gro_net_dsn) (vl-symbol-value 'gro_net_dst))
             (gro--princ (strcat "\n[GRO] Da NETLOAD " dll " nhung ham .NET van khong goi duoc."
                            "\n      Hay DONG ZWCAD roi mo lai."))
            )
            (t (gro--princ (strcat "\n[GRO] Khong nap duoc " dll " - dung hop thoai / bang DCL.")))
          )
        )
      )
    )
  )
  (if (or (vl-symbol-value 'gro_net_dsn) (vl-symbol-value 'gro_net_dst))
    (progn (vl-bb-set 'gro--net-da-nap T) T)
    nil
  )
)

(defun c:netreload (/ dll old-ce old-fd)
  (setq dll (gro--tim-dll))
  (if dll
    (progn
      (setq old-ce (getvar "CMDECHO")
            old-fd (getvar "FILEDIA")
      )
      (setvar "CMDECHO" 0)
      (setvar "FILEDIA" 0)
      (vl-catch-all-apply 'vl-cmdf (list "NETLOAD" (vl-string-translate "/" "\\" dll)))
      (setvar "FILEDIA" old-fd)
      (setvar "CMDECHO" old-ce)
      (gro--princ (strcat "\n[NETRELOAD] Da thuc hien NETLOAD: " dll))
      (if (vl-symbol-value 'gro_net_dsn)
        (gro--princ "\n[NETRELOAD] Da nhan dien day du 2 Tab DST va DSN.")
        (gro--princ "\n[NETRELOAD] Luu y: Neu ZWCAD dang giu DLL cu trong RAM, hay khoi dong lai ZWCAD de cap nhat.")
      )
    )
    (gro--princ "\n[NETRELOAD] Khong tim thay file DLL.")
  )
  (princ)
)

(defun c:netdst ()
  (setvar "FILEDIA" 1)
  (if (gro--nap-net)
    (progn
      (gro--princ "\n[NETDST] Dang mo Palette .NET...")
      (gro_net_dst)
    )
    (progn
      (gro--princ "\n[NETDST] Khong co ban .NET (khong tim thay / khong nap duoc DLL). Mo bang DCL...")
      (c:dst)
    )
  )
  (princ)
)


(defun gro--tao-layer-chup (lay / tb col lt lay-chup)
  (if (or (null lay) (= lay ""))
    (setq lay "0")
  )
  (if (wcmatch (strcase lay) "*_CHUP")
    (setq lay-chup lay)
    (setq lay-chup (strcat lay "_CHUP"))
  )
  (if (null (tblsearch "LAYER" lay-chup))
    (progn
      (setq tb (tblsearch "LAYER" lay))
      (setq col (if tb (cdr (assoc 62 tb)) 7))
      (setq lt  (if tb (cdr (assoc 6 tb)) "Continuous"))
      (if (null col) (setq col 7))
      (if (null lt) (setq lt "Continuous"))
      (if (< col 0) (setq col (abs col)))
      (gro--ensure-layer lay-chup col lt)
    )
  )
  lay-chup
)

(defun gro--copy-dich-raw-ename (e dx dy / o c en lay lay-chup)
  (setq o (vl-catch-all-apply 'vlax-ename->vla-object (list e)))
  (if (and o (not (vl-catch-all-error-p o)) (vlax-method-applicable-p o 'copy))
    (progn
      (setq c (vl-catch-all-apply 'vla-copy (list o)))
      (if (and c (not (vl-catch-all-error-p c)))
        (progn
          (if (vlax-method-applicable-p c 'move)
            (vl-catch-all-apply
              'vla-move
              (list c (vlax-3d-point '(0.0 0.0 0.0)) (vlax-3d-point (list dx dy 0.0)))
            )
          )
          (setq en (vl-catch-all-apply 'vlax-vla-object->ename (list c)))
          (if (and en (not (vl-catch-all-error-p en)))
            (progn
              (setq lay (cdr (assoc 8 (entget e))))
              (if (and lay (/= lay ""))
                (progn
                  (setq lay-chup (gro--tao-layer-chup lay))
                  (vl-catch-all-apply 'vla-put-layer (list c lay-chup))
                )
              )
              (regapp "GRO_CHUP_COPY")
              (vl-catch-all-apply
                'entmod
                (list (append (entget en)
                              (list (list -3 (list "GRO_CHUP_COPY" (cons 1000 "COPY_CHUP"))))
                      )
                )
              )
              en
            )
          )
        )
      )
    )
  )
)

(defun gro--copy-dich-frame-ename (e dx dy / o c en)
  (setq o (vl-catch-all-apply 'vlax-ename->vla-object (list e)))
  (if (and o (not (vl-catch-all-error-p o)) (vlax-method-applicable-p o 'copy))
    (progn
      (setq c (vl-catch-all-apply 'vla-copy (list o)))
      (if (and c (not (vl-catch-all-error-p c)))
        (progn
          (if (vlax-method-applicable-p c 'move)
            (vl-catch-all-apply
              'vla-move
              (list c (vlax-3d-point '(0.0 0.0 0.0)) (vlax-3d-point (list dx dy 0.0)))
            )
          )
          (setq en (vl-catch-all-apply 'vlax-vla-object->ename (list c)))
          (if (and en (not (vl-catch-all-error-p en)))
            (progn
              (vl-catch-all-apply 'vla-put-layer (list c (gro--layer-khung-tam)))
              (regapp "GRO_CHUP_COPY")
              (vl-catch-all-apply
                'entmod
                (list (append (entget en)
                              (list (list -3 (list "GRO_CHUP_COPY" (cons 1000 "COPY_CHUP"))))
                      )
                )
              )
              en
            )
          )
        )
      )
    )
  )
)

(defun gro--copy-dich-bango (e dx dy style / o c en)
  (setq o (vl-catch-all-apply 'vlax-ename->vla-object (list e)))
  (if (and o (not (vl-catch-all-error-p o)) (vlax-method-applicable-p o 'copy))
    (progn
      (setq c (vl-catch-all-apply 'vla-copy (list o)))
      (if (and c (not (vl-catch-all-error-p c)))
        (progn
          (if (vlax-method-applicable-p c 'move)
            (vl-catch-all-apply
              'vla-move
              (list c (vlax-3d-point '(0.0 0.0 0.0)) (vlax-3d-point (list dx dy 0.0)))
            )
          )
          (setq en (vl-catch-all-apply 'vlax-vla-object->ename (list c)))
          (if (and en (not (vl-catch-all-error-p en)))
            (progn
              (gro--ensure-layer "0-BANGO_CHUP" 1 "Continuous")
              (vl-catch-all-apply 'vla-put-layer (list c "0-BANGO_CHUP"))
              (vl-catch-all-apply 'vla-put-color (list c 1))
              (if style (gro--dat-style en style))
              (regapp "GRO_METADATA")
              (vl-catch-all-apply 'entmod (list (list (cons -1 en) '(-3 ("GRO_METADATA")))))
              (regapp "GRO_CHUP_COPY")
              (vl-catch-all-apply
                'entmod
                (list (append (entget en)
                              (list (list -3 (list "GRO_CHUP_COPY" (cons 1000 "COPY_CHUP"))))
                      )
                )
              )
              en
            )
          )
        )
      )
    )
  )
)

(defun gro--copy-dich-ten-bv (e dx dy style / o c en)
  (setq o (vl-catch-all-apply 'vlax-ename->vla-object (list e)))
  (if (and o (not (vl-catch-all-error-p o)) (vlax-method-applicable-p o 'copy))
    (progn
      (setq c (vl-catch-all-apply 'vla-copy (list o)))
      (if (and c (not (vl-catch-all-error-p c)))
        (progn
          (if (vlax-method-applicable-p c 'move)
            (vl-catch-all-apply
              'vla-move
              (list c (vlax-3d-point '(0.0 0.0 0.0)) (vlax-3d-point (list dx dy 0.0)))
            )
          )
          (setq en (vl-catch-all-apply 'vlax-vla-object->ename (list c)))
          (if (and en (not (vl-catch-all-error-p en)))
            (progn
              (gro--ensure-layer "0-TEN_BV_CHUP" 1 "Continuous")
              (vl-catch-all-apply 'vla-put-layer (list c "0-TEN_BV_CHUP"))
              (vl-catch-all-apply 'vla-put-color (list c 1))
              (if style (gro--dat-style en style))
              (regapp "GRO_CHUP_COPY")
              (vl-catch-all-apply
                'entmod
                (list (append (entget en)
                              (list (list -3 (list "GRO_CHUP_COPY" (cons 1000 "COPY_CHUP"))))
                      )
                )
              )
              en
            )
          )
        )
      )
    )
  )
)

(defun gro--xoa-ban-chup-cu (/ ss i e)
  (regapp "GRO_CHUP_COPY")
  (setq ss (ssget "X" '((-3 ("GRO_CHUP_COPY")))))
  (if ss
    (progn
      (setq i 0)
      (while (< i (sslength ss))
        (setq e (ssname ss i)
              i (1+ i)
        )
        (vl-catch-all-apply 'entdel (list e))
      )
      (gro--princ (strcat "\n[GRO] Da xoa " (itoa (sslength ss)) " doi tuong ban copy chup cu."))
    )
  )
  (setq ss (ssget "X" '((8 . "*_CHUP"))))
  (if (and ss (> (sslength ss) 0))
    (progn
      (setq i 0)
      (while (< i (sslength ss))
        (setq e (ssname ss i)
              i (1+ i)
        )
        (vl-catch-all-apply 'entdel (list e))
      )
      (gro--princ (strcat "\n[GRO] Da don dep " (itoa (sslength ss)) " doi tuong tren cac layer *_CHUP."))
    )
  )
)

(defun gro--thu-thap-ss-goc (khungs / ss i e ed etype lay txt xd out bb-k bb)
  (setq bb-k (if khungs (gro--bbox-gop (mapcar 'cadr khungs)) nil))
  (if bb-k
    (setq bb-k (list (- (nth 0 bb-k) 20.0)
                     (- (nth 1 bb-k) 20.0)
                     (+ (nth 2 bb-k) 20.0)
                     (+ (nth 3 bb-k) 20.0)
               )
    )
  )
  (setq ss (ssget "X" '((-4 . "<NOT") (67 . 1) (-4 . "NOT>"))))
  (if ss
    (progn
      (setq i 0)
      (while (< i (sslength ss))
        (setq e     (ssname ss i)
              i     (1+ i)
              ed    (entget e '("GRO_CHUP_COPY"))
              etype (cdr (assoc 0 ed))
              lay   (cdr (assoc 8 ed))
              xd    (assoc -3 ed)
        )
        (if (and lay
                 (not (and xd (assoc "GRO_CHUP_COPY" (cdr xd))))
                 (not (equal (strcase lay) "2-F-NAME"))
                 (not (wcmatch (strcase lay) "CANH_BAO_*"))
                 (not (member (strcase lay) (list "KHUNG_IN" (strcase (gro--layer-khung-tam)))))
                 (not (and (equal (strcase lay) "3-KEGAKI")
                           (equal etype "MTEXT")
                           (setq txt (cdr (assoc 1 ed)))
                           (wcmatch txt "*-*")
                      )
                 )
                 (or (null bb-k)
                     (progn
                       (setq bb (gro--bbox e))
                       (and bb
                            (not (or (< (nth 2 bb) (nth 0 bb-k))
                                     (> (nth 0 bb) (nth 2 bb-k))
                                     (< (nth 3 bb) (nth 1 bb-k))
                                     (> (nth 1 bb) (nth 3 bb-k))
                                 )
                            )
                       )
                     )
                 )
            )
          (setq out (cons (cons e lay) out))
        )
      )
    )
  )
  (reverse out)
)

(defun gro--tao-ban-chup-raw (ss-goc khungs-goc ssv ss-texts /
                              bbs bb dx dy left-frames n-copy i e ce ssv-left)
  (setq bbs nil)
  (if khungs-goc
    (foreach k khungs-goc
      (if (cadr k) (setq bbs (cons (cadr k) bbs)))
    )
  )
  (if ss-texts
    (progn
      (setq i 0)
      (while (< i (sslength ss-texts))
        (setq e (ssname ss-texts i)
              i (1+ i)
              bb (gro--bbox e)
        )
        (if bb (setq bbs (cons bb bbs)))
      )
    )
  )
  (if ss-goc
    (foreach it ss-goc
      (setq bb (gro--bbox (car it)))
      (if bb (setq bbs (cons bb bbs)))
    )
  )
  (setq bb (if bbs (gro--bbox-gop bbs) nil))
  (if bb
    (setq dx (- (+ (- (nth 2 bb) (nth 0 bb)) 2000.0)))
    (setq dx -1000.0)
  )
  (setq dy          0.0
        n-copy      0
        left-frames nil
  )
  (gro--princ (strcat "\n[GRO] Dang tao ban copy chup ben trai (DX = " (rtos dx 2 1) " mm, Gap = 2000 mm)..."))

  (if ssv
    (progn
      (setq i 0)
      (while (< i (sslength ssv))
        (setq e (ssname ssv i)
              i (1+ i)
        )
        (setq ce (gro--copy-dich-frame-ename e dx dy))
        (if ce
          (setq left-frames (cons ce left-frames)
                n-copy      (1+ n-copy)
          )
        )
      )
    )
  )

  (if ss-goc
    (foreach it ss-goc
      (if (not (and ssv (ssmemb (car it) ssv)))
        (if (gro--copy-dich-raw-ename (car it) dx dy)
          (setq n-copy (1+ n-copy))
        )
      )
    )
  )

  (setq ssv-left (ssadd))
  (if left-frames
    (foreach ce (reverse left-frames)
      (ssadd ce ssv-left)
    )
  )
  (gro--princ (strcat "\n[GRO] Da copy " (itoa n-copy) " doi tuong goc sang ban chup."))
  (list dx dy (if (> (sslength ssv-left) 0) ssv-left nil))
)

(defun gro--dich-tach-cua (stt / s p)
  (setq s 0.0)
  (foreach p gro--dich-tach
    (if (= (car p) stt) (setq s (+ s (cdr p))))
  )
  s
)

(defun gro--tao-ban-chup-bango-ten (bango-ents ten-ents dx dy style-bg / n-bg n-ten)
  (setq n-bg  0
        n-ten 0
  )
  (if bango-ents
    (foreach e bango-ents
      (if (and e (not (vl-catch-all-error-p e)))
        (if (gro--copy-dich-bango e (- dx (cond ((cdr (assoc e gro--bango-dich))) (0.0))) dy style-bg)
          (setq n-bg (1+ n-bg))
        )
      )
    )
  )
  (if ten-ents
    (foreach e ten-ents
      (if (and e (not (vl-catch-all-error-p e)))
        (if (gro--copy-dich-ten-bv e dx dy style-bg)
          (setq n-ten (1+ n-ten))
        )
      )
    )
  )
  (if (> (+ n-bg n-ten) 0)
    (gro--princ (strcat "\n[GRO] Da copy " (itoa n-bg) " bango (layer 0-BANGO_CHUP) va "
                   (itoa n-ten) " ten ban ve sang ban chup ben trai."
           )
    )
  )
)




(defun gro--remove-duplicates (lst / out)
  (foreach x lst
    (if (and x (not (member x out)))
      (setq out (cons x out))
    )
  )
  (reverse out)
)

(if (null (vl-symbol-value 'vl-remove-duplicates))
  (defun vl-remove-duplicates (lst)
    (gro--remove-duplicates lst)
  )
)

(defun gro--nhom-xep (v mirror / sv)
  (setq sv (if v (strcase (vl-string-trim " " v)) ""))
  (cond
    ((equal sv "K") 1)
    ((equal sv "*") 2)
    ((equal sv "M") 3)
    (mirror 0)
    (T nil)
  )
)

(defun gro--xep-cum-ten-nhom (nhom)
  (cond
    ((= nhom 0) (strcat "MIRROR (" (bg--codes-str '(26412 22259 47 36870 22259)) ")"))
    ((= nhom 1) "VAT (k)")
    ((= nhom 2) "BE + VAT (*)")
    ((= nhom 3) "BE (m)")
    (T "DAC BIET")
  )
)

(defun gro--xep-cum-can-geom (cands)
  (if (and (boundp 'gro--danh-sach-chi-tiet) gro--danh-sach-chi-tiet)
    (vl-some '(lambda (c) (not (vl-some '(lambda (x) (= (nth 11 x) (nth 3 c))) gro--danh-sach-chi-tiet)))
             cands)
    T
  )
)

(defun gro--xep-cum-goi-cs (ss cands bb-goc / tids es-khac ds ct)
  (setq tids    (mapcar '(lambda (c) (nth 3 c)) cands)
        es-khac nil
  )
  (if (and (boundp 'gro--danh-sach-chi-tiet) gro--danh-sach-chi-tiet)
    (foreach ct gro--danh-sach-chi-tiet
      (if (not (member (nth 11 ct) tids))
        (setq es-khac (append (nth 5 ct) (if (nth 6 ct) (list (nth 6 ct)) nil) (nth 7 ct)
                              (nth 8 ct) (nth 9 ct) (nth 10 ct) es-khac))
      )
    )
  )
  (setq ds (mapcar '(lambda (c)
                     (list (nth 3 c) (nth 1 c)
                           (if (and (equal (nth 1 c) 0) (= (length (nth 6 c)) 1)) T nil)
                           (nth 4 c) (nth 7 c)))
                  cands))
  (if (null ss) (setq ss (ssget "X" '((-4 . "<NOT") (67 . 1) (-4 . "NOT>")))))
  (gro--cs-goi "xepcum" 'gro_net_xep_cum
    (list ss ds bb-goc es-khac
          (if (boundp 'gro--ds-khung-bo) gro--ds-khung-bo)
          (if (boundp 'gro--hop-khung-bo) gro--hop-khung-bo)
          (gro--mirror-khe) (gro--mirror-le))
    7)
)

(defun gro--xep-cum-phai (kq-tk xep-cum cum-khois-map notes bang bb-goc khungs-goc style-bg raw-tam-list
                          / new-khungs moving-cands all-frames item tid xc-info
                          cand f-tid f-bb f-area ss-model i e ed lay ed-x bb-e
                          cx cy best-tid min-area geom-map pl-kin s-list explicit-es
                          all-cand-es enames-cand bo-cuc X_L da-ne layout-items group-labels
                          cand-item dx dy new-bb new-poly-4 new-kq-khungs ly obj-e
                          n-mir n-vat n-be-vat n-be n-tong n-sot ds-sot h-sot bb-old bb-chk ss-chk tids-xep es-khac n-dim-theo
                          msg-xep new-gro-tam kh-idx idx old-item ct che kq-cs lbl)
  (setq new-khungs (if kq-tk (car kq-tk) nil))
  (if (and new-khungs xep-cum)
    (progn
      (setq moving-cands nil)
      (foreach item new-khungs
        (setq tid     (nth 2 item)
              xc-info (assoc tid xep-cum)
        )
        (if (and xc-info (nth 1 xc-info))
          (setq moving-cands (cons (list item (nth 1 xc-info) (nth 4 xc-info) tid (nth 1 item) (nth 3 item) (nth 5 item)) moving-cands))
        )
      )
      (if (null moving-cands)
        nil
        (progn
          (setq moving-cands
            (vl-sort moving-cands
              '(lambda (a b / na nb ba bb)
                 (setq na (nth 1 a)
                       nb (nth 1 b)
                       ba (nth 2 a)
                       bb (nth 2 b)
                 )
                 (if (/= na nb)
                   (< na nb)
                   (< ba bb)
                 )
               )
            )
          )
          (setq all-frames
            (mapcar
              '(lambda (it / bb)
                 (setq bb (nth 1 it))
                 (list (nth 2 it) bb (* (- (nth 2 bb) (nth 0 bb)) (- (nth 3 bb) (nth 1 bb))))
               )
              new-khungs
            )
          )
          (gro--moc "xep cum: quet hinh hoc")
          (setq geom-map nil
                ss-model (ssget "X" '((-4 . "<NOT") (67 . 1) (-4 . "NOT>")))
          )
          (if (and ss-model (gro--xep-cum-can-geom moving-cands))
            (progn
              (setq i 0)
              (while (< i (sslength ss-model))
                (setq e    (ssname ss-model i)
                      i    (1+ i)
                      ed   (entget e '("GRO_CHUP_COPY"))
                      lay  (cdr (assoc 8 ed))
                      ed-x (assoc -3 ed)
                )
                (if (and lay
                         (not (and ed-x (assoc "GRO_CHUP_COPY" (cdr ed-x))))
                         (not (wcmatch (strcase lay) "*_CHUP"))
                         (not (wcmatch (strcase lay) "CANH_BAO_*"))
                         (not (equal (strcase lay) "DEFPOINTS"))
                         (not (gro--la-khung-pham-vi-p e))
                    )
                  (progn
                    (setq bb-e (gro--bbox e))
                    (if bb-e
                      (progn
                        (setq cx (/ (+ (nth 0 bb-e) (nth 2 bb-e)) 2.0)
                              cy (/ (+ (nth 1 bb-e) (nth 3 bb-e)) 2.0)
                              best-tid nil
                              min-area 1e20
                        )
                        (foreach f all-frames
                          (setq f-tid  (nth 0 f)
                                f-bb   (nth 1 f)
                                f-area (nth 2 f)
                          )
                          (if (and (>= cx (nth 0 f-bb))
                                   (<= cx (nth 2 f-bb))
                                   (>= cy (nth 1 f-bb))
                                   (<= cy (nth 3 f-bb))
                                   (< f-area min-area)
                              )
                            (setq min-area f-area
                                  best-tid f-tid
                            )
                          )
                        )
                        (if (and best-tid (assoc best-tid xep-cum))
                          (setq geom-map (cons (cons best-tid e) geom-map))
                        )
                      )
                    )
                  )
                )
              )
            )
          )
          (gro--moc "xep cum: gom entity")
          (setq cands nil)
          (foreach cand moving-cands
            (setq tid         (nth 3 cand)
                  pl-kin      (nth 5 cand)
                  s-list      (nth 6 cand)
                  explicit-es nil
            )
            (if pl-kin (setq explicit-es (cons pl-kin explicit-es)))
            (if s-list
              (foreach s s-list (if (cadr s) (setq explicit-es (append (cadr s) explicit-es))))
            )
            (setq explicit-es (append (mapcar 'gro--it-ename (vl-remove-if-not '(lambda (n) (= (gro--it-stt n) tid)) notes)) explicit-es))
            (setq explicit-es (append (mapcar 'gro--it-ename (gro--sl-cua tid bang)) explicit-es))
            (setq explicit-es (append (mapcar 'gro--it-ename (gro--gc-cua tid)) explicit-es))
            (if (and cum-khois-map (assoc tid cum-khois-map) (cdr (assoc tid cum-khois-map)))
              (setq explicit-es (append (apply 'append (cdr (assoc tid cum-khois-map))) explicit-es))
            )
            (setq ct (if (and (boundp 'gro--danh-sach-chi-tiet) gro--danh-sach-chi-tiet)
                       (vl-some '(lambda (x) (if (= (nth 11 x) tid) x nil)) gro--danh-sach-chi-tiet)
                       nil
                     )
            )
            (if ct
              (setq all-cand-es
                    (append
                      (nth 5 ct)
                      (if (nth 6 ct) (list (nth 6 ct)) nil)
                      (nth 7 ct)
                      (nth 8 ct)
                      (nth 9 ct)
                      (nth 10 ct)
                    )
              )
              (setq all-cand-es
                    (append explicit-es
                            (mapcar 'cdr (vl-remove-if-not '(lambda (g) (= (car g) tid)) geom-map))
                    )
              )
            )
            (setq enames-cand (gro--remove-duplicates all-cand-es))
            (setq cands (cons (append cand (list enames-cand)) cands))
          )
          (setq cands (reverse cands))
          (setq kq-cs (gro--xep-cum-goi-cs ss-model cands bb-goc))

          (progn
              (gro--moc "xep cum: C#")
              (setq X_L          (nth 0 kq-cs)
                    da-ne        (nth 1 kq-cs)
                    layout-items (mapcar '(lambda (c l) (list c (nth 0 l) (nth 1 l) (nth 2 l))) cands (nth 2 kq-cs))
                    n-sot        (nth 4 kq-cs)
                    ds-sot       (nth 5 kq-cs)
                    n-dim-theo   (nth 6 kq-cs)
              )
              (gro--ensure-layer "GRO_XEP_NHOM" 3 "Continuous")
              (gro--tat-plot-layer "GRO_XEP_NHOM")
              (foreach lbl (nth 3 kq-cs)
                (entmake (list '(0 . "TEXT")
                               '(8 . "GRO_XEP_NHOM")
                               (cons 10 (list (nth 1 lbl) (nth 2 lbl) 0.0))
                               (cons 40 20.0)
                               (cons 1 (gro--xep-cum-ten-nhom (nth 0 lbl)))
                               '(50 . 0.0)
                               '(62 . 3)
                               (cons 7 (cond (style-bg) ("Standard")))
                         )
                )
              )
            )

          (if (> n-dim-theo 0)
            (gro--princ (strcat "\n[GRO] Doi them " (itoa n-dim-theo) " net dim chua gan tam theo cum (muc 141)."))
          )

          (gro--moc "xep cum: cap nhat ds")
          (setq new-kq-khungs new-khungs)
          (foreach ly layout-items
            (setq cand-item  (nth 0 (nth 0 ly))
                  dx         (nth 1 ly)
                  dy         (nth 2 ly)
                  new-bb     (nth 3 ly)
                  new-poly-4 (list (list (nth 0 new-bb) (nth 1 new-bb))
                                   (list (nth 2 new-bb) (nth 1 new-bb))
                                   (list (nth 2 new-bb) (nth 3 new-bb))
                                   (list (nth 0 new-bb) (nth 3 new-bb))
                             )
                  kh-idx     (vl-position cand-item new-kq-khungs)
            )
            (if kh-idx
              (setq new-kq-khungs
                (subst (list new-poly-4 new-bb (nth 2 cand-item) (nth 3 cand-item) (nth 4 cand-item) (nth 5 cand-item)
                             (if (> (length cand-item) 6) (nth 6 cand-item) nil)
                       )
                       cand-item
                       new-kq-khungs
                )
              )
            )
            (if (and (boundp 'gro--danh-sach-chi-tiet) gro--danh-sach-chi-tiet)
              (setq gro--danh-sach-chi-tiet
                (mapcar
                  '(lambda (ct / bb-c)
                     (if (= (nth 11 ct) (nth 2 cand-item))
                       (progn
                         (setq bb-c (nth 13 ct))
                         (list (nth 0 ct) (nth 1 ct) (nth 2 ct) (nth 3 ct) (nth 4 ct)
                               (nth 5 ct) (nth 6 ct) (nth 7 ct) (nth 8 ct) (nth 9 ct)
                               (nth 10 ct) (nth 11 ct)
                               new-bb
                               (if bb-c
                                 (list (+ (nth 0 bb-c) dx) (+ (nth 1 bb-c) dy)
                                       (+ (nth 2 bb-c) dx) (+ (nth 3 bb-c) dy)
                                 )
                                 nil
                               )
                         )
                       )
                       ct
                     )
                   )
                  gro--danh-sach-chi-tiet
                )
              )
            )
          )
          (setq new-gro-tam (gro--tong-hop-ds-tam (reverse raw-tam-list) new-kq-khungs (cadr kq-tk)))

          (setq n-mir    (length (vl-remove-if-not '(lambda (l) (= (nth 1 (nth 0 l)) 0)) layout-items))
                n-vat    (length (vl-remove-if-not '(lambda (l) (= (nth 1 (nth 0 l)) 1)) layout-items))
                n-be-vat (length (vl-remove-if-not '(lambda (l) (= (nth 1 (nth 0 l)) 2)) layout-items))
                n-be     (length (vl-remove-if-not '(lambda (l) (= (nth 1 (nth 0 l)) 3)) layout-items))
                n-tong   (length layout-items)
          )
          (setq msg-xep (strcat "Xep cum sang phai: " (itoa n-tong) " cum (mirror " (itoa n-mir)
                                ", vat " (itoa n-vat) ", be+vat " (itoa n-be-vat) ", be " (itoa n-be)
                                ") - cot X=" (rtos X_L 2 1)
                                (if da-ne " (da tranh vat can)" "")
                        )
          )
          (if (> n-sot 0)
            (progn
              (setq msg-xep (strcat msg-xep "\n!!! " (itoa n-sot) " doi tuong con sot tai vi tri cum cu (kiem tra lai)."))
              (setq h-sot "")
              (foreach e (reverse ds-sot)
                (if (and (< (strlen h-sot) 2000) (cdr (assoc 5 (entget e))))
                  (setq h-sot (strcat h-sot " " (cdr (assoc 5 (entget e)))))
                )
              )
              (if (/= h-sot "")
                (setq msg-xep (strcat msg-xep "\nHandle con sot:" h-sot))
              )
            )
          )
          (gro--princ (strcat "\n[GRO] " msg-xep))

          (list (list new-kq-khungs (cadr kq-tk)) new-gro-tam msg-xep
                (mapcar '(lambda (ly) (list (nth 3 (car ly)) (nth 1 (car ly)) (nth 7 (car ly))
                                            (nth 3 ly) (nth 6 (car ly)) (nth 5 (car ly))))
                        layout-items
                )
          )
        )
      )
    )
  )
)




(defun gro--mirror-khe () 100.0)
(defun gro--mirror-le () 15.0)

(defun gro--ct-co-bango-p (ct b / p)
  (setq p (nth 0 ct))
  (cond
    ((null b) nil)
    ((listp p) (if (member b p) T nil))
    ((numberp p) (equal p b 1e-6))
    (T nil)
  )
)

(defun gro--bb-ds-ename (es)
  (gro--bbox-gop (mapcar 'gro--bbox es))
)

(defun gro--bb-poly4 (bb)
  (list (list (nth 0 bb) (nth 1 bb)) (list (nth 2 bb) (nth 1 bb))
        (list (nth 2 bb) (nth 3 bb)) (list (nth 0 bb) (nth 3 bb))
  )
)

(defun gro--map-ds (es m)
  (vl-remove nil (mapcar '(lambda (x) (cdr (assoc x m))) es))
)

(defun gro--dich-ds-ename (es dx dy / o)
  (foreach e es
    (setq o (vl-catch-all-apply 'vlax-ename->vla-object (list e)))
    (if (and o (not (vl-catch-all-error-p o)))
      (vl-catch-all-apply 'vla-move
                          (list o (vlax-3d-point '(0.0 0.0 0.0)) (vlax-3d-point (list dx dy 0.0)))
      )
    )
  )
)

(defun gro--sua-dinh-khung (e bb / ed pts out p)
  (setq ed  (if e (entget e) nil)
        pts (gro--bb-poly4 bb)
        out nil
  )
  (if (and ed (equal (cdr (assoc 0 ed)) "LWPOLYLINE") (= (cdr (assoc 90 ed)) 4))
    (progn
      (foreach p ed
        (if (= (car p) 10)
          (setq out (cons (cons 10 (car pts)) out)
                pts (cdr pts)
          )
          (setq out (cons p out))
        )
      )
      (entmod (reverse out))
      (entupd e)
      e
    )
    (progn
      (if ed (entdel e))
      (gro--ve-khung-rect bb (gro--layer-khung-tam) 4)
    )
  )
)

(defun gro--dong-chung-p (codes)
  (and (member 26412 codes) (gro--gyaku-p codes))
)

(defun gro--hex4s (n / s i d)
  (setq s "" i 0)
  (while (< i 4)
    (setq d (rem n 16)
          s (strcat (substr "0123456789ABCDEF" (1+ d) 1) s)
          n (/ n 16)
          i (1+ i))
  )
  s
)

(defun gro--codes->text (L / s)
  (setq s "")
  (foreach c L
    (setq s (strcat s (if (and (> c 31) (< c 127) (/= c 92)) (chr c) (strcat "\\U+" (gro--hex4s c)))))
  )
  s
)

(defun gro--bo-cach-cuoi (L)
  (setq L (reverse L))
  (while (and L (member (car L) '(32 12288 12539 12289 44 47 65381))) (setq L (cdr L)))
  (reverse L)
)

(defun gro--tach-dong-chung (ln / codes e ed i-h i-g truoc ph pg moi ed2)
  (setq codes (gro--it-codes ln)
        e     (gro--it-ename ln)
        ed    (if e (entget e) nil)
        i-h   (vl-position 26412 codes)
        i-g   (cond ((vl-position 36870 codes)) ((gro--vi-tri-day codes '(35023 22259))))
  )
  (if (and ed i-h i-g (/= i-h i-g) (member (cdr (assoc 0 ed)) '("TEXT" "MTEXT")))
    (progn
      (if (< i-h i-g)
        (setq truoc (gro--dau-ds codes i-h)
              ph    (gro--dau-ds (bg--drop codes i-h) (- i-g i-h))
              pg    (bg--drop codes i-g))
        (setq truoc (gro--dau-ds codes i-g)
              pg    (gro--dau-ds (bg--drop codes i-g) (- i-h i-g))
              ph    (bg--drop codes i-h))
      )
      (setq ph (gro--codes->text (gro--bo-cach-cuoi (append truoc ph)))
            pg (gro--codes->text (gro--bo-cach-cuoi (append truoc pg)))
            ed2 (vl-remove-if '(lambda (p) (member (car p) '(-1 5 330 360 102 3))) ed)
            moi (entmakex (subst (cons 1 pg) (assoc 1 ed2) ed2))
      )
      (if moi
        (progn
          (entmod (subst (cons 1 ph) (assoc 1 ed) (vl-remove-if '(lambda (p) (= (car p) 3)) ed)))
          (gro--princ (strcat "\n[GRO] Tach dong chung Honzu/Gyakuzu thanh 2 dong (" (itoa (length codes)) " ky tu)"))
        )
      )
      moi
    )
    nil
  )
)

(defun gro--tach-cap-mirror (ds-da-doi raw-tam-list notes bang kq-tk
                             / khungs n-tach bo-qua le khe mt-cu cum tid nhom es s-list
                               pl-kin tams tam-h tam-g khoi-h khoi-g note dp lines ln loai
                               lines-h lines-g es-h es-g es-c bb-m bb-c xa map-c e ed o
                               o-new bb-e bb-k bb-kh-m bb-kh-g pl-chinh pl-moi kh-cu ct
                               ct-h ct-g bb-cut ten-bg msg s moi)
  (setq khungs (if kq-tk (car kq-tk) nil)
        n-tach 0
        bo-qua nil
        le     (gro--mirror-le)
        khe    (gro--mirror-khe)
        mt-cu  (getvar "MIRRTEXT")
  )
  (setvar "MIRRTEXT" 0)
  (foreach cum ds-da-doi
    (setq tid    (nth 0 cum)
          nhom   (nth 1 cum)
          es     (nth 2 cum)
          s-list (nth 4 cum)
          pl-kin (nth 5 cum)
    )
    (if (and (equal nhom 0) (= (length s-list) 1))
      (progn
        (setq tams    (vl-sort (vl-remove-if-not '(lambda (x) (= (nth 4 x) tid)) raw-tam-list)
                               '(lambda (a b) (< (nth 0 a) (nth 0 b)))
                      )
              ten-bg  (if tams (strcat "bango " (rtos (nth 0 (car tams)) 2 0)) (strcat "text #" (itoa tid)))
              note    (vl-some '(lambda (n) (if (= (gro--it-stt n) tid) n nil)) notes)
              dp      (gro--sl-cua tid bang)
              lines   (if note (cons note dp) dp)
              lines-h nil
              lines-g nil
        )
        (foreach ln lines
          (setq loai (gro--it-loai-sl ln))
          (cond
            ((equal loai "HONZU") (setq lines-h (cons (gro--it-ename ln) lines-h)))
            ((equal loai "GYAKUZU") (setq lines-g (cons (gro--it-ename ln) lines-g)))
          )
        )
        (if (and (= (length tams) 2) (or (null lines-h) (null lines-g)))
          (foreach ln lines
            (if (and (null lines-g) (gro--dong-chung-p (gro--it-codes ln)))
              (progn
                (setq moi (gro--tach-dong-chung ln))
                (if moi
                  (setq lines-h (if (member (gro--it-ename ln) lines-h) lines-h (cons (gro--it-ename ln) lines-h))
                        lines-g (cons moi lines-g))
                )
              )
            )
          )
        )
        (cond
          ((< (length tams) 2) nil)
          ((> (length tams) 2)
           (setq bo-qua (cons (strcat ten-bg " (" (itoa (length tams)) " tam)") bo-qua))
          )
          ((or (null lines-h) (null lines-g))
           (setq bo-qua (cons (strcat ten-bg " (khong co dong Honzu/Gyakuzu rieng)") bo-qua))
          )
          (T
           (setq tam-h  (car tams)
                 tam-g  (cadr tams)
                 khoi-h (nth 6 tam-h)
                 khoi-g (nth 6 tam-g)
                 es-h   (append khoi-h lines-h)
                 es-g   (append khoi-g lines-g)
                 es-c   (vl-remove-if
                          '(lambda (x)
                             (or (/= (type x) 'ENAME) (equal x pl-kin) (member x es-h) (member x es-g)
                                 (null (entget x))
                             )
                           )
                          es
                        )
                 bb-m   (gro--bb-ds-ename (append es-h es-c))
                 bb-c   (gro--bb-ds-ename (append es-c es-g))
           )
           (if (not (and es-c bb-m bb-c))
             (setq bo-qua (cons (strcat ten-bg " (khong gom duoc hinh)") bo-qua))
             (progn
               (setq xa    (/ (+ (nth 2 bb-m) khe (* 2.0 le) (nth 2 bb-c)) 2.0)
                     map-c nil
               )
               (foreach e es-c
                 (setq ed    (entget e)
                       o     (vl-catch-all-apply 'vlax-ename->vla-object (list e))
                       o-new nil
                 )
                 (if (and o (not (vl-catch-all-error-p o)))
                   (if (wcmatch (cdr (assoc 0 ed)) "TEXT,MTEXT")
                     (progn
                       (setq bb-e (gro--bbox e))
                       (if bb-e
                         (progn
                           (setq o-new (vl-catch-all-apply 'vla-copy (list o)))
                           (if (and o-new (not (vl-catch-all-error-p o-new)))
                             (vl-catch-all-apply 'vla-move
                                                 (list o-new
                                                       (vlax-3d-point '(0.0 0.0 0.0))
                                                       (vlax-3d-point (list (* 2.0 (- xa (/ (+ (nth 0 bb-e) (nth 2 bb-e)) 2.0))) 0.0 0.0))
                                                 )
                             )
                           )
                         )
                       )
                     )
                     (setq o-new (vl-catch-all-apply 'vla-mirror
                                                     (list o (vlax-3d-point (list xa 0.0 0.0)) (vlax-3d-point (list xa 1.0 0.0)))
                                 )
                     )
                   )
                 )
                 (if (and o-new (not (vl-catch-all-error-p o-new)))
                   (setq map-c (cons (cons e (vlax-vla-object->ename o-new)) map-c))
                 )
               )
               (foreach e lines-g
                 (setq bb-e (gro--bbox e))
                 (if bb-e
                   (gro--dich-ds-ename (list e) (* 2.0 (- xa (/ (+ (nth 0 bb-e) (nth 2 bb-e)) 2.0))) 0.0)
                 )
               )
               (setq bb-k (gro--bb-ds-ename khoi-g))
               (if bb-k
                 (gro--dich-ds-ename khoi-g (* 2.0 (- xa (/ (+ (nth 0 bb-k) (nth 2 bb-k)) 2.0))) 0.0)
               )
               (setq bb-kh-m  (list (- (nth 0 bb-m) le) (- (nth 1 bb-m) le)
                                    (+ (nth 2 bb-m) le) (+ (nth 3 bb-m) le)
                              )
                     bb-kh-g  (list (- (- (* 2.0 xa) (nth 2 bb-c)) le) (- (nth 1 bb-c) le)
                                    (+ (- (* 2.0 xa) (nth 0 bb-c)) le) (+ (nth 3 bb-c) le)
                              )
                     pl-chinh (gro--sua-dinh-khung pl-kin bb-kh-m)
                     pl-moi   (gro--ve-khung-rect bb-kh-g (gro--layer-khung-tam) 4)
               )
               (setq kh-cu (vl-some '(lambda (k) (if (= (nth 2 k) tid) k nil)) khungs))
               (if kh-cu
                 (setq khungs (subst (list (gro--bb-poly4 bb-kh-m) bb-kh-m tid pl-chinh
                                           (nth 4 kh-cu) (nth 5 kh-cu) (nth 6 kh-cu)
                                     )
                                     kh-cu
                                     khungs
                              )
                 )
               )
               (setq khungs (append khungs
                                    (list (list (gro--bb-poly4 bb-kh-g) bb-kh-g tid pl-moi
                                                "Tam don (1 hinh) - ban nghich" nil
                                                (if kh-cu (gro--map-ds (nth 6 kh-cu) map-c) nil)
                                          )
                                    )
                            )
               )
               (if (and (boundp 'gro--danh-sach-chi-tiet) gro--danh-sach-chi-tiet)
                 (progn
                   (setq ct (vl-some '(lambda (x) (if (= (nth 11 x) tid) x nil)) gro--danh-sach-chi-tiet))
                   (if ct
                     (progn
                       (setq bb-cut (nth 13 ct)
                             ct-h   (list (nth 0 tam-h) (nth 2 tam-h) (nth 2 ct) (nth 3 ct) (nth 4 ct)
                                          (vl-remove-if '(lambda (x) (member x lines-g)) (nth 5 ct))
                                          pl-chinh khoi-h (nth 8 ct) (nth 9 ct) (nth 10 ct)
                                          tid bb-kh-m bb-cut
                                    )
                             ct-g   (list (nth 0 tam-g) (nth 2 tam-g) (nth 2 ct) (nth 3 ct) (nth 4 ct)
                                          (append lines-g
                                                  (gro--map-ds (vl-remove-if '(lambda (x) (or (member x lines-h) (member x lines-g)))
                                                                             (nth 5 ct)
                                                               )
                                                               map-c
                                                  )
                                          )
                                          pl-moi khoi-g
                                          (gro--map-ds (nth 8 ct) map-c)
                                          (gro--map-ds (nth 9 ct) map-c)
                                          (gro--map-ds (nth 10 ct) map-c)
                                          tid bb-kh-g
                                          (if bb-cut
                                            (list (- (* 2.0 xa) (nth 2 bb-cut)) (nth 1 bb-cut)
                                                  (- (* 2.0 xa) (nth 0 bb-cut)) (nth 3 bb-cut)
                                            )
                                            nil
                                          )
                                    )
                       )
                       (setq gro--danh-sach-chi-tiet
                             (apply 'append
                                    (mapcar '(lambda (x) (if (eq x ct) (list ct-h ct-g) (list x)))
                                            gro--danh-sach-chi-tiet
                                    )
                             )
                       )
                     )
                   )
                 )
               )
               (setq n-tach (1+ n-tach))
               (gro--princ (strcat "\n[GRO] Tach cap mirror " ten-bg " -> ban nghich bango "
                              (rtos (nth 0 tam-g) 2 0) " dat ben phai (truc X=" (rtos xa 2 1) ")"
                      )
               )
             )
           )
          )
        )
      )
    )
  )
  (setvar "MIRRTEXT" mt-cu)
  (setq msg nil)
  (if (> n-tach 0)
    (setq msg (strcat "Tach cap mirror: " (itoa n-tach) " cap -> " (itoa (* 2 n-tach))
                      " tam (ban nghich dat ben phai, khe " (rtos khe 2 0) "mm)"
              )
    )
  )
  (if bo-qua
    (progn
      (setq s "")
      (foreach ln (reverse bo-qua)
        (setq s (if (= s "") ln (strcat s ", " ln)))
      )
      (setq msg (strcat (if msg (strcat msg "\n") "")
                        "!!! Bo qua tach mirror " (itoa (length bo-qua)) " cap: " s
                )
      )
    )
  )
  (if msg (gro--princ (strcat "\n[GRO] " msg)))
  (if msg
    (list (list khungs (if kq-tk (cadr kq-tk) nil)) msg)
    nil
  )
)



(defun gro--ent->diem (e / ed typ kin pts ep i k n len bs b p)
  (setq ed  (entget e)
        typ (cdr (assoc 0 ed))
        pts nil
  )
  (cond
    ((= typ "LINE")
     (setq pts (list (cdr (assoc 10 ed)) (cdr (assoc 11 ed)))
           kin nil
     )
    )
    ((= typ "LWPOLYLINE")
     (setq bs nil)
     (foreach p ed (if (= (car p) 42) (setq bs (cons (cdr p) bs))))
     (setq bs (reverse bs)
           ep (fix (+ (vlax-curve-getEndParam e) 0.5))
           i  0
     )
     (while (< i ep)
       (setq b (nth i bs)
             n (if (and b (> (abs b) 1e-9)) 8 1)
             k 0
       )
       (while (< k n)
         (setq pts (cons (vlax-curve-getPointAtParam e (+ i (/ k (float n)))) pts)
               k   (1+ k)
         )
       )
       (setq i (1+ i))
     )
     (setq pts (reverse (cons (vlax-curve-getEndPoint e) pts))
           kin (= (logand (cdr (assoc 70 ed)) 1) 1)
     )
    )
    ((= typ "POLYLINE")
     (setq ep (fix (+ (vlax-curve-getEndParam e) 0.5))
           i  0
     )
     (while (< i ep)
       (setq k 0)
       (while (< k 4)
         (setq pts (cons (vlax-curve-getPointAtParam e (+ i (/ k 4.0))) pts)
               k   (1+ k)
         )
       )
       (setq i (1+ i))
     )
     (setq pts (reverse (cons (vlax-curve-getEndPoint e) pts))
           kin (if (vlax-curve-isClosed e) T nil)
     )
    )
    (T
     (setq len (vlax-curve-getDistAtParam e (vlax-curve-getEndParam e)))
     (if (and len (> len 1e-6))
       (progn
         (setq n (max 8 (min 64 (fix (/ len 2.0))))
               i 0
         )
         (while (< i n)
           (setq p (vlax-curve-getPointAtDist e (* len (/ i (float n)))))
           (if p (setq pts (cons p pts)))
           (setq i (1+ i))
         )
         (setq pts (reverse (cons (vlax-curve-getEndPoint e) pts)))
       )
     )
     (setq kin (if (vlax-curve-isClosed e) T nil))
    )
  )
  (setq pts (vl-remove nil pts))
  (if (> (length pts) 1)
    (cons kin (mapcar '(lambda (q) (list (car q) (cadr q))) pts))
    nil
  )
)

(defun gro--diem->doan (pts keg / out a b)
  (setq out nil a (car pts))
  (foreach b (cdr pts)
    (if (not (equal a b 1e-9))
      (setq out (cons (list (car a) (cadr a) (car b) (cadr b)
                            (min (car a) (car b)) (min (cadr a) (cadr b))
                            (max (car a) (car b)) (max (cadr a) (cadr b))
                            keg
                      )
                      out
                )
      )
    )
    (setq a b)
  )
  out
)


(defun gro--mk-quet-net (bbs / ss i e ed lay bb r xd out)
  (setq out nil
        ss  (ssget "X" '((0 . "LINE,ARC,CIRCLE,ELLIPSE,SPLINE,LWPOLYLINE,POLYLINE")
                         (8 . "0-KAKOU,3-KEGAKI,TAPU_TMT")))
  )
  (if (and ss bbs)
    (progn
      (setq i 0)
      (while (< i (sslength ss))
        (setq e   (ssname ss i)
              i   (1+ i)
              ed  (entget e '("GRO_CHUP_COPY"))
              lay (strcase (cdr (assoc 8 ed)))
              xd  (assoc -3 ed)
        )
        (if (and (not (gro--giay-p ed))
                 (not (and xd (assoc "GRO_CHUP_COPY" (cdr xd))))
                 (setq bb (gro--bbox e))
                 (vl-some '(lambda (b) (gro--bb-giao-p bb b)) bbs)
                 (setq r (vl-catch-all-apply 'gro--ent->diem (list e)))
                 (not (vl-catch-all-error-p r))
                 r
            )
          (setq out (cons (list e lay bb (car r) (cdr r)) out))
        )
      )
    )
  )
  out
)

(defun gro--bbox-diem (pts)
  (list (apply 'min (mapcar 'car pts)) (apply 'min (mapcar 'cadr pts))
        (apply 'max (mapcar 'car pts)) (apply 'max (mapcar 'cadr pts)))
)

(defun gro--goc-doc-xuoi (g)
  (while (> g 90.0) (setq g (- g 180.0)))
  (while (<= g -90.0) (setq g (+ g 180.0)))
  g
)

(defun gro--chan-le-p (x y doans / n d y1 y2)
  (setq n 0)
  (foreach d doans
    (setq y1 (nth 1 d) y2 (nth 3 d))
    (if (and (or (and (> y1 y) (<= y2 y)) (and (> y2 y) (<= y1 y)))
             (< x (+ (nth 0 d) (/ (* (- (nth 2 d) (nth 0 d)) (- y y1)) (- y2 y1))))
        )
      (setq n (1+ n))
    )
  )
  (= (rem n 2) 1)
)


(defun gro--mk-vong-ngoai (hos tol / eps i a e q r gan nid toado canh n comps seen comp hang x y
                           v0 lui lui-c v buoc dem start best dl w kq mot u ang cs)
  (setq eps nil
        i   0
  )
  (foreach a hos
    (setq eps (cons (list (car (car a)) (cadr (car a)) (* 2 i))
                    (cons (list (car (last a)) (cadr (last a)) (1+ (* 2 i))) eps))
          i   (1+ i)
    )
  )
  (setq n   i
        eps (vl-sort eps '(lambda (p r) (< (car p) (car r))))
        gan nil
        toado nil
        nid 0
        q   eps
  )
  (while q
    (setq e (car q) q (cdr q))
    (if (not (assoc (nth 2 e) gan))
      (progn
        (setq gan   (cons (cons (nth 2 e) nid) gan)
              toado (cons (list nid (car e) (cadr e)) toado)
        )
        (setq r q)
        (while (and r (< (- (car (car r)) (car e)) tol))
          (if (and (< (abs (- (cadr (car r)) (cadr e))) tol) (not (assoc (nth 2 (car r)) gan)))
            (setq gan (cons (cons (nth 2 (car r)) nid) gan))
          )
          (setq r (cdr r))
        )
        (setq nid (1+ nid))
      )
    )
  )
  (setq canh nil i 0)
  (foreach a hos
    (setq canh (cons (list (cdr (assoc (* 2 i) gan)) (angle (car a) (cadr a)) i 0)
                     (cons (list (cdr (assoc (1+ (* 2 i)) gan)) (angle (last a) (cadr (reverse a))) i 1) canh))
          i    (1+ i)
    )
  )
  (setq seen nil kq nil)
  (foreach x (mapcar 'car toado)
    (if (not (member x seen))
      (progn
        (setq comp (list x) hang (list x) seen (cons x seen))
        (while hang
          (setq u (car hang) hang (cdr hang))
          (foreach cs canh
            (if (= (car cs) u)
              (progn
                (setq y (cdr (assoc (+ (* 2 (nth 2 cs)) (- 1 (nth 3 cs))) gan)))
                (if (not (member y seen))
                  (setq seen (cons y seen) comp (cons y comp) hang (cons y hang))
                )
              )
            )
          )
        )
        (setq v0 (car comp))
        (foreach y comp
          (setq a (cdr (assoc y toado)) e (cdr (assoc v0 toado)))
          (if (or (< (car a) (car e)) (and (= (car a) (car e)) (< (cadr a) (cadr e)))) (setq v0 y))
        )
        (setq lui pi lui-c nil v v0 buoc 0 dem nil start nil)
        (while (and v (< buoc (+ 4 (* 4 n))))
          (setq best nil)
          (foreach cs canh
            (if (and (= (car cs) v) (not (equal (list (nth 2 cs) (nth 3 cs)) lui-c)))
              (progn
                (setq dl (rem (- lui (cadr cs)) (* 2.0 pi)))
                (if (< dl 0.0) (setq dl (+ dl (* 2.0 pi))))
                (if (<= dl 1e-12) (setq dl (* 2.0 pi)))
                (if (or (null best) (< dl (car best))) (setq best (list dl (nth 2 cs) (nth 3 cs))))
              )
            )
          )
          (if (and (null best) lui-c) (setq best (list 0.0 (car lui-c) (cadr lui-c))))
          (if (null best)
            (setq v nil)
            (progn
              (setq i (nth 1 best) e (nth 2 best))
              (if (null start)
                (setq start (list i e))
                (if (equal (list i e) start) (setq v nil))
              )
              (if v
                (progn
                  (setq dem   (if (assoc i dem) (subst (cons i (1+ (cdr (assoc i dem)))) (assoc i dem) dem) (cons (cons i 1) dem))
                        a     (nth i hos)
                        lui-c (list i (- 1 e))
                        lui   (if (= e 0) (angle (last a) (cadr (reverse a))) (angle (car a) (cadr a)))
                        v     (cdr (assoc (+ (* 2 i) (- 1 e)) gan))
                        buoc  (1+ buoc)
                  )
                )
              )
            )
          )
        )
        (setq mot nil)
        (foreach x dem (if (= (cdr x) 1) (setq mot (cons (nth (car x) hos) mot))))
        (if mot (setq kq (cons mot kq)))
      )
    )
  )
  kq
)

(defun gro--mk-tach-T (hos tol / dau out b bbb cat p k pts sk moi truoc c)
  (setq dau nil)
  (foreach b hos (setq dau (cons (car b) (cons (last b) dau))))
  (setq out nil)
  (foreach b hos
    (setq bbb (gro--bbox-diem b) cat nil)
    (foreach p dau
      (if (and (> (car p) (- (nth 0 bbb) tol)) (< (car p) (+ (nth 2 bbb) tol))
               (> (cadr p) (- (nth 1 bbb) tol)) (< (cadr p) (+ (nth 3 bbb) tol))
               (>= (distance p (car b)) tol) (>= (distance p (last b)) tol))
        (progn
          (setq k 0 pts b sk nil)
          (while (and (cdr pts) (null sk))
            (if (< (gro--dist-pt-seg p (car pts) (cadr pts)) tol) (setq sk k))
            (setq k (1+ k) pts (cdr pts))
          )
          (if sk (setq cat (cons (list sk (distance (nth sk b) p) p) cat)))
        )
      )
    )
    (if (null cat)
      (setq out (cons b out))
      (progn
        (setq cat   (vl-sort cat '(lambda (u v) (if (= (car u) (car v)) (< (cadr u) (cadr v)) (< (car u) (car v)))))
              moi   (list (car b))
              truoc nil
              k     0
              pts   b
        )
        (while (cdr pts)
          (foreach c cat
            (if (and (= (car c) k) (or (null truoc) (>= (distance (caddr c) truoc) tol)))
              (setq moi   (append moi (list (caddr c)))
                    out   (cons moi out)
                    moi   (list (caddr c))
                    truoc (caddr c)
              )
            )
          )
          (setq moi (append moi (list (cadr pts)))
                k   (1+ k)
                pts (cdr pts)
          )
        )
        (setq out (cons moi out))
      )
    )
  )
  out
)

(defun gro--mk-chon-ngoai (vongs bb / ngoai lo da dt vbb vlon tl)
  (setq ngoai nil da -1.0 lo nil vlon nil)
  (foreach vong vongs
    (setq vbb (gro--bbox-diem (apply 'append vong))
          dt  (* (- (nth 2 vbb) (nth 0 vbb)) (- (nth 3 vbb) (nth 1 vbb)))
    )
    (if (> dt da)
      (progn
        (if ngoai (setq lo (cons ngoai lo)))
        (setq ngoai vong da dt vlon vbb)
      )
      (setq lo (cons vong lo))
    )
  )
  (if ngoai
    (progn
      (setq tl (max 3.0 (* 0.01 (max (- (nth 2 bb) (nth 0 bb)) (- (nth 3 bb) (nth 1 bb))))))
      (if (vl-some '(lambda (u w) (> (abs (- u w)) tl)) vlon bb)
        (setq ngoai nil lo nil)
      )
    )
  )
  (list ngoai lo (length vongs) vlon)
)

(defun gro--hinh-tam-doan (net bb / bb1 cua doan-can kin hos it pts keg kq vongs)
  (setq bb1  (list (- (nth 0 bb) 1.0) (- (nth 1 bb) 1.0) (+ (nth 2 bb) 1.0) (+ (nth 3 bb) 1.0))
        cua  (vl-remove-if-not '(lambda (x) (gro--bb-giao-p (nth 2 x) bb1)) net)
        doan-can nil
        kin  nil
        hos  nil
  )
  (foreach it cua
    (setq pts (nth 4 it)
          keg (= (nth 1 it) "3-KEGAKI")
          doan-can (append (gro--diem->doan pts keg) doan-can)
    )
    (if (and (not keg) (gro--bb-chua-p bb1 (nth 2 it)))
      (if (nth 3 it)
        (setq kin (cons (list pts) kin))
        (if (= (nth 1 it) "0-KAKOU") (setq hos (cons pts hos)))
      )
    )
  )
  (setq kq nil)
  (foreach tol '(0.5 2.0)
    (if (null (car kq))
      (setq vongs (append kin (if hos (gro--mk-vong-ngoai (gro--mk-tach-T hos tol) tol) nil))
            kq    (gro--mk-chon-ngoai vongs bb)
      )
    )
  )
  (list doan-can
        (if (car kq) (gro--vong->doan (car kq)) nil)
        (mapcar '(lambda (v) (cons (gro--bbox-diem (apply 'append v)) (gro--vong->doan v))) (cadr kq))
        (if (car kq) (gro--canh-dai (gro--vong->doan (car kq))) nil)
        (list (nth 2 kq) (nth 3 kq))
  )
)

(defun gro--vong->doan (vong)
  (apply 'append (mapcar '(lambda (p) (gro--diem->doan p nil)) vong))
)

(defun gro--canh-dai (doans / ds g out x)
  (setq ds (mapcar '(lambda (d) (list (distance (list (nth 0 d) (nth 1 d)) (list (nth 2 d) (nth 3 d)))
                                       (angle (list (nth 0 d) (nth 1 d)) (list (nth 2 d) (nth 3 d)))))
                   doans)
        ds (vl-sort ds '(lambda (p r) (> (car p) (car r))))
        out nil
  )
  (foreach x ds
    (if (< (length out) 3)
      (progn
        (setq g (gro--goc-doc-xuoi (* 180.0 (/ (cadr x) pi))))
        (if (and (> (abs g) 1.0) (> (abs (- (abs g) 90.0)) 1.0)
                 (not (vl-some '(lambda (o) (< (abs (- o g)) 1.0)) out)))
          (setq out (append out (list g)))
        )
      )
    )
  )
  out
)

(defun gro--cm-tao (doans y0 y1 / G ch ds j1 j2 d hang j)
  (setq G  24
        ch (max 1e-6 (/ (- y1 y0) G))
        ds (mapcar '(lambda (d) (list (gro--cm-j0 (nth 5 d) y0 ch G) (gro--cm-j0 (nth 7 d) y0 ch G) d)) doans)
        hang nil
        j  (1- G)
  )
  (while (>= j 0)
    (setq hang (cons (mapcar 'caddr (vl-remove-if-not '(lambda (x) (and (<= (car x) j) (>= (cadr x) j))) ds)) hang)
          j    (1- j))
  )
  (list y0 ch G hang)
)

(defun gro--cm-j0 (y y0 ch G)
  (max 0 (min (1- G) (fix (/ (- y y0) ch))))
)

(defun gro--cm-j (cm y)
  (gro--cm-j0 y (nth 0 cm) (nth 1 cm) (nth 2 cm))
)

(defun gro--mk-geo (bb obs ngoai los)
  (list bb
        (gro--cm-tao obs (nth 1 bb) (nth 3 bb))
        (if ngoai (gro--cm-tao ngoai (nth 1 bb) (nth 3 bb)) nil)
        los
  )
)

(defun gro--trong-thit-p (x y geo / bb cm)
  (setq bb (nth 0 geo) cm (nth 2 geo))
  (and cm
       (> x (nth 0 bb)) (< x (nth 2 bb)) (> y (nth 1 bb)) (< y (nth 3 bb))
       (gro--chan-le-p x y (nth (gro--cm-j cm y) (nth 3 cm)))
       (not (vl-some '(lambda (l) (and (> x (nth 0 (car l))) (< x (nth 2 (car l)))
                                       (> y (nth 1 (car l))) (< y (nth 3 (car l)))
                                       (gro--chan-le-p x y (cdr l))))
                     (nth 3 geo)))
  )
)

(defun gro--dau-ds (l n / out)
  (setq out nil)
  (while (and l (> n 0)) (setq out (cons (car l) out) l (cdr l) n (1- n)))
  (reverse out)
)



(defun gro--mk-so (v) (rtos v 2 8))

(defun gro--mk-bb-str (bb)
  (strcat (gro--mk-so (nth 0 bb)) "," (gro--mk-so (nth 1 bb)) ","
          (gro--mk-so (nth 2 bb)) "," (gro--mk-so (nth 3 bb)))
)

(defun gro--dat-ma-khac-vao-hinh (kq-tk / khungs ds ct kh bb es mk fn bg cum bbc hs kq co-tam e t0)
  (setq khungs (if kq-tk (car kq-tk) nil)
        ds     nil
        kq     nil
        co-tam nil
  )
  (if (and khungs (boundp 'gro--danh-sach-chi-tiet) gro--danh-sach-chi-tiet)
    (progn
      (foreach ct gro--danh-sach-chi-tiet
        (setq kh (if (nth 6 ct) (vl-some '(lambda (k) (if (equal (nth 3 k) (nth 6 ct)) k nil)) khungs) nil))
        (if (and (numberp (nth 0 ct))
                 (or (null (nth 4 ct)) (= (nth 4 ct) ""))
                 kh (nth 4 kh) (wcmatch (nth 4 kh) "Tam don (1 hinh)*")
                 (or (nth 5 kh) (wcmatch (nth 4 kh) "*ban nghich"))
                 (setq bb (nth 13 ct))
            )
          (progn
            (setq es  (vl-remove-if-not '(lambda (x) (and (= (type x) 'ENAME) (entget x))) (nth 7 ct))
                  mk  (vl-remove-if-not '(lambda (x) (and (= (cdr (assoc 0 (entget x))) "MTEXT")
                                                          (= (strcase (cdr (assoc 8 (entget x)))) "3-KEGAKI"))) es)
                  fn  (vl-remove-if-not '(lambda (x) (= (strcase (cdr (assoc 8 (entget x)))) "2-F-NAME")) es)
                  bg  (vl-some '(lambda (x) (if (and (= (cdr (assoc 0 (entget x))) "TEXT")
                                                     (= (cdr (assoc 8 (entget x))) "0")) x nil)) es)
                  cum (append mk fn)
            )
            (if (and cum (setq bbc (gro--bb-ds-ename cum)))
              (progn
                (setq hs "")
                (foreach e cum
                  (setq hs (strcat hs (if (= hs "") "" ";") (cdr (assoc 5 (entget e)))))
                )
                (setq ds     (cons (strcat "T|" (rtos (nth 0 ct) 2 0) "|" (gro--mk-bb-str bb) "|"
                                           (gro--mk-bb-str bbc) "|"
                                           (if bg (cdr (assoc 5 (entget bg))) "") "|" hs)
                                   ds)
                      co-tam T
                )
              )
            )
          )
        )
      )
      (if co-tam
        (progn
          (foreach e gro--ds-text-khac
            (if (and (entget e) (setq bbc (gro--bbox e)))
              (setq ds (cons (strcat "V|" (gro--mk-bb-str bbc)) ds))
            )
          )
          (setq ds (reverse ds))
          (if (null (vl-symbol-value 'gro_net_dat_mk)) (gro--nap-net))
          (if (vl-symbol-value 'gro_net_dat_mk)
            (progn
              (setq t0 (gro--moc-giay))
              (setq kq (vl-catch-all-apply 'gro_net_dat_mk ds))
              (vl-catch-all-apply 'ohta_net_log
                (list "GRO" (strcat "C# gro_net_dat_mk (datmk): " (rtos (- (gro--moc-giay) t0) 2 2)
                                    " s, " (itoa (length ds)) " dong du lieu")))
              (cond
                ((vl-catch-all-error-p kq)
                 (setq kq (strcat "!!! Loi dat ma khac vao hinh (.NET): "
                                  (vl-catch-all-error-message kq) " - move thu cong."))
                )
                ((not (eq (type kq) 'STR)) (setq kq nil))
              )
            )
            (setq kq (strcat "!!! Chua dat ma khac vao hinh: GROTOOL.dll chua co ham gro_net_dat_mk"
                             " (cap nhat DLL) - move thu cong."))
          )
          (if (and kq (wcmatch kq "!!!*")) (gro--princ (strcat "\n[GRO] " kq)))
        )
      )
    )
  )
  kq
)

(defun gro--bao-cao-chu (L / s c n d h)
  (setq s "")
  (foreach c L
    (cond
      ((and (> c 31) (< c 127)) (setq s (strcat s (chr c))))
      ((< c 32) (setq s (strcat s " ")))
      (t
       (setq n c
             h ""
       )
       (repeat 4
         (setq d (rem n 16)
               h (strcat (substr "0123456789ABCDEF" (1+ d) 1) h)
               n (/ n 16)
         )
       )
       (setq s (strcat s (chr 92) "U+" h))
      )
    )
  )
  s
)

(defun gro--noi-ds (l n / s k)
  (setq s "" k 0)
  (foreach x l
    (if (< k n) (setq s (if (= s "") x (strcat s ", " x))))
    (setq k (1+ k))
  )
  (if (> k n) (strcat s ", ...") s)
)


(defun gro--bb-hcn-giao (a b / x1 y1 x2 y2)
  (if (and a b)
    (progn
      (setq x1 (max (nth 0 a) (nth 0 b))
            y1 (max (nth 1 a) (nth 1 b))
            x2 (min (nth 2 a) (nth 2 b))
            y2 (min (nth 3 a) (nth 3 b))
      )
      (if (and (< (+ x1 0.1) x2) (< (+ y1 0.1) y2))
        (list x1 y1 x2 y2)
        nil
      )
    )
    nil
  )
)

(defun gro--tg-dem-chong (khungs tids-bo-qua / n a b r)
  (setq n 0 r khungs)
  (while r
    (setq a (car r) r (cdr r))
    (foreach b r
      (if (and (not (and (member (nth 2 a) tids-bo-qua) (member (nth 2 b) tids-bo-qua)))
               (gro--bb-hcn-giao (nth 1 a) (nth 1 b)))
        (setq n (1+ n))
      )
    )
  )
  n
)

(defun gro--tach-gian-goi-cs (khungs tids-bo-qua gap max-iter / ds k tid ct es)
  (setq ds nil)
  (foreach k khungs
    (setq tid (nth 2 k)
          ct  (if (and (boundp 'gro--danh-sach-chi-tiet) gro--danh-sach-chi-tiet)
                (vl-some '(lambda (x) (if (= (nth 11 x) tid) x nil)) gro--danh-sach-chi-tiet)
              )
          es  (if ct
                (append (nth 5 ct) (if (nth 6 ct) (list (nth 6 ct)) nil) (nth 7 ct) (nth 8 ct) (nth 9 ct) (nth 10 ct))
                (append (if (nth 3 k) (list (nth 3 k)) nil) (if (nth 5 k) (apply 'append (mapcar 'cadr (nth 5 k))) nil))
              )
          ds  (cons (list tid (nth 1 k) (gro--remove-duplicates es)) ds)
    )
  )
  (gro--cs-goi "tachgian" 'gro_net_tach_gian (list (reverse ds) tids-bo-qua gap max-iter) 2)
)

(defun gro--tach-va-cham-khung-in (khungs tids-bo-qua gap max-iter
                                   / cur-khungs iter tiep-tuc n-moved tids-moved
                                     i j len-k ka kb tid-a tid-b bb-a bb-b
                                     hcn-giao area-giao max-area best-pair w-inter h-inter
                                     k-fix k-mov area-a area-b bb-m bb-f cx-m cy-m cx-f cy-f
                                     dx dy tid-m ct all-es obj-e new-bb new-poly-4
                                     new-item msg-tg kq-huong con-chong che kq-cs ds-doi m-cs)
  (setq cur-khungs   khungs
        iter         0
        tiep-tuc     T
        n-moved      0
        tids-moved   nil
        gap          (if (and gap (> gap 0.0)) gap 50.0)
        max-iter     (min 500 (max (if (and max-iter (> max-iter 0)) max-iter 20) (* 10 (length khungs))))
  )
  (setq kq-cs (gro--tach-gian-goi-cs cur-khungs tids-bo-qua gap max-iter))
  (foreach m-cs (car kq-cs)
      (setq k-mov (nth (nth 0 m-cs) cur-khungs)
            tid-m (nth 2 k-mov)
            bb-m  (nth 1 k-mov)
            dx    (nth 2 m-cs)
            dy    (nth 3 m-cs)
      )
      (if (and (boundp 'gro--danh-sach-chi-tiet) gro--danh-sach-chi-tiet)
        (setq gro--danh-sach-chi-tiet
          (mapcar
            '(lambda (c / bb-f bb-c)
               (if (= (nth 11 c) tid-m)
                 (progn
                   (setq bb-f (nth 12 c)
                         bb-c (nth 13 c)
                   )
                   (list (nth 0 c) (nth 1 c) (nth 2 c) (nth 3 c) (nth 4 c)
                         (nth 5 c) (nth 6 c) (nth 7 c) (nth 8 c) (nth 9 c)
                         (nth 10 c) (nth 11 c)
                         (if bb-f
                           (list (+ (nth 0 bb-f) dx) (+ (nth 1 bb-f) dy)
                                 (+ (nth 2 bb-f) dx) (+ (nth 3 bb-f) dy)
                           )
                           nil
                         )
                         (if bb-c
                           (list (+ (nth 0 bb-c) dx) (+ (nth 1 bb-c) dy)
                                 (+ (nth 2 bb-c) dx) (+ (nth 3 bb-c) dy)
                           )
                           nil
                         )
                   )
                 )
                 c
               )
             )
            gro--danh-sach-chi-tiet
          )
        )
      )

      (setq new-bb (list (+ (nth 0 bb-m) dx) (+ (nth 1 bb-m) dy)
                         (+ (nth 2 bb-m) dx) (+ (nth 3 bb-m) dy)
                   )
            new-poly-4 (list (list (nth 0 new-bb) (nth 1 new-bb))
                             (list (nth 2 new-bb) (nth 1 new-bb))
                             (list (nth 2 new-bb) (nth 3 new-bb))
                             (list (nth 0 new-bb) (nth 3 new-bb))
                       )
            new-item (list new-poly-4 new-bb tid-m (nth 3 k-mov) (nth 4 k-mov) (nth 5 k-mov)
                           (if (> (length k-mov) 6) (nth 6 k-mov) nil)
                     )
            cur-khungs (mapcar '(lambda (k) (if (= (nth 2 k) tid-m) new-item k)) cur-khungs)
            n-moved    (1+ n-moved)
            tids-moved (cons tid-m tids-moved)
      )
    )

  (setq con-chong (gro--tg-dem-chong cur-khungs tids-bo-qua))
  (if (> n-moved 0)
    (progn
      (setq tids-moved (gro--remove-duplicates tids-moved))
      (setq msg-tg (strcat "Tach va cham khung in: da doi " (itoa n-moved) " luot cho "
                           (itoa (length tids-moved)) " tam don."
                   )
      )
      (gro--princ (strcat "\n[GRO] " msg-tg))
    )
  )
  (if (> con-chong 0)
    (progn
      (setq msg-tg (strcat (if msg-tg (strcat msg-tg "\n") "")
                           "!!! Con " (itoa con-chong) " cap khung in chong nhau - kiem tra va tach tay."))
      (gro--princ (strcat "\n[GRO] Con " (itoa con-chong) " cap khung in chong nhau."))
    )
  )
  (list cur-khungs msg-tg)
)

(defun gro--co-tab-thong-tin ()
  (if (or (vl-symbol-value 'gro_net_thong_tin) (vl-bb-ref 'gro--net-da-nap)) T nil)
)

(defun gro--file-thong-tin (/ d)
  (setq d (getenv "TEMP"))
  (if (and d (/= d "")) (strcat (vl-string-right-trim "\\/" d) "\\gro_thong_tin.txt") nil)
)

(defun gro--gui-thong-tin (msg / kq f)
  (if (eq (type msg) 'STR)
    (vl-catch-all-apply 'ohta_net_log (list "GRO" (strcat "bao cao cuoi lenh:\n" msg)))
  )
  (cond
    ((vl-symbol-value 'gro_net_thong_tin)
     (setq kq (vl-catch-all-apply 'gro_net_thong_tin (list msg)))
     (if (and kq (not (vl-catch-all-error-p kq))) T nil)
    )
    ((and (vl-bb-ref 'gro--net-da-nap) (setq f (gro--file-thong-tin)))
     (setq kq (vl-catch-all-apply 'gro--csv-ghi-de (list f (list msg))))
     (if (and kq (not (vl-catch-all-error-p kq)))
       (progn
         (setq kq (vl-catch-all-apply 'vl-cmdf (list "_.GROTHONGTIN")))
         (if (and kq (not (vl-catch-all-error-p kq))) T nil)
       )
       nil
     )
    )
  )
)


(defun gro--moc-giay () (* 86400.0 (getvar "DATE")))

(defun gro--moc-nhom (ten / k)
  (if (setq k (vl-string-search " - " ten)) (substr ten 1 k) ten)
)

(defun gro--moc-bat-dau ()
  (setq gro--thoi-gian nil
        gro--moc-ten   nil
        gro--moc-t0    nil
        gro--moc-dau   (gro--moc-giay)
        gro--tien-do   (if (vl-symbol-value 'gro_net_tien_do) T)
  )
  (if (vl-symbol-value 'gro_net_phien_moi) (vl-catch-all-apply 'gro_net_phien_moi nil))
  (gro--moc "khoi dong")
)

(defun gro--moc (ten / t1 k a)
  (setq t1 (gro--moc-giay))
  (if (/= (gro--moc-nhom ten)
         (if (eq (type gro--moc-ten) 'STR) (gro--moc-nhom gro--moc-ten) ""))
    (vl-catch-all-apply 'ohta_net_log (list "GRO" (strcat "buoc: " ten)))
  )
  (if (and (eq (type gro--moc-ten) 'STR) (numberp gro--moc-t0))
    (progn
      (setq k (gro--moc-nhom gro--moc-ten)
            a (assoc k gro--thoi-gian)
      )
      (setq gro--thoi-gian
             (if a
               (subst (cons k (+ (cdr a) (- t1 gro--moc-t0))) a gro--thoi-gian)
               (append gro--thoi-gian (list (cons k (- t1 gro--moc-t0))))
             )
      )
    )
  )
  (setq gro--moc-ten ten
        gro--moc-t0  t1
        gro--buoc    ten
  )
  (if gro--tien-do (vl-catch-all-apply 'gro_net_tien_do (list ten)))
  (if (= ten "ket thuc") (setq gro--tien-do nil))
  ten
)

(defun gro--tat-tien-do ()
  (if gro--tien-do (vl-catch-all-apply 'gro_net_tien_do (list "")))
  (setq gro--tien-do nil)
)

(defun gro--moc-bao-cao (/ tong x s)
  (gro--moc "ket thuc")
  (if (numberp gro--moc-dau)
    (progn
      (setq tong (- (gro--moc-giay) gro--moc-dau))
      (gro--princ (strcat "\n[GRO] Thoi gian tung buoc (tong " (rtos tong 2 1) " giay):"))
      (foreach x gro--thoi-gian
        (if (>= (cdr x) 0.05)
          (progn
            (setq s (car x))
            (while (< (strlen s) 34) (setq s (strcat s " ")))
            (gro--princ (strcat "\n   " s (rtos (cdr x) 2 2) " giay"
                           (if (> tong 0.0) (strcat "  (" (rtos (* 100.0 (/ (cdr x) tong)) 2 0) "%)") "")))
          )
        )
      )
    )
  )
  (princ)
)

(defun gro--cs-dung (buoc ly-do)
  (gro--princ (strcat "\n*** [GRO .NET] Buoc " buoc " (C#) loi: " ly-do))
  (gro--princ "\n*** Ban lisp du phong da go (muc 184) -> DUNG lenh. Kiem tra GROTOOL.dll (NETRELOAD) roi chay lai.")
  (gro--alert (strcat "GRO: buoc " buoc " (C#) loi:\n" ly-do
                 "\n\nBan lisp du phong da go (muc 184).\nKiem tra GROTOOL.dll (NETRELOAD) roi chay lai."))
  (gro--bao-loi-admin (strcat "buoc " buoc " (C#) loi: " ly-do))
  (exit)
)

(defun gro--cs-goi (buoc ham args n / kq t0)
  (if (null (vl-symbol-value ham))
    (gro--cs-dung buoc (strcat "GROTOOL.dll chua co ham " (vl-symbol-name ham) " (cap nhat DLL)"))
  )
  (setq t0 (gro--moc-giay))
  (setq kq (vl-catch-all-apply ham (cons "cs" args)))
  (vl-catch-all-apply 'ohta_net_log
    (list "GRO"
          (strcat "C# " (vl-symbol-name ham) " (" buoc "): "
                  (rtos (- (gro--moc-giay) t0) 2 2) " s, "
                  (cond ((vl-catch-all-error-p kq) (strcat "LOI " (vl-catch-all-error-message kq)))
                        ((null kq) "tra nil")
                        ((listp kq) (strcat "ok, " (itoa (length kq)) " phan tu"))
                        ("ok"))
          )
    )
  )
  (cond
    ((vl-catch-all-error-p kq) (gro--cs-dung buoc (vl-catch-all-error-message kq)))
    ((null kq) (gro--cs-dung buoc "C# tra nil (xem dong lenh phia tren)"))
    ((and n (or (not (listp kq)) (/= (length kq) n))) (gro--cs-dung buoc "ket qua sai dang"))
  )
  kq
)

(defun gro--bao-loi-admin (loi / kq d f)
  (setq kq (vl-catch-all-apply 'ohta_net_bug_auto (list "GRO" loi)))
  (if (vl-catch-all-error-p kq)
    (progn
      (setq d (getenv "TEMP"))
      (if (and d (/= d ""))
        (progn
          (setq f (strcat (vl-string-right-trim "\\/" d) "\\ohta_bug_auto.txt"))
          (setq kq (vl-catch-all-apply 'gro--csv-ghi-de (list f (list "GRO" loi))))
          (if (not (vl-catch-all-error-p kq))
            (vl-catch-all-apply 'vla-sendcommand
              (list (vla-get-activedocument (vlax-get-acad-object)) "OHTABUGAUTO ")
            )
          )
        )
      )
    )
  )
  (princ)
)

(defun c:grochay (/ *error* ss ss-xln nss e codes fld dlg mk-code element pt h T= Q= M= 
              V= vT Tt Mf Zf p-bango ename-mk fn-dong fn-ok dg j n-sel n-text n-mtxt 
              n-bo bo-vd don default-don filecsv csv-line csv-loi csv-cu old-cmdecho 
              undo-started style style-bg style-loi dst err-t err-q made-bg made-mk 
              made-fn msg msg-tt notes cands hmax kq tagged nguong cach-chon so-hang ghep 
              bang mocoi dongphu slkq th slist k n-tam n-tach th1 th2 th3 th4 vd-th4 
              vd-tnghi dem-hang ssv vungs khungs khungs-goc khungs-ten khungs-pham-vi 
              nhoms n-plbo ngoai i n-daura bango mk-day tin-vung ebb pl-lydo n-giao 
              san-ds ma-1 ma-ds kq-ma bb-lv kq-ten da-zoom cum khoi khois bango-dau 
              n-cum huong bb-dp cpls cpl-stt cpl-p n-cpl vt-tren vt-duoi vt-trai 
              vt-phai vt-cot vt-chua-sach vt-loi vd-chua-sach kq-tk kq-dx unmatched-notes no-shape-p
              cur-role cur-primary cur-note cur-flags xd-role xd-pri xd-nt xd-fl has-gyaku gcs gro--gc-gan
              sl p c v u lx-lay 
              lx-k lx-g lx-t lx-0 lx-ds lx-st cum-khois-map vungs-tk raw-tam-list
              ss-goc-info gro--danh-sach-bango-ents gro--danh-sach-ten-bv-ents bb-tong-bv dx-chup dy-chup ssv-left kq-chup
              xep-cum all-codes-cum fld-all-cum v-cum nhom-cum bb-goc-xep kq-xep msg-xep-cum
              tids-da-xep kq-tg msg-tach-gian kq-mir msg-mir msg-mk msg-kc ds-sht msg-sht gro--ds-text-khac n-khung0 gro--ds-cat vung-truoc gro--dich-tach gro--bango-dich gro--ds-khung-bo gro--hop-khung-bo i-dr
             )
  (defun *error* (m) 
    (vl-catch-all-apply 'ohta_net_log (list "GRO" (strcat "GROCHAY dung: " (vl-princ-to-string m))))
    (gro--tat-tien-do)
    (if filecsv 
      (progn 
        (close filecsv)
        (setq filecsv nil)
      )
    )
    (if undo-started 
      (vla-endundomark (vla-get-activedocument (vlax-get-acad-object)))
    )
    (if old-cmdecho 
      (setvar "CMDECHO" old-cmdecho)
    )
    (if (and m (not (wcmatch (strcase m) "*BREAK,*CANCEL*,*EXIT*"))) 
      (progn 
        (gro--princ (strcat "\nLoi: " m))
        (gro--princ 
          (strcat "\n   (dang o buoc: " 
                  (cond ((eq (type gro--buoc) 'STR) gro--buoc) ("?"))
                  ")"
          )
        )
        (gro--bao-loi-admin
          (strcat m " (buoc: " (cond ((eq (type gro--buoc) 'STR) gro--buoc) ("?")) ")")
        )
      )
    )
    (princ)
  )

  (vl-catch-all-apply 'ohta_net_log (list "GRO" "GROCHAY bat dau"))
  (gro--moc-bat-dau)
  (if (= 0 (getvar "DWGTITLED"))
    (progn
      (setq msg (strcat "BAN VE CHUA LUU\n\n"
                        "GRO ghi file CSV / PDF canh file ban ve, nen can luu ban ve truoc.\n"
                        "Hay luu ban ve (Ctrl+S) roi chay lai GRO."))
      (gro--princ (strcat "\n" msg))
      (gro--alert msg)
      (exit)
    )
  )
  (setq old-cmdecho (getvar "CMDECHO")
        gro--buoc   "khoi dong"
        dst         '(0.6 0.8 1.0 1.2 1.6 2.3 3.2 4.5 6.0 9.0 12.0 16.0 19.0)
        gro--xln-danh-sach-chua-doi nil
        gro--xln-ket-qua            nil
        gro--loi-khong-kakou        nil
        gro--hinh-loi-khung         nil
  )
  (setq ss-old-ckc (ssget "X" '((8 . "CANH_BAO_KHUNG_CAT"))))
  (if ss-old-ckc 
    (progn 
      (setq i-ckc 0)
      (while (< i-ckc (sslength ss-old-ckc)) 
        (entdel (ssname ss-old-ckc i-ckc))
        (setq i-ckc (1+ i-ckc))
      )
    )
  )

  (setq gro--buoc "khoi dong: mo thu file CSV")
  (setq don         (vl-string-right-trim "- S A s a . d f x g w" 
                                          (getvar "DWGNAME")
                    )
        default-don (strcat (getvar "DWGPREFIX") don ".csv")
        filecsv     (open default-don "a")
  )
  (if (null filecsv) 
    (progn 
      (setq msg (if (findfile default-don) 
                  (strcat "KHONG GHI DUOC FILE CSV\n\n" 
                          "File dang bi MO boi chuong trinh khac" " - thuong la Excel.\n" 
                          "Hay DONG file CSV do lai, roi chay lai lenh GRO.\n\n" default-don
                  )
                  (strcat "KHONG TAO DUOC FILE CSV\n\n" 
                          "Khong co quyen ghi vao thu muc, hoac duong dan" 
                          " khong ton tai.\n" "Kiem tra lai thu muc chua ban ve.\n\n" 
                          default-don
                  )
                )
      )
      (gro--princ (strcat "\n" msg))
      (gro--alert msg)
      (exit)
    )
  )
  (close filecsv)
  (setq filecsv nil)

  (setq gro--buoc         "khoi dong: doc cai dat (registry)"
        gro--use-in-pdf    (gro--reg-read-bool "use_in_pdf" nil)
        gro--use-tao-khung (gro--reg-read-bool "use_tao_khung" T)
        gro--use-vung      (gro--reg-read-bool "use_vung" nil)
        gro--use-xln       (gro--reg-read-bool "use_xln" T)
        gro--xln-auto-dim  (gro--reg-read-bool "auto_dim" T)
        gro--use-xep-cum   (gro--reg-read-bool "use_xep_cum" T)
        gro--use-dat-mk    (gro--reg-read-bool "use_dat_mk" T)
  )
  (setq gro--buoc "khoi dong: nap GROTOOL.dll")
  (gro--nap-net)
  (setq dlg (gro--tham-so-chay))
  (if (null dlg) 
    (progn 
      (if (and (ssgetfirst) (cadr (ssgetfirst))) 
        (gro--princ "\nDa SELECT nhom net tren ban ve de xu ly. Chay lai lenh GRO khi muon tiep tuc.")
        (gro--princ "\nKet thuc: bam Cancel hoac khong mo duoc hop thoai.")
      )
      (if old-cmdecho (setvar "CMDECHO" old-cmdecho))
    )
    (progn 
      (setq bango              1
            mk-code            nil
            gro--use-vung      (nth 0 dlg)
            gro--layer-vung    (nth 1 dlg)
            gro--layer-khung   (nth 2 dlg)
            gro--use-in-pdf    (nth 3 dlg)
            gro--use-xln       (nth 4 dlg)
            gro--layer-xln     (nth 5 dlg)
            gro--xln-auto-dim  (nth 6 dlg)
            gro--mau-dim-xln   (nth 7 dlg)
            gro--use-tao-khung (nth 8 dlg)
      )
      (if (> (length dlg) 9)
        (setq gro--use-xep-cum (nth 9 dlg)
              gro--use-dat-mk  (nth 10 dlg)
        )
      )
      (if (and gro--use-xln gro--layer-xln)
        (gro--reg-write-str "layer_xln" gro--layer-xln)
      )

      (gro--moc "chon doi tuong")
      (setq khungs     nil
            khungs-goc nil
            vungs      nil
            n-plbo     0
            gro--danh-sach-bango-ents  nil
            gro--danh-sach-ten-bv-ents nil
            ssv-left                   nil
      
            xep-cum                    nil
            msg-xep-cum                nil
            kq-mir                     nil
            msg-mir                    nil
            msg-mk                     nil)
      (gro--xoa-ban-chup-cu)
      (gro--tat-plot-cac-layer-canh-bao)
      (sssetfirst nil nil)
      (if gro--use-tao-khung 
        (gro--princ 
          (strcat "\n[TU DONG TAO KHUNG TAM DANG BAT] Chon cac KHUNG BAO pham vi (neu co)" 
                  "\n  hoac bam ENTER de quet chon truc tiep tren ban ve:"
          )
        )
        (gro--princ 
          (strcat "\nChon cac KHUNG BAO (polyline kin 4 dinh, layer " 
                  gro--layer-khung
                  ")" 
                  "\n  hoac bam ENTER de quet chon text thu cong:"
          )
        )
      )
      (setq ssv (ssget 
                  (list '(-4 . "<OR") 
                        '(0 . "LWPOLYLINE")
                        '(0 . "POLYLINE")
                        '(-4 . "OR>")
                        (cons 8 gro--layer-khung)
                  )
                )
      )
      (if ssv 
        (progn 
          (setq kq      (gro--doc-vung ssv T)
                khungs  (nth 0 kq)
                n-plbo  (nth 1 kq)
                pl-lydo (nth 2 kq)
          )
          (if (null khungs) 
            (progn 
              (gro--princ "\nKhong nhan duoc khung bao nao: can polyline KIN co DUNG 4 dinh.")
              (gro--in-pl-bo pl-lydo T)
              (exit)
            )
          )
          (setq khungs     (gro--sap-vung khungs 1.0)
                khungs-goc khungs
          )
          (setq i-dr 0)
          (while (< i-dr (sslength ssv))
            (gro--gan-dau-ra (ssname ssv i-dr))
            (setq i-dr (1+ i-dr))
          )
          (setvar "CMDECHO" 0)
          (setq bb-lv   (gro--bbox-gop (mapcar 'cadr khungs))
                da-zoom (gro--zoom-vung bb-lv)
          )
          (if da-zoom 
            (gro--princ "\nDa zoom cho thay het vung lam viec.")
            (gro--princ 
              (strcat "\n*** Khong zoom duoc cho thay het vung lam viec." 
                      "\n    Quet bang cua so man hinh nen CO THE THIEU text."
                      "\n    Tu zoom thay het roi chay lai."
              )
            )
          )
          (setq ss (gro--quet-cp khungs))
          (if (null ss) 
            (progn 
              (gro--princ "\nKhong tim thay TEXT/MTEXT nao trong cac khung bao.")
              (exit)
            )
          )
          (gro--princ 
            (strcat "\nDa nhan " 
                    (itoa (length khungs))
                    " khung bao; quet duoc "
                    (itoa (sslength ss))
                    " text ben trong."
            )
          )
          (gro--in-pl-bo pl-lydo T)
          (if gro--use-vung
            (setq vungs      (gro--tim-vung gro--layer-vung khungs)
                  vung-truoc T
            )
          )
          (setq n-khung0 (gro--khung-ve-layer0 ssv khungs gro--layer-xln))
          (if (> n-khung0 0)
            (gro--princ (strcat "\nDa doi " (itoa n-khung0) " khung bao / khung net dut sang layer 0."))
          )
        )
        (progn 
          (if gro--use-tao-khung 
            (gro--princ "\n[Tu dong tao khung] Quet chon cac ghi chu (hoac bam ENTER de lay tat ca tren ban ve):")
            (gro--princ "\nChon cac ghi chu (TEXT/MTEXT co ghi do day):")
          )
          (setq ss (ssget 
                     '((-4 . "<OR")
                       (0 . "TEXT")
                       (0 . "MTEXT")
                       (-4 . "OR>")
                      )
                   )
          )
          (if (and (null ss) gro--use-tao-khung) 
            (setq ss (ssget "X" '((-4 . "<OR") (0 . "TEXT") (0 . "MTEXT") (-4 . "OR>"))))
          )
          (if (null ss) 
            (progn 
              (gro--princ "\nKhong chon duoc TEXT/MTEXT nao.")
              (exit)
            )
          )
        )
      )

      (if gro--use-xln
        (progn
          (gro--moc "overkill truoc")
          (gro--princ
            (strcat "\n[Xu ly net] OVERKILL theo nhom (loai + layer + mau + kieu net): da xoa/gop "
                    (itoa (gro--overkill-nhom
                            (if khungs
                              (gro--quet-cp-layer khungs gro--layer-xln)
                              (ssget "X" (list (cons 8 gro--layer-xln) '(-4 . "<NOT") '(-3 ("GRO_CHUP_COPY")) '(-4 . "NOT>")))
                            )
                          )
                    )
                    " net trung."
            )
          )
        )
      )
      (setq ss-goc-info (gro--thu-thap-ss-goc khungs-goc))
      (setq kq-chup (gro--tao-ban-chup-raw ss-goc-info khungs-goc ssv ss))
      (setq dx-chup   (nth 0 kq-chup)
            dy-chup   (nth 1 kq-chup)
            ssv-left  (nth 2 kq-chup)
      )

      (gro--moc "xu ly net (3b)")
      (if gro--use-xln 
        (progn 
          (gro--princ 
            (strcat "\n[Xu ly net] Dang quet chuyen layer net tren layer goc trong cac khung bao: " 
                    gro--layer-xln
                    "..."
            )
          )
          (setq ss-xln (if khungs 
                         (gro--quet-cp-layer khungs gro--layer-xln)
                         (ssget "X" (list (cons 8 gro--layer-xln) '(-4 . "<NOT") '(-3 ("GRO_CHUP_COPY")) '(-4 . "NOT>")))
                       )
          )
          (if (and ss-xln (> (sslength ss-xln) 0)) 
            (setq gro--xln-ket-qua (gro--xu-ly-net gro--layer-xln ss-xln T 
                                                   gro--xln-auto-dim gro--mau-dim-xln
                                   )
            )
            (progn 
              (setq gro--xln-ket-qua (list gro--layer-xln 0 0 0 0 nil 
                                           "Khong tim thay"
                                     )
                    gro--xln-danh-sach-chua-doi nil
              )
              (gro--princ 
                (strcat 
                  "\n[Xu ly net] Khong tim thay doi tuong nao tren layer \""
                  gro--layer-xln
                  "\" ben trong cac khung bao."
                )
              )
            )
          )
          (sssetfirst nil nil)
        )
        (setq gro--xln-ket-qua            nil
              gro--xln-danh-sach-chua-doi nil
        )
      )
      (if gro--use-vung 
        (progn 
          (if (not vung-truoc) (setq vungs (gro--tim-vung gro--layer-vung khungs)))
          (if (null vungs) 
            (gro--princ 
              (strcat "\n*** Khong tim thay VUNG nao (polyline kin tu 3 dinh tren layer " 
                      gro--layer-vung
                      (if khungs " va co cham khung bao" "")
                      ") -> danh so theo hang."
              )
            )
            (gro--princ 
              (strcat "\nTim thay " 
                      (itoa (length vungs))
                      " vung tren layer "
                      gro--layer-vung
                      "."
              )
            )
          )
          (if (and gro--vung-bo (> gro--vung-bo 0)) 
            (gro--princ 
              (strcat "\n   (" 
                      (itoa gro--vung-bo)
                      " vung tren layer do bi bo vi khong cham khung bao nao)"
              )
            )
          )
        )
      )
      (gro--moc "doc phan loai text (4)")
      (setq bg--saw-esc   nil
            bg--uni-thieu nil
      )
      (setq nss      0
            notes    nil
            cands    nil
            hmax     0.0
            n-sel    0
            n-text   0
            n-mtxt   0
            n-bo     0
            n-daura  0
            bo-vd    nil
            vd-tnghi nil
            cpls     nil
            n-giao   0
            san-ds   nil
      )
      (while (setq e (ssname ss nss)) 
        (setq codes (bg--ent-codes e)
              h     (cdr (assoc 40 (entget e)))
              pt    (cdr (assoc 10 (entget e)))
              ebb   (gro--bbox e)
        )
        (if (or (gro--layer-dau-ra-p e) (gro--giay-p (entget e))) 
          (setq n-daura (1+ n-daura))
          (if 
            (or (null khungs) 
                (gro--vung-cua pt ebb khungs)
            )
            (progn 
              (setq n-sel (1+ n-sel))
              (if (and khungs (null (gro--vung-chua pt khungs))) 
                (setq n-giao (1+ n-giao))
              )
              (if (setq ma-1 (gro--ma-tu-codes codes)) 
                (setq san-ds (cons 
                               (cons 
                                 (if khungs 
                                   (gro--vung-cua pt ebb khungs)
                                   0
                                 )
                                 ma-1
                               )
                               san-ds
                             )
                )
              )
              (if (= "MTEXT" (cdr (assoc 0 (entget e)))) 
                (setq n-mtxt (1+ n-mtxt))
                (setq n-text (1+ n-text))
              )
              (cond 
                ((gro--tim-day (bg--so-ascii codes))
                 (setq notes (cons (list nss pt h codes ebb e) notes))
                 (if (> h hmax) (setq hmax h))
                )
                ((gro--tim-sl (bg--so-ascii codes))
                 (setq cands (cons (list nss pt h codes ebb e) cands))
                 (if (> h hmax) (setq hmax h))
                )
                (t
                 (setq n-bo (1+ n-bo))
                 (if (gro--gc-ghi-chu-ma-p codes e) (setq gcs (cons (list nss pt h codes ebb e) gcs)))
                 (if 
                   (or (member 116 codes) 
                       (member 65364 codes)
                       (member 84 codes)
                       (member 65332 codes)
                   )
                   (if (< (length vd-tnghi) 5) 
                     (setq vd-tnghi (cons (bg--codes-str codes) vd-tnghi))
                   )
                   (if (< (length bo-vd) 3) 
                     (setq bo-vd (cons 
                                   (strcat (cdr (assoc 0 (entget e))) 
                                           " ["
                                           (bg--codes-str codes)
                                           "]"
                                   )
                                   bo-vd
                                 )
                     )
                   )
                 )
                )
              )
              (if 
                (and (gro--co-cpl-p codes) 
                     (not (gro--tim-day (bg--so-ascii codes)))
                )
                (setq cpls (cons (gro--bbox e) cpls))
              )
            )
          )
        )
        (setq nss (1+ nss))
      )
      (setq notes (reverse notes)
            cands (reverse cands)
      )
      (if (<= hmax 0.0) (setq hmax 1.0))

      (if (null notes) 
        (progn 
          (gro--princ "\nKhong tim thay ghi chu nao co mau \"t=\".")
          (if vd-tnghi 
            (progn 
              (gro--princ "\n!!! Nhung co doi tuong chua chu t/T ma khong khop mau \"t=\":")
              (foreach v (reverse vd-tnghi) (gro--princ (strcat "\n   [" v "]")))
            )
          )
          (exit)
        )
      )

      (gro--moc "ma khac + ghep so luong (4b)")
      (setq ma-ds nil)
      (foreach p 
        (if khungs 
          (gro--ds-chi-so (length khungs))
          '(0)
        )
        (if (gro--khung-co-ghi-chu-p p notes khungs) 
          (setq ma-ds (cons (cons p (cdr (assoc p san-ds))) ma-ds))
        )
      )
      (setq ma-ds (reverse ma-ds)
            kq-ma (gro--chot-ma-khac ma-ds)
      )
      (if (> (length (nth 2 kq-ma)) 1) 
        (progn 
          (gro--princ "\n*** DUNG: cac khung bao cho ra HAI MA KHAC NHAU:")
          (foreach p ma-ds 
            (gro--princ 
              (strcat "\n    khung " 
                      (itoa (1+ (car p)))
                      ": "
                      (cond ((cdr p)) ("<khong doc duoc>"))
              )
            )
          )
          (gro--princ "\n    Mot lan chay chi dung duoc MOT ma khac.")
          (gro--princ "\n    Tach ban ve ra chay rieng, hoac sua lai dong ten khach.")
          (gro--alert "Cac khung bao cho ra hai ma khac nhau - da dung lai.\nXem dong lenh de biet khung nao ra ma gi.")
          (exit)
        )
      )
      (if (nth 0 kq-ma) 
        (progn 
          (gro--princ (strcat "\nMa khac TU NHAN DIEN: " (nth 0 kq-ma)))
          (setq mk-code (nth 0 kq-ma))
        )
        (progn 
          (gro--princ "\n*** Khong nhan dien duoc ma khac: khong tim thay dong nao")
          (gro--princ "\n    vua co chu \"\U+5165\"/\"san\" vua co ten hang da biet.")
          (if bg--uni-thieu 
            (progn 
              (gro--princ "\n    CO THE do THIEU KY TU trong bg--uni-tbl: tren may ma chuoi")
              (gro--princ "\n    la byte CP932, ky tu khong co trong bang bi doi thanh \"?\"")
              (gro--princ "\n    ngay tu khau doc nen khong con khop duoc voi mau nao.")
              (gro--princ "\n    Xem dong \"Canh bao: co ky tu CP932...\" o cuoi bao cao.")
            )
          )
          (setq mk-code (gro--hoi-ma-khac 
                          (if gro--mk-code gro--mk-code (car (gro--mk-list)))
                        )
          )
        )
      )
      (setq gro--mk-code mk-code)
      (if (nth 1 kq-ma) 
        (progn 
          (gro--princ 
            (strcat "\n*** THIEU ma khac o " 
                    (itoa (length (nth 1 kq-ma)))
                    "/"
                    (itoa (length ma-ds))
                    " khung bao:"
            )
          )
          (foreach p (nth 1 kq-ma) 
            (gro--princ (strcat " khung " (itoa (1+ p))))
          )
          (gro--princ 
            (strcat "\n    Dang dung ma \"" mk-code "\" cho TAT CA cac khung.")
          )
        )
      )

      (setq ghep  (gro--ghep-sl notes cands hmax khungs)
            bang  (nth 0 ghep)
            mocoi (nth 1 ghep)
      )
      (setq ghep  (gro--gop-cap-dong-doi-xung notes bang khungs)
            notes (nth 0 ghep)
            bang  (nth 1 ghep)
      )
      (setq gro--gc-gan (gro--gc-gan-vao (reverse gcs) notes bang))
      (if gro--gc-gan
        (gro--princ (strcat "\nGop " (itoa (length gro--gc-gan)) " text ghi chu tach roi vao text thong tin."))
      )
      (setq gro--loi-trung-sl (gro--kiem-tra-trung-loai-sl notes bang))
      (if gro--loi-trung-sl
        (gro--bao-canh-bao-trung-sl gro--loi-trung-sl)
      )

      (setq mk-day (gro--ma-khac-dau mk-code don))
      (gro--princ (strcat "\nMa khac se tao: " mk-day "-<so>"))
      (if (= mk-day mk-code) 
        (gro--princ 
          (strcat "\n  Luu y: ten ban ve khong co doan so o cuoi" 
                  " -> ma khac KHONG co doan giua."
          )
        )
      )

      (setq khungs-pham-vi (if khungs-goc 
                             khungs-goc
                             (if bb-lv (list (list nil bb-lv)) nil)
                           )
      )

      (gro--moc "cap doi xung thieu hinh (4d)")
      (setq kq-dx (gro--xu-ly-cap-doi-xung-thieu-hinh notes bang gro--layer-xln khungs-pham-vi 800.0)
            notes (nth 0 kq-dx)
            bang  (nth 1 kq-dx)
            unmatched-notes (nth 2 kq-dx)
      )

      (gro--moc "sap xep theo khung/vung")
      (setq nhoms (gro--nhom-vung khungs vungs))
      (if nhoms 
        (progn 
          (setq kq        (gro--sap-theo-vung notes nhoms hmax)
                tagged    (nth 0 kq)
                ngoai     (nth 1 kq)
                tin-vung  (nth 2 kq)
                nguong    0.0
                cach-chon "theo-khung/vung"
                so-hang   (length nhoms)
          )
        )
        (setq kq        (gro--sap-xep notes hmax)
              tagged    (nth 0 kq)
              nguong    (nth 1 kq)
              cach-chon (nth 2 kq)
              so-hang   (nth 3 kq)
        )
      )

      (gro--moc "zoom truoc dat bango (5b)")
      (setvar "CMDECHO" 0)
      (if (not da-zoom)
        (setq bb-lv (gro--bbox-gop (mapcar 'gro--it-bbox (append notes cands))))
      )
      (if (gro--zoom-vung bb-lv)
        (gro--princ "\nDa zoom cho thay het vung lam viec (de do vat can dung).")
        (gro--princ
          (strcat "\n*** Khong zoom duoc cho thay het vung lam viec."
                  "\n    Khau DAT bango do vat can bang cua so man hinh, nen bango"
                  "\n    co the de len hinh. Tu zoom thay het roi chay lai neu can."
          )
        )
      )

      (gro--moc "chuan bi tao bango (6)")
      (vla-startundomark (vla-get-activedocument (vlax-get-acad-object)))
      (setq undo-started T)
      (setvar "CMDECHO" 0)

      (setq style (if (tblsearch "STYLE" "Text") 
                    "Text"
                    (getvar "TEXTSTYLE")
                  )
      )

      (gro--moc "tao kieu chu bango")
      (setq style-bg (gro--bao-dam-style))
      (if (not (eq (type style-bg) 'STR)) 
        (progn 
          (if style-bg 
            (gro--princ "\n*** gro--bao-dam-style tra ve gia tri KHONG phai chuoi - bo qua.")
          )
          (setq style-bg (getvar "TEXTSTYLE"))
        )
      )
      (if (not (eq (type style-bg) 'STR)) (setq style-bg "Standard"))

      (setq csv-line     nil
            err-t        nil
            err-q        nil
            made-bg      0
            style-loi    0
            made-mk      0
            made-fn      0
            n-tam        0
            n-tach       0
            th1          0
            th2          0
            th3          0
            th4          0
            vd-th4       nil
            dem-hang     nil
            vt-tren      0
            vt-duoi      0
            vt-trai      0
            vt-phai      0
            vt-cot       0
            vt-chua-sach 0
            vt-loi       0
            vd-chua-sach nil
            n-cpl        0
      )

      (gro--moc "gan tam CPL")
      (setq cpl-stt (gro--ghi-chu-cpl (gro--cpl-ds tagged bang) cpls))
      (setq cum-khois-map nil)

      (foreach element tagged 
        (setq element   (cdr element)
              pt        (gro--it-pt element)
              h         (gro--it-h element)
              codes     (bg--so-ascii (gro--it-codes element))
              fld       (gro--fields (gro--it-codes element))
              T=        (nth 0 fld)
              M=        (nth 1 fld)
              vT        (atof T=)
              dongphu   (gro--sl-cua (gro--it-stt element) bang)
              V=        (nth 2 (gro--fields (apply 'append (cons (gro--it-codes element)
                                                 (mapcar '(lambda (x) (cons 32 (gro--it-codes x)))
                                                         (append (gro--gc-cua (gro--it-stt element)) dongphu))))))
              slkq      (gro--so-luong codes dongphu)
              th        (nth 0 slkq)
              slist     (nth 1 slkq)
              k         0
              khois     nil
              bango-dau bango
              cum       (gro--cum element dongphu)
              cpl-p     (or (gro--co-cpl-p (gro--it-codes element)) 
                            (member (gro--it-stt element) cpl-stt)
                        )
              bb-dp     (if dongphu (gro--bbox-gop (mapcar 'gro--it-bbox dongphu)))
              bb-dp     (if bb-dp bb-dp cum)
        )
        (if cpl-p (setq M= (gro--vl-cpl)))
        (cond 
          ((= th 1) (setq th1 (1+ th1)))
          ((= th 2) (setq th2 (1+ th2)))
          ((= th 3) (setq th3 (1+ th3)))
          (t
           (setq th4 (1+ th4))
           (if (< (length vd-th4) 5) 
             (setq vd-th4 (cons (bg--codes-str (gro--it-codes element)) vd-th4))
           )
          )
        )
        (if (> (length slist) 1) (setq n-tach (1+ n-tach)))
        (if (and dongphu (gro--tim-sl codes)) 
          (gro--princ 
            (strcat "\nCanh bao: ghi chu co ca dong so luong rieng lan ky tu dem" 
                    " tren chinh no, da uu tien dong rieng -> ["
                    (bg--codes-str (gro--it-codes element))
                    "]"
            )
          )
        )

        (setq no-shape-p (and unmatched-notes (member (gro--it-stt element) (mapcar 'gro--it-stt unmatched-notes)))
              has-gyaku  (or (equal (gro--it-loai-sl element) "GYAKUZU")
                             (vl-some '(lambda (d) (equal (gro--it-loai-sl d) "GYAKUZU")) dongphu)
                             (gro--dong-chung-p (gro--it-codes element))
                             (vl-some '(lambda (d) (gro--dong-chung-p (gro--it-codes d))) dongphu)
                         )
              cur-note   (gro--ghi-chu-xdata element dongphu)
        )

        (foreach sl slist 
          (setq Q=        (if sl (itoa sl) "")
                n-tam     (1+ n-tam)
                gro--buoc (gro--moc (strcat "tao entity - bango " (rtos bango 2 0)))
                cur-role  (if has-gyaku
                            (if (= k 0) "HONZU" "GYAKUZU")
                            ""
                          )
                cur-primary (if (equal cur-role "GYAKUZU") (rtos bango-dau 2 0) "")
                cur-flags   (if no-shape-p "NO_SHAPE" "")
          )

          (setq p-bango (polar (polar pt 4.71239 (+ h 30 (* k (gro--buoc-tam h)))) 
                               0
                               (* 2 h)
                        )
                khoi    nil
          )
          (if 
            (entmake 
              (list (cons 0 "TEXT") 
                    (cons 1 (rtos bango 2 0))
                    (cons 10 p-bango)
                    (cons 40 (* h 1.5))
                    (cons 50 0.0)
                    (cons 72 0)
                    (cons 73 0)
                    (cons 7 style-bg)
                    (cons 62 1)
                    (cons 8 "0")
              )
            )
            (progn 
              (setq made-bg (1+ made-bg)
                    khoi    (cons (entlast) khoi)
                    gro--danh-sach-bango-ents (cons (entlast) gro--danh-sach-bango-ents)
                    gro--bango-dich (cons (cons (entlast) (gro--dich-tach-cua (gro--it-stt element))) gro--bango-dich)
              )
              (if (not (gro--dat-style (entlast) style-bg)) 
                (setq style-loi (1+ style-loi))
              )
              (regapp "GRO_METADATA")
              (setq xd-role cur-role
                    xd-pri  cur-primary
                    xd-nt   (if cur-note cur-note "")
                    xd-fl   (if cur-flags cur-flags "")
              )
              (entmod (append (entget (entlast))
                              (list (list -3 (list "GRO_METADATA"
                                                   (cons 1000 xd-role)
                                                   (cons 1000 xd-pri)
                                                   (cons 1000 xd-nt)
                                                   (cons 1000 xd-fl)
                                            )
                                    )
                              )
                      )
              )
            )
          )

          (if 
            (entmake 
              (list (cons 0 "MTEXT") 
                    (cons 100 "AcDbEntity")
                    (cons 8 "3-KEGAKI")
                    (cons 100 "AcDbMText")
                    (cons 10 p-bango)
                    (cons 40 10.0)
                    (cons 50 0.0)
                    (cons 71 1)
                    (cons 1 (strcat mk-day "-" (rtos bango 2 0)))
              )
            )
            (setq made-mk  (1+ made-mk)
                  ename-mk (entlast)
                  khoi     (cons (entlast) khoi)
            )
            (setq ename-mk nil)
          )

          (if (>= (+ vT 1e-6) 4.5) 
            (setq Mf "SS400"
                  Zf "SS400"
            )
            (setq Mf "SPHC"
                  Zf "SPC"
            )
          )
          (if cpl-p 
            (setq Mf    (gro--vl-cpl)
                  Zf    (gro--vl-cpl-z)
                  n-cpl (1+ n-cpl)
            )
          )
          (setq Tt (fn--fmt-t vT))
          (setq fn-dong (list (strcat "N=" don "-" (rtos bango 2 0)) 
                              (strcat "M=" Mf)
                              (strcat "T=" Tt)
                              (strcat "Q=" Q=)
                        )
          )
          (if (or (= V= "m") (= V= "*")) 
            (setq fn-dong (append fn-dong (list "V=")))
          )
          (setq fn-dong (append fn-dong (list (strcat "Z=" Zf)))
                fn-ok   T
                j       0
          )
          (foreach dg fn-dong 
            (if 
              (not 
                (entmake 
                  (list (cons 0 "TEXT") 
                        (cons 8 "2-F-NAME")
                        (cons 10 
                              (polar p-bango 
                                     4.71239
                                     (+ (gro--fname-cao) 
                                        (* j (gro--fname-dong))
                                     )
                              )
                        )
                        (cons 40 (gro--fname-cao))
                        (cons 50 0.0)
                        (cons 72 0)
                        (cons 73 0)
                        (cons 7 style)
                        (cons 1 dg)
                  )
                )
              )
              (setq fn-ok nil)
              (setq khoi (cons (entlast) khoi))
            )
            (setq j (1+ j))
          )
          (if fn-ok (setq made-fn (1+ made-fn)))

          (setq khois (cons khoi khois))
          (setq raw-tam-list (cons (list bango T= Q= M= (gro--it-stt element) (gro--it-la-tam-be-p element dongphu) khoi) raw-tam-list))

          (setq csv-line (cons 
                           (if (or (= V= "m") (= V= "k") (= V= "*")) 
                             (strcat don 
                                     "-"
                                     (rtos bango 2 0)
                                     ","
                                     Q=
                                     ","
                                     M=
                                     ","
                                     T=
                                     ","
                                     don
                                     "-,"
                                     V=
                             )
                             (strcat don 
                                     "-"
                                     (rtos bango 2 0)
                                     ","
                                     Q=
                                     ","
                                     M=
                                     ","
                                     T=
                                     ","
                                     don
                                     "-,"
                             )
                           )
                           csv-line
                         )
          )

          (if (not (fn--member-num vT dst)) 
            (progn 
              (setq err-t (cons (strcat mk-day "-" (rtos bango 2 0) " T=" T=) 
                                err-t
                          )
              )
              (if ename-mk (fn--set-color ename-mk 2))
            )
          )
          (if (or (= Q= "") (/= (atof Q=) (float (atoi Q=)))) 
            (progn 
              (setq err-q (cons (strcat mk-day "-" (rtos bango 2 0) " Q=" Q=) 
                                err-q
                          )
              )
              (if ename-mk (fn--set-color ename-mk 4))
            )
          )

          (setq bango (1+ bango)
                k     (1+ k)
          )
        )

        (setq khois (reverse khois))
        (if (= (length khois) 1) (setq bb-dp cum))
        (if (and gro--dbg-vc (> gro--dbg-vc 0)) 
          (gro--princ 
            (strcat "\n== DBG bango " 
                    (rtos bango-dau 2 0)
                    ".."
                    (rtos (1- bango) 2 0)
                    " ["
                    (bg--codes-str (gro--it-codes element))
                    "]"
            )
          )
        )
        (gro--moc (strcat "dat vi tri - bango " (rtos bango-dau 2 0)))
        (setq huong (gro--dat-cot 
                      khois
                      cum
                      (if bb-dp (/ (+ (nth 1 bb-dp) (nth 3 bb-dp)) 2.0))
                      h
                      (mapcar 'gro--it-ename (cons element dongphu))
                    )
              n-cum (length khois)
        )
        (if (null huong) 
          (setq vt-loi (+ vt-loi n-cum))
          (progn 
            (cond 
              ((= (car huong) 0) (setq vt-tren (+ vt-tren n-cum)))
              ((= (car huong) 1) (setq vt-duoi (+ vt-duoi n-cum)))
              ((= (car huong) 2) (setq vt-trai (+ vt-trai n-cum)))
              ((= (car huong) 4) (setq vt-cot (+ vt-cot n-cum)))
              (t (setq vt-phai (+ vt-phai n-cum)))
            )
            (if (not (cadr huong)) 
              (progn 
                (setq vt-chua-sach (+ vt-chua-sach n-cum))
                (if (< (length vd-chua-sach) 5) 
                  (setq vd-chua-sach (cons 
                                       (strcat "bango " 
                                               (rtos bango-dau 2 0)
                                               (if (> n-cum 1) 
                                                 (strcat "-" (rtos (1- bango) 2 0))
                                                 ""
                                               )
                                               " (canh "
                                               (gro--ten-canh (car huong))
                                               ")"
                                               "  tai X="
                                               (rtos (car pt) 2 1)
                                               " Y="
                                               (rtos (cadr pt) 2 1)
                                       )
                                       vd-chua-sach
                                     )
                  )
                )
              )
            )
          )
        )
        (setq cum-khois-map (cons (cons (gro--it-stt element) khois) cum-khois-map))
        (setq v-cum         (if V= V= "")
              nhom-cum      (gro--nhom-xep v-cum has-gyaku)
        )
        (if nhom-cum
          (setq xep-cum (cons (list (gro--it-stt element) nhom-cum v-cum has-gyaku bango-dau) xep-cum))
        )
      )

      (gro--moc "dat ten ban ve")
      (setq khungs-ten (if khungs-goc 
                         khungs-goc
                         (if (and bb-lv (null khungs-goc)) 
                           (list (list nil bb-lv))
                           nil
                         )
                       )
      )
      (if khungs-ten 
        (progn 
          (setq kq-ten (gro--dat-ten-bv khungs-ten don hmax style-bg)
                gro--danh-sach-ten-bv-ents (nth 2 kq-ten)
          )
          (foreach e gro--danh-sach-ten-bv-ents (gro--gan-dau-ra e))
          (gro--princ 
            (strcat "\nTen ban ve: dat " 
                    (itoa (nth 0 kq-ten))
                    "/"
                    (itoa (length khungs-ten))
                    " khung chon  ["
                    don
                    "]"
                    (if (> (nth 1 kq-ten) 0) 
                      (strcat "  (" 
                              (itoa (nth 1 kq-ten))
                              " cai khong co cho sach -> ep vao goc tren-trai)"
                      )
                      ""
                    )
            )
          )
        )
        (gro--princ "\nTen ban ve: BO QUA - khong co khung bao goc nao duoc chon.")
      )

      (gro--moc "tao khung Khung_IN")
      (if gro--use-tao-khung 
        (progn 
          (setq vungs-tk (if (and gro--use-vung vungs) 
                           (if nhoms nhoms vungs) 
                           (if khungs khungs khungs-pham-vi)
                         )
          )
          (setq kq-tk (gro--tao-khung-dong-thuan notes bang gro--layer-xln 800.0 
                                                 vungs-tk cum-khois-map
                      )
          )
          (gro--moc "khac chu (156)")
          (setq msg-kc (gro--doi-text-khac-chu kq-tk notes bang raw-tam-list))
          (if (and kq-tk (car kq-tk) kq-dx (nth 2 kq-dx))
            (setq kq-dx (list (nth 0 kq-dx)
                              (nth 1 kq-dx)
                              (vl-remove-if 
                                '(lambda (it) 
                                   (vl-some '(lambda (k) (= (nth 2 k) (gro--it-stt it))) (car kq-tk))
                                 )
                                (nth 2 kq-dx)
                              )
                        )
            )
          )
          (if (and kq-tk (car kq-tk) (> (length (car kq-tk)) 0)) 
            (gro--princ 
              (strcat "\n>>> [GRO] DA TAO THANH CONG " 
                      (itoa (length (car kq-tk))) 
                      " KHUNG TAM (" (gro--layer-khung-tam) ") THEO CUM CHI TIET! <<<"
              )
            )
            (gro--princ "\n[GRO] Khong tao duoc khung tam (khong tim thay cum hinh hoc phu hop).")
          )
        )
      )
      (gro--moc "danh sach chi tiet")
  (setq gro--danh-sach-chi-tiet
        (gro--tao-danh-sach-chi-tiet
          notes
          bang
          raw-tam-list
          (if kq-tk (car kq-tk) nil)
          cum-khois-map
          xep-cum
        )
  )

  (gro--moc "tong hop ds tam")
  (setq gro--danh-sach-tam 
        (gro--tong-hop-ds-tam (reverse raw-tam-list) 
                              (if kq-tk (car kq-tk) nil) 
                              (if kq-tk (cadr kq-tk) nil)
        )
  )

      (gro--moc "tao ban chup bango ben trai")
      (gro--tao-ban-chup-bango-ten gro--danh-sach-bango-ents gro--danh-sach-ten-bv-ents dx-chup dy-chup style-bg)

      (gro--moc "xep cum sang cot ben phai")
      (if (and gro--use-tao-khung gro--use-xep-cum kq-tk (car kq-tk) xep-cum)
        (progn
          (setq bb-goc-xep (if khungs-goc (gro--bbox-gop (mapcar 'cadr khungs-goc)) bb-lv))
          (if (null bb-goc-xep) (setq bb-goc-xep bb-lv))
          (if bb-goc-xep
            (progn
              (setq gro--hop-khung-bo (append (mapcar 'cadr khungs-goc) (mapcar 'cadr vungs)))
              (setq kq-xep (gro--xep-cum-phai kq-tk xep-cum cum-khois-map notes bang bb-goc-xep khungs-goc style-bg raw-tam-list))
              (if kq-xep
                (setq kq-tk               (nth 0 kq-xep)
                      gro--danh-sach-tam  (nth 1 kq-xep)
                      msg-xep-cum         (nth 2 kq-xep)
                )
              )
            )
          )
        )
      )

      
  (gro--moc "tach cap mirror")
  (if (and kq-xep (nth 3 kq-xep))
    (progn
      (setq kq-mir (gro--tach-cap-mirror (nth 3 kq-xep) raw-tam-list notes bang kq-tk))
      (if kq-mir
        (setq kq-tk              (nth 0 kq-mir)
              msg-mir            (nth 1 kq-mir)
              gro--danh-sach-tam (gro--tong-hop-ds-tam (reverse raw-tam-list) (car kq-tk) (cadr kq-tk))
        )
      )
    )
  )

  (gro--moc "tach va cham khung in tam don")
  (if (and gro--use-tao-khung gro--use-xep-cum kq-tk (car kq-tk))
    (progn
      (setq tids-da-xep (if xep-cum (mapcar 'car xep-cum) nil))
      (setq kq-tg (gro--tach-va-cham-khung-in (car kq-tk) tids-da-xep 50.0 20))
      (if kq-tg
        (progn
          (setq kq-tk              (list (nth 0 kq-tg) (cadr kq-tk))
                msg-tach-gian      (nth 1 kq-tg)
                gro--danh-sach-tam (gro--tong-hop-ds-tam (reverse raw-tam-list) (car kq-tk) (cadr kq-tk))
          )
        )
      )
    )
  )

  (gro--moc "dat ma khac vao hinh")
  (if (and gro--use-tao-khung kq-tk (car kq-tk))
    (if (and gro--use-xep-cum gro--use-dat-mk) (setq msg-mk (gro--dat-ma-khac-vao-hinh kq-tk)))
  )

(gro--moc "ghi CSV (7)")
      (gro--moc "ghi file CSV")
      (setq csv-loi nil
            csv-cu  (gro--csv-dem-dong default-don)
      )
      (if csv-line
        (progn
          (setq csv-loi (vl-catch-all-apply 'gro--csv-ghi-de
                                            (list default-don (reverse csv-line))
                        )
          )
          (setq csv-loi (if (vl-catch-all-error-p csv-loi)
                          (vl-catch-all-error-message csv-loi)
                        )
          )
        )
      )

      (setvar "CMDECHO" old-cmdecho)
      (vla-endundomark (vla-get-activedocument (vlax-get-acad-object)))
      (setq undo-started nil)

      (setq gro--buoc (gro--moc "in bao cao")
            msg-tt    ""
      )
      (gro--princ 
        (strcat 
          (if khungs 
            "\nTim thay trong cac khung bao "
            "\nChon "
          )
          (itoa n-sel)
          " doi tuong: "
          (itoa n-text)
          " TEXT, "
          (itoa n-mtxt)
          " MTEXT."
          (if khungs 
            (strcat "  (doc " (itoa (sslength ss)) " text ca ban ve)")
            ""
          )
        )
      )
      (gro--princ 
        (strcat "\nPhan loai: " 
                (itoa (length notes))
                " ghi chu tam (co \"t=\"), "
                (itoa (length cands))
                " dong so luong, "
                (itoa n-bo)
                " bo qua."
        )
      )
      (if (> n-daura 0) 
        (gro--princ 
          (strcat "\n           (da bo qua " 
                  (itoa n-daura)
                  " doi tuong tren layer dau ra cua chinh lenh: "
                  "2-F-NAME / 3-KEGAKI - ket qua cua lan chay truoc)"
          )
        )
      )
      (if nhoms 
        (progn 
          (gro--princ 
            (strcat "\nNhom: " 
                    (itoa (length khungs))
                    " khung bao + "
                    (itoa (length vungs))
                    " vung"
                    "  (hmax="
                    (rtos hmax 2 2)
                    ")"
                    (if (> n-giao 0) 
                      (strcat "  [" 
                              (itoa n-giao)
                              " ghi chu vao duoc nho cua so CAT - ban cu bo sot]"
                      )
                      ""
                    )
                    (if (> n-plbo 0) 
                      (strcat "  (" 
                              (itoa n-plbo)
                              " doi tuong da chon khong doc duoc thanh vung)"
                      )
                      ""
                    )
            )
          )
          (gro--in-hang-vung tin-vung)
        )
        (gro--princ 
          (strcat "\nGom hang : " 
                  (itoa so-hang)
                  " hang"
                  "  (nguong="
                  (rtos nguong 2 2)
                  ", hmax="
                  (rtos hmax 2 2)
                  ", cach chon="
                  cach-chon
                  ")"
          )
        )
      )
      (setq dem-hang nil)
      (foreach p tagged 
        (if (assoc (car p) dem-hang) 
          (setq dem-hang (subst (cons (car p) (1+ (cdr (assoc (car p) dem-hang)))) 
                                (assoc (car p) dem-hang)
                                dem-hang
                         )
          )
          (setq dem-hang (cons (cons (car p) 1) dem-hang))
        )
      )
      (gro--princ 
        (if nhoms 
          "\n           so ghi chu moi nhom:"
          "\n           so ghi chu moi hang:"
        )
      )
      (foreach p (reverse dem-hang) 
        (gro--princ 
          (strcat " [" 
                  (if (and nhoms (= (car p) (length nhoms))) 
                    "ngoai"
                    (itoa (1+ (car p)))
                  )
                  "]="
                  (itoa (cdr p))
          )
        )
      )
      (if ngoai 
        (progn 
          (gro--princ 
            (strcat "\n!!! " 
                    (itoa (length ngoai))
                    " ghi chu NAM NGOAI moi vung - da danh so o CUOI cung:"
            )
          )
          (setq i 0)
          (foreach c ngoai 
            (if (< i 5) 
              (gro--princ 
                (strcat "\n      [" 
                        (bg--codes-str (gro--it-codes c))
                        "]"
                        "  tai X="
                        (rtos (gro--it-x c) 2 1)
                        " Y="
                        (rtos (gro--it-y c) 2 1)
                )
              )
            )
            (setq i (1+ i))
          )
        )
      )
      (gro--princ 
        (strcat "\nSo tam   : " 
                (itoa (length notes))
                " ghi chu -> "
                (itoa n-tam)
                " tam"
                (if (> n-tach 0) 
                  (strcat "  (" (itoa n-tach) " ghi chu bi tach lam nhieu tam)")
                  ""
                )
        )
      )
      (gro--princ 
        (strcat "\nVi tri bango: tren=" 
                (itoa vt-tren)
                "  duoi="
                (itoa vt-duoi)
                "  trai="
                (itoa vt-trai)
                "  phai="
                (itoa vt-phai)
                "  cot trai="
                (itoa vt-cot)
                "  (chua sach: "
                (itoa vt-chua-sach)
                ")"
                (if (> vt-loi 0) 
                  (strcat "  (khong do duoc hop bao: " (itoa vt-loi) ")")
                  ""
                )
        )
      )
      (if vd-chua-sach 
        (progn 
          (gro--princ 
            (strcat "\n!!! " 
                    (itoa vt-chua-sach)
                    " tam khong tim duoc cho hoan toan sach quanh ghi chu."
                    "\n    Da lay cho IT VUONG NHAT (van sat ben ghi chu,"
                    " khong de len chu) - nen xem lai bang mat:"
            )
          )
          (foreach v (reverse vd-chua-sach) (gro--princ (strcat "\n      " v)))
        )
      )
      (if (and (> n-tam 0) (> (* vt-chua-sach 5) n-tam)) 
        (progn 
          (gro--princ "\n    Hon 20% so tam khong tim duoc cho sach.")
          (gro--princ "\n    Muon noi ra thi sua: gro--so-buoc-truot (so vi tri thu moi canh,")
          (gro--princ "\n    dang 5), gro--ho-bango (khoang ho), hoac gro--dem-va-cham")
          (gro--princ "\n    (them bo loc bo qua layer duong tam / kich thuoc / hatch).")
        )
      )
      (gro--princ 
        (strcat "\nKieu viet so luong: TH1(dong rieng)=" 
                (itoa th1)
                "  TH2("
                (chr 34)
                "mai/hon"
                (chr 34)
                ")="
                (itoa th2)
                "  TH3(dau nhan)="
                (itoa th3)
                "  TH4(khong nhan ra)="
                (itoa th4)
        )
      )
      (if (> n-cpl 0) 
        (gro--princ 
          (strcat "\nTam CPL (thep van chong truot): " 
                  (itoa n-cpl)
                  " tam -> M = MUKI SHIMAITA, Z= "
                  (gro--vl-cpl-z)
          )
        )
      )
      (if bg--saw-esc 
        (progn 
          (gro--princ 
            (strcat "\nLuu y: ban ve tra text ve duoi dang escape " 
                    (chr 92)
                    "U+XXXX (codepage he thong khong phai 932)."
            )
          )
          (gro--princ "\n       Da tu dong doi ve CP932 truoc khi phan tich.")
        )
      )
      (if bg--uni-thieu 
        (progn 
          (gro--princ "\nCanh bao: co ky tu CP932 khong co trong bang bg--uni-tbl, da thay bang dau hoi.")
          (gro--princ "\n          Ma byte (gui lai de bo sung vao bang):")
          (foreach u bg--uni-thieu 
            (gro--princ (strcat " (" (itoa (car u)) " " (itoa (cadr u)) ")"))
          )
        )
      )

      (if vd-th4 
        (progn 
          (gro--princ 
            (strcat "\n!!! " 
                    (itoa th4)
                    " ghi chu co \"t=\" nhung KHONG nhan ra kieu viet so luong."
            )
          )
          (gro--princ "\n    Tam van duoc tao voi Q rong. Nguyen van (toi da 5):")
          (foreach v (reverse vd-th4) (gro--princ (strcat "\n      [" v "]")))
        )
      )

      (if mocoi 
        (progn 
          (gro--princ 
            (strcat "\n!!! " 
                    (itoa (length mocoi))
                    " dong so luong KHONG ghep duoc vao ghi chu nao:"
            )
          )
          (setq k 0)
          (foreach c mocoi 
            (if (< k 5) 
              (gro--princ 
                (strcat "\n      [" 
                        (bg--codes-str (gro--it-codes c))
                        "]"
                        "  tai X="
                        (rtos (gro--it-x c) 2 1)
                        " Y="
                        (rtos (gro--it-y c) 2 1)
                )
              )
            )
            (setq k (1+ k))
          )
        )
      )

      (if vd-tnghi 
        (progn 
          (gro--princ "\n!!! Doi tuong bi bo qua nhung CO chu t/T (co the la ghi chu tam viet kieu khac):")
          (foreach v (reverse vd-tnghi) (gro--princ (strcat "\n      [" v "]")))
        )
      )

      (if (and kq-dx (nth 2 kq-dx))
        (progn
          (gro--princ (strcat "\n!!! " (itoa (length (nth 2 kq-dx)))
                         " ghi chu KHONG TIM THAY HINH VE CAT GIA CONG:"
                 )
          )
          (foreach it (reverse (nth 2 kq-dx))
            (gro--princ (strcat "\n      Text #" (itoa (gro--it-stt it))
                           " [" (bg--codes-str (gro--it-codes it)) "]"
                           "  tai X=" (rtos (car (gro--it-pt it)) 2 1)
                           " Y=" (rtos (cadr (gro--it-pt it)) 2 1)
                   )
            )
          )
          (gro--princ "\n    Kiem tra lai net ve tren layer cat hoac vi tri dat text.")
          (if (gro--co-tab-thong-tin)
            (progn
              (setq msg-tt (strcat msg-tt "!!! " (itoa (length (nth 2 kq-dx)))
                                   " ghi chu KHONG TIM THAY HINH VE CAT GIA CONG:"
                           )
              )
              (foreach it (reverse (nth 2 kq-dx))
                (setq msg-tt (strcat msg-tt "\n      Text #" (itoa (gro--it-stt it))
                                     " [" (bg--codes-str (gro--it-codes it)) "]"
                                     "  tai X=" (rtos (car (gro--it-pt it)) 2 1)
                                     " Y=" (rtos (cadr (gro--it-pt it)) 2 1)
                             )
                )
              )
              (setq msg-tt (strcat msg-tt "\n    Kiem tra lai net ve tren layer cat hoac vi tri dat text.\n\n"))
            )
            (gro--alert (strcat "CANH BAO: Co " (itoa (length (nth 2 kq-dx)))
                           " ghi chu KHONG TIM THAY HINH VE CAT GIA CONG!\n"
                           "Xem dong lenh de biet chi tiet toa do."
                   )
            )
          )
        )
      )

      (if bo-vd 
        (progn 
          (gro--princ "\nBo qua (khong co \"t=\", khong co so luong). Vi du:")
          (foreach v (reverse bo-vd) (gro--princ (strcat "\n   " v)))
        )
      )

      (if csv-loi 
        (progn 
          (setq msg (strcat "KHONG GHI DUOC FILE CSV\n\n" 
                            "Bango / ma khac / F-name DA duoc tao tren ban ve," 
                            " nhung file CSV thi KHONG ghi duoc.\n"
                            "Loi: " csv-loi "\n\n"
                            "Neu file dang MO trong Excel: dong lai, UNDO lenh nay, roi chay lai.\n"
                            "Neu khong: gui bao loi (OHTABUG) cho admin.\n\n"
                            default-don
                    )
          )
          (gro--princ (strcat "\n" msg))
          (gro--alert msg)
          (setq msg-tt (strcat msg-tt msg "\n\n"))
        )
      )

      (setq msg "")
      (if err-t
        (setq msg (strcat msg (fn--block "Error T!!!" (reverse err-t))))
      )
      (if err-q
        (setq msg (strcat msg (fn--block "Error Q!!!" (reverse err-q))))
      )
      (if (/= msg "")
        (progn
          (gro--princ (strcat "\n" msg))
          (if (gro--co-tab-thong-tin)
            (setq msg-tt (strcat msg-tt msg "\n\n"))
            (gro--alert msg)
          )
        )
      )

      (setq msg (strcat (itoa (length notes)) 
                        " ghi chu -> "
                        (itoa n-tam)
                        " tam:"
                        "\n  "
                        (itoa made-bg)
                        " bango (layer 0), kieu chu "
                        (cond (style-bg) ("?"))
                        (if (> style-loi 0) 
                          (strcat " *** " 
                                  (itoa style-loi)
                                  " CAI DAT KHONG DUOC ***"
                          )
                          ""
                        )
                        "\n  "
                        (itoa made-mk)
                        " ma khac "
                        mk-day
                        "- (layer 3-KEGAKI)"
                        "\n  "
                        (itoa made-fn)
                        " F-name (layer 2-F-NAME)"
                        "\n  "
                        (itoa (length csv-line))
                        " dong CSV (GHI DE) -> "
                        (if csv-loi "*** GHI THAT BAI ***" default-don)
                        (if (and (not csv-loi) (> csv-cu 0)) 
                          (strcat "\n  (da xoa " 
                                  (itoa csv-cu)
                                  " dong cu trong file CSV)"
                          )
                          ""
                        )
                        "\nDa danh so tu 1 den "
                        (itoa (1- bango))
                )
      )
      (if msg-xep-cum
        (setq msg (strcat msg "\n" msg-xep-cum))
      )
      (if msg-mir
        (setq msg (strcat msg "\n" msg-mir))
      )
      (if msg-tach-gian
        (setq msg (strcat msg "\n" msg-tach-gian))
      )
      (if msg-mk
        (setq msg (strcat msg "\n" msg-mk))
      )
      (if msg-kc
        (setq msg (strcat msg "\n" msg-kc))
      )
      (setq ds-sht (gro--ds-tam-xu-ly-sht raw-tam-list notes bang))
      (if ds-sht
        (progn
          (setq msg-sht (strcat "*** CANH BAO: Co " (itoa (length ds-sht))
                                " tam can xu ly doi net sang 4-SHT (ghi chu co \"xu ly SHT\") - bango: "
                                (gro--noi-ds ds-sht 15)
                        )
                msg     (strcat msg "\n" msg-sht)
          )
          (gro--princ (strcat "\n[GRO] " msg-sht))
        )
      )
      (if (< n-tam (length notes)) 
        (setq msg (strcat msg 
                          "\n!!! SO TAM NHO HON SO GHI CHU - co tam bi mat, bao loi ngay!"
                  )
        )
      )
      (if vd-th4
        (progn
          (setq msg (strcat msg "\n\n!!! " (itoa th4)
                            " ghi chu co \"t=\" nhung KHONG nhan ra kieu viet so luong (tam van tao, Q rong):"))
          (foreach v (reverse vd-th4)
            (setq msg (strcat msg "\n  [" (gro--bao-cao-chu (bg--codes v)) "]"))
          )
        )
      )
      (if mocoi
        (progn
          (setq msg (strcat msg "\n\n!!! " (itoa (length mocoi)) " dong so luong KHONG ghep duoc vao ghi chu nao:")
                k   0
          )
          (foreach c mocoi
            (if (< k 5)
              (setq msg (strcat msg "\n  [" (gro--bao-cao-chu (gro--it-codes c)) "]"
                                "  tai X=" (rtos (gro--it-x c) 2 1) " Y=" (rtos (gro--it-y c) 2 1)))
            )
            (setq k (1+ k))
          )
        )
      )
      (if vd-tnghi
        (progn
          (setq msg (strcat msg "\n\n!!! Doi tuong bi bo qua nhung CO chu t/T (co the la ghi chu tam viet kieu khac):"))
          (foreach v (reverse vd-tnghi)
            (setq msg (strcat msg "\n  [" (gro--bao-cao-chu (bg--codes v)) "]"))
          )
        )
      )
      (if gro--loi-trung-sl
        (setq msg (strcat msg
                          "\n\n*** CANH BAO: CO " (itoa (length gro--loi-trung-sl))
                          " CUM TEXT BI TRUNG LOAI SO LUONG (HONZU/GYAKUZU)!"
                          "\n  + Da khoanh khung chu nhat mau DO tren layer \"CANH_BAO_SO_LUONG\"."
                  )
        )
      )
      (if (and (boundp 'kq-tk) kq-tk (cadr kq-tk) (> (length (cadr kq-tk)) 0)) 
        (setq msg (strcat msg 
                          "\n\n*** CANH BAO: CO " 
                          (itoa (length (cadr kq-tk))) 
                          " HINH CO DON!\n" 
                          "  + Khong thuoc bat ky text thong tin nao hoac nam ngoai vung.\n" 
                          "  + Da khoanh khung chu nhat mau DO tren layer \"CANH_BAO_CO_DON\".\n" 
                          "  + Go lenh DST (hoac DS) de xem danh sach va zoom den tung tam."
                  )
        )
      )
      (if gro--use-in-pdf 
        (setq msg (strcat msg 
                          "\n[x] Tu dong in nhanh PDF theo layer: "
                          gro--layer-khung
                  )
        )
      )
      (if gro--use-xln 
        (if (and (boundp 'gro--xln-ket-qua) gro--xln-ket-qua) 
          (progn 
            (setq lx-lay (nth 0 gro--xln-ket-qua)
                  lx-k   (nth 1 gro--xln-ket-qua)
                  lx-g   (nth 2 gro--xln-ket-qua)
                  lx-t   (nth 3 gro--xln-ket-qua)
                  lx-0   (nth 4 gro--xln-ket-qua)
                  lx-ds  (nth 5 gro--xln-ket-qua)
                  lx-st  (nth 6 gro--xln-ket-qua)
            )
            (if (= lx-st "Khong tim thay") 
              (setq msg (strcat msg 
                                "\n\n[XU LY NET]: Khong tim thay doi tuong nao tren layer goc \""
                                lx-lay
                                "\" ben trong cac khung bao da chon."
                        )
              )
              (progn 
                (setq msg (strcat msg 
                                  "\n\n--- THONG BAO XU LY NET (Layer \""
                                  lx-lay
                                  "\") ---"
                                  "\n  + "
                                  (itoa lx-k)
                                  " net Continuous -> 0-KAKOU"
                                  "\n  + "
                                  (itoa lx-g)
                                  " net Center1 -> 3-KEGAKI"
                                  "\n  + "
                                  (itoa lx-t)
                                  " text -> 1-SUNPOU"
                          )
                )
                (if (= lx-0 0) 
                  (setq msg (strcat msg 
                                    "\n  -> DA DOI HET! Khong con doi tuong nao tren layer goc."
                            )
                  )
                  (progn 
                    (setq msg (strcat msg 
                                      "\n  -> CON LAI "
                                      (itoa lx-0)
                                      " DOI TUONG GIU NGUYEN (KHONG DOI):"
                              )
                    )
                    (foreach grp lx-ds 
                      (setq msg (strcat msg 
                                        "\n     * Net "
                                        (nth 0 grp)
                                        ": "
                                        (itoa (length (nth 1 grp)))
                                        " doi tuong"
                                )
                      )
                    )
                    (setq msg (strcat msg
                                      (if (gro--co-tab-thong-tin)
                                        "\n  (Xem tab Net Chua Doi de zoom kiem tra)"
                                        "\n  (Bam OK se tu dong mo danh sach zoom kiem tra)"
                                      )
                              )
                    )
                  )
                )
              )
            )
          )
        )
      )
      (gro--princ (strcat "\n" msg))
      (if (gro--co-tab-thong-tin)
        (setq msg-tt (strcat msg (if (/= msg-tt "") (strcat "\n\n" msg-tt) "")))
        (gro--alert msg)
      )

      (setq gro--pdf-cuoi nil)
      (if gro--use-in-pdf 
        (if ssv-left 
          (progn 
            (gro--princ 
              (strcat "\nDang tien hanh in nhanh PDF cho cac khung bao ban copy ben trai (layer \"" 
                      gro--layer-khung
                      "\")...\n"
              )
            )
            (gro--in-nhanh-pdf gro--layer-khung ssv-left "gro.ctb")
          )
          (if ssv 
            (progn 
              (gro--princ 
                (strcat "\nDang tien hanh in nhanh PDF cho cac khung bao da chon (layer \"" 
                        gro--layer-khung
                        "\")...\n"
                )
              )
              (gro--in-nhanh-pdf gro--layer-khung ssv "gro.ctb")
            )
            (gro--princ "\nKhong co khung bao nao de in nhanh PDF.")
          )
        )
      )

      (if (and (gro--co-tab-thong-tin) gro--pdf-cuoi (findfile gro--pdf-cuoi))
        (setq msg-tt (strcat msg-tt "\nFile PDF: " gro--pdf-cuoi))
      )
      (gro--bao-loi-hinh-cat)
      (cond
        ((gro--co-tab-thong-tin)
         (gro--princ "\n[GRO] Bao cao: xem tab Thong Tin cua bang DST.")
         (if (not (gro--gui-thong-tin msg-tt))
           (progn
             (gro--alert msg-tt)
             (vl-catch-all-apply 'gro_net_dst nil)
           )
         )
        )
        ((vl-symbol-value 'gro_net_dst)
         (gro--princ "\n[GRO] Mo bang quan ly (DST)...")
         (vl-catch-all-apply 'gro_net_dst nil)
        )
        (T
         (if (and gro--use-xln
                  (boundp 'gro--xln-danh-sach-chua-doi)
                  gro--xln-danh-sach-chua-doi
                  (> (length gro--xln-danh-sach-chua-doi) 0)
             )
           (progn
             (gro--princ "\n[Xu ly net] Tu dong mo hop thoai kiem tra cac nhom net giu nguyen...")
             (gro--hien-dialog-xln gro--xln-danh-sach-chua-doi)
           )
         )
         (if (and (boundp 'gro--danh-sach-tam)
                  gro--danh-sach-tam
                  (vl-some '(lambda (it) (eq (car it) 'CO_DON)) gro--danh-sach-tam)
             )
           (progn
             (gro--princ "\n[GRO] Phat hien hinh co don! Tu dong mo bang danh sach tam de zoom kiem tra...")
             (c:dst)
           )
         )
        )
      )
      (princ)
    )
  )
  (gro--moc-bao-cao)
  (vl-catch-all-apply 'ohta_net_log (list "GRO" "GROCHAY xong"))
  (princ)
)


(defun gro--ctb-in () "gro.ctb")

(defun gro--thu-muc-ctb ( / d )
  (if (gro--la-zwcad-p)
    (strcat (cond ((getvar "ROAMABLEROOTPREFIX")) ("")) "Printstyle\\")
    (if (and (setq d (getenv "PrinterStyleSheetDir")) (/= d ""))
      (strcat (vl-string-right-trim "\\" d) "\\")
      (strcat (cond ((getvar "ROAMABLEROOTPREFIX")) ("")) "Plotters\\Plot Styles\\")
    )
  )
)

(defun gro--may-in-pdf ()
  (if (gro--la-zwcad-p) "DWG to PDF.pc5" "DWG To PDF.pc3")
)

(defun gro--bao-dam-ctb (ten / dich nguon lsp dll mono f)
  (if (or (null ten) (= ten "")) (setq ten (gro--ctb-in)))
  (setq dich (strcat (gro--thu-muc-ctb) ten))
  (cond
    ((findfile dich) ten)
    ((and (setq nguon (cond
                        ((and (setq lsp (gro--thu-muc-module))
                              (setq f (findfile (strcat lsp "\\plot\\" ten))))
                         f
                        )
                        ((findfile ten))
                        ((and (setq dll (gro--tim-dll))
                              (setq f (findfile (strcat (vl-filename-directory dll) "\\" ten))))
                         f
                        )
                        ((findfile (strcat "C:/GROZWCAD/" ten)))
                      ))
          (not (eq (strcase nguon) (strcase dich)))
          (progn (vl-file-copy nguon dich) (findfile dich))
     )
     (gro--princ (strcat "\nDa chep " ten " vao " (gro--thu-muc-ctb) " (tu " nguon ")"))
     ten
    )
    (t
     (gro--princ (strcat "\n*** Khong tim thay bang kieu in \"" ten "\"."
                    "\n    Chep file do vao: " (gro--thu-muc-ctb)
                    "\n    (ban goc: OHTA_TOOL\\03_Guro\\plot\\" ten ")"))
     (setq mono (strcat (gro--thu-muc-ctb) "Monochrome.ctb"))
     (if (findfile mono)
       (progn
         (gro--princ "\n    -> Tam in bang Monochrome.ctb (mau DO cua bango / ma khac se ra DEN).")
         "Monochrome.ctb"
       )
       (progn (gro--princ "\n    -> Khong co ca Monochrome.ctb -> BO QUA in PDF.") nil)
     )
    )
  )
)

(setq *GRO-GS-EXE* "C:\\Program Files\\gs\\gs10.07.1\\bin\\gswin64c.exe")

(defun gro--pdf-dwg-base () 
  (vl-string-right-trim "- S A s a . d f x g w" (getvar "DWGNAME"))
)

(defun gro--pdf-ngay () 
  (substr (rtos (getvar "CDATE") 2 6) 1 8)
)

(defun gro--pdf-ten-goc (/ base ngay) 
  (setq base (gro--pdf-dwg-base)
        ngay (gro--pdf-ngay)
  )
  (if (vl-string-search ngay base) 
    base
    (strcat base "-" ngay)
  )
)

(defun gro--pdf-ten-trong (basepath / dir base ext n candidate) 
  (setq dir       (vl-filename-directory basepath)
        base      (vl-filename-base basepath)
        ext       (vl-filename-extension basepath)
        n         0
        candidate basepath
  )
  (while (findfile candidate) 
    (setq n         (1+ n)
          candidate (strcat dir "\\" base " (" (itoa n) ")" ext)
    )
  )
  candidate
)

(defun gro--pdf-mo (path / wsh) 
  (if (findfile path) 
    (progn 
      (setq wsh (vlax-create-object "WScript.Shell"))
      (vlax-invoke-method wsh 'Run (strcat "\"" path "\"") 1 :vlax-false)
      (vlax-release-object wsh)
    )
  )
)

(defun gro--pdf-gop (pdflist outpath / files cmd wsh) 
  (if pdflist 
    (progn 
      (if (findfile outpath) (vl-file-delete outpath))
      (setq files (apply 'strcat 
                         (mapcar '(lambda (f) (strcat "\"" f "\" ")) pdflist)
                  )
      )
      (setq cmd (strcat "\"" *GRO-GS-EXE* 
                        "\" -q -dNOPAUSE -dBATCH -sDEVICE=pdfwrite -sOutputFile=\"" outpath 
                        "\" " files
                )
      )
      (setq wsh (vlax-create-object "WScript.Shell"))
      (vlax-invoke-method wsh 'Run cmd 0 :vlax-true)
      (vlax-release-object wsh)
      (foreach f pdflist (if (findfile f) (vl-file-delete f)))
    )
  )
)

(defun gro--in-nhanh-pdf (layer-khung ss-input ctb-name / *error* boLocPline PLine 
                          listpoint epoly n xmin xmax ymin ymax point1 point2 ang 
                          2point list2point tempfiles outpdf bx oldbgplot oldcmd 
                          oldfiledia
                         ) 
  (defun *error* (m) 
    (if oldfiledia (setvar "FILEDIA" oldfiledia))
    (if oldbgplot (setvar "BACKGROUNDPLOT" oldbgplot))
    (if oldcmd (setvar "CMDECHO" oldcmd))
    (if (and m (not (wcmatch (strcase m) "*BREAK,*CANCEL*,*EXIT*"))) 
      (gro--princ (strcat "\nLoi in PDF: " m))
    )
    (princ)
  )
  (if (or (null layer-khung) (= layer-khung "")) 
    (setq layer-khung (gro--layer-khung-tam))
  )
  (if (or (null ctb-name) (= ctb-name "")) 
    (setq ctb-name (gro--ctb-in))
  )
  (setq ctb-name (gro--bao-dam-ctb ctb-name))
  (gro--tat-plot-cac-layer-canh-bao)
  (setq oldcmd     (getvar "CMDECHO")
        oldfiledia (getvar "FILEDIA")
  )
  (setvar "CMDECHO" 0)
  (setq oldbgplot (getvar "BACKGROUNDPLOT"))
  (setvar "BACKGROUNDPLOT" 0)
  (setq boLocPline (list 
                     (cons 0 "LWPOLYLINE")
                     (cons 8 layer-khung)
                     (cons 90 4)
                     (cons 70 1)
                   )
        PLine      (cond 
                     (ss-input ss-input)
                     (t
                      (gro--princ 
                        (strcat "\nChon cac khung in tren layer [" 
                                layer-khung
                                "]: "
                        )
                      )
                      (ssget boLocPline)
                     )
                   )
        n          0
        list2point '()
  )
  (if (or (null ctb-name) (= PLine nil) (= (sslength PLine) 0))
    (progn
      (if ctb-name
        (gro--princ (strcat "\nKhong co khung in hop le tren layer \"" layer-khung "\"."))
        (gro--princ "\n*** KHONG in PDF: khong co bang kieu in (ctb) - xem dong *** phia tren.")
      )
      (setvar "BACKGROUNDPLOT" oldbgplot)
      (setvar "CMDECHO" oldcmd)
      (setvar "FILEDIA" oldfiledia)
      (princ)
    )
    (progn 
      (while (setq epoly (ssname PLine n)) 
        (setq n (1+ n))
        (if (= (cdr (assoc 0 (entget epoly))) "LWPOLYLINE") 
          (progn 
            (setq listpoint (LM:lwvertices1 (entget epoly)))
            (if (and listpoint (= (length listpoint) 4)) 
              (setq xmin       (car 
                                 (car 
                                   (vl-sort 
                                     listpoint
                                     '(lambda (a b) 
                                        (< (car a) (car b))
                                      )
                                   )
                                 )
                               )
                    xmax       (car 
                                 (car 
                                   (vl-sort 
                                     listpoint
                                     '(lambda (a b) 
                                        (> (car a) (car b))
                                      )
                                   )
                                 )
                               )
                    ymin       (cadr 
                                 (car 
                                   (vl-sort 
                                     listpoint
                                     '(lambda (a b) 
                                        (< (cadr a) (cadr b))
                                      )
                                   )
                                 )
                               )
                    ymax       (cadr 
                                 (car 
                                   (vl-sort 
                                     listpoint
                                     '(lambda (a b) 
                                        (> (cadr a) (cadr b))
                                      )
                                   )
                                 )
                               )
                    point1     (list xmin ymax)
                    point2     (list xmax ymin)
                    ang        (angle point2 point1)
                    2point     (list point1 point2 ang)
                    list2point (cons 2point list2point)
              )
            )
          )
        )
      )
      (if (null list2point) 
        (progn 
          (gro--princ 
            (strcat "\nKhong tim thay khung hop le 4 dinh tren layer \"" 
                    layer-khung
                    "\" trong tap duoc chon."
            )
          )
          (setvar "BACKGROUNDPLOT" oldbgplot)
          (setvar "CMDECHO" oldcmd)
          (setvar "FILEDIA" oldfiledia)
          (princ)
        )
        (progn 
          (setq list2point (vl-sort list2point 
                                    '(lambda (a b) 
                                       (> (cadr (car a)) 
                                          (cadr (car b))
                                       )
                                     )
                           )
          )
          (setq bx (list (apply 'min (mapcar '(lambda (a) (car (car a))) list2point))
                         (apply 'min (mapcar '(lambda (a) (cadr (cadr a))) list2point))
                         (apply 'max (mapcar '(lambda (a) (car (cadr a))) list2point))
                         (apply 'max (mapcar '(lambda (a) (cadr (car a))) list2point)))
                outpdf (gro--pdf-ten-trong (strcat (getvar "DWGPREFIX") (gro--pdf-ten-goc) ".pdf"))
          )
          (setvar "FILEDIA" 0)
          (gro--pdf-in-cua-so (list (list (nth 0 bx) (nth 3 bx)) (list (nth 2 bx) (nth 1 bx))
                                    (angle (list (nth 2 bx) (nth 1 bx)) (list (nth 0 bx) (nth 3 bx))))
                              outpdf ctb-name)
          (setvar "FILEDIA" oldfiledia)
          (setvar "BACKGROUNDPLOT" oldbgplot)
          (setvar "CMDECHO" oldcmd)
          (if (findfile outpdf)
            (progn
              (setq gro--pdf-cuoi outpdf)
              (gro--pdf-mo outpdf)
              (gro--princ
                (strcat "\nDa in ban chup (" (itoa (length list2point)) " khung tren layer \"" layer-khung "\") ra 1 file PDF (kieu GI):\n" outpdf)
              )
            )
            (gro--princ (strcat "\n*** In PDF THAT BAI - khong tao duoc file:\n    " outpdf
                           "\n    Kiem tra may in \"" (gro--may-in-pdf) "\", kho giay A3 va bang kieu in " ctb-name "."))
          )
          (princ)
        )
      )
    )
  )
)

(defun gro--in-pdf-vung (p1 p2 ctb-name / x1 y1 x2 y2 outpdf oldbgplot oldcmd oldfiledia)
  (if (or (null ctb-name) (= ctb-name "")) (setq ctb-name (gro--ctb-in)))
  (setq ctb-name (gro--bao-dam-ctb ctb-name))
  (gro--tat-plot-cac-layer-canh-bao)
  (setq x1 (min (car p1) (car p2))  y1 (min (cadr p1) (cadr p2))
        x2 (max (car p1) (car p2))  y2 (max (cadr p1) (cadr p2))
        oldcmd     (getvar "CMDECHO")
        oldfiledia (getvar "FILEDIA")
        oldbgplot  (getvar "BACKGROUNDPLOT")
        outpdf     (gro--pdf-ten-trong (strcat (getvar "DWGPREFIX") (gro--pdf-ten-goc) ".pdf"))
  )
  (setvar "CMDECHO" 0)
  (setvar "FILEDIA" 0)
  (setvar "BACKGROUNDPLOT" 0)
  (if ctb-name
    (gro--pdf-in-cua-so (list (list x1 y2) (list x2 y1) (angle (list x2 y1) (list x1 y2))) outpdf ctb-name)
  )
  (setvar "FILEDIA" oldfiledia)
  (setvar "BACKGROUNDPLOT" oldbgplot)
  (setvar "CMDECHO" oldcmd)
  (if (findfile outpdf)
    (progn
      (setq gro--pdf-cuoi outpdf)
      (gro--pdf-mo outpdf)
      (gro--princ (strcat "\n[GI] Da in vung chon ra 1 file PDF (kieu GI):\n" outpdf))
    )
    (gro--princ (strcat "\n[GI] Khong tao duoc file PDF - kiem tra may in " (gro--may-in-pdf) " / ctb."))
  )
  outpdf
)

(defun c:gi (/ *error* p1 p2 oldcmd oldfiledia oldbgplot)
  (setq oldcmd     (getvar "CMDECHO")
        oldfiledia (getvar "FILEDIA")
        oldbgplot  (getvar "BACKGROUNDPLOT")
  )
  (defun *error* (m)
    (setvar "CMDECHO" oldcmd)
    (setvar "FILEDIA" oldfiledia)
    (setvar "BACKGROUNDPLOT" oldbgplot)
    (if (and m (not (wcmatch (strcase m) "*BREAK,*CANCEL*,*EXIT*")))
      (gro--princ (strcat "\n[GI] Loi: " m))
    )
    (princ)
  )
  (setq p1 (getpoint "\n[GI] Chon goc thu nhat cua vung in (vd bao tron ban chup): "))
  (if p1 (setq p2 (getcorner p1 "\n[GI] Chon goc doi dien: ")))
  (if (and p1 p2 (> (abs (- (car p1) (car p2))) 1e-6) (> (abs (- (cadr p1) (cadr p2))) 1e-6))
    (gro--in-pdf-vung (trans p1 1 0) (trans p2 1 0) "gro.ctb")
    (gro--princ "\n[GI] Chua chon du vung in - huy.")
  )
  (princ)
)


(defun gro--pdf-in-cua-so (a pdfpath ctb-name / point1 point2 ang b) 
  (if (or (null ctb-name) (= ctb-name "")) 
    (setq ctb-name "monochrome.ctb")
  )
  (setq point1 (car a)
        point2 (cadr a)
        ang    (caddr a)
  )
  (if (<= ang 2.3562) 
    (setq b "_P")
    (setq b "_L")
  )
  (if (findfile pdfpath) (vl-file-delete pdfpath))
  (command "_.-plot" "_Y"
           ""
           (gro--may-in-pdf)
           "ISO full bleed A3 (420.00 x 297.00 MM)"
           "_M"
           b
           "_N"
           "_W"
           point1 point2
           "Fit"
           "Center"
           "_Y"
           ctb-name "_Y"
           "_A"
           pdfpath
           "_N"
           "_Y"
  )
  pdfpath
)

(defun LM:lwvertices1 (e) 
  (if (setq e (member (assoc 10 e) e)) 
    (cons 
      (trans (cdr (assoc 10 e)) 0 1)
      (LM:lwvertices1 (cdr e))
    )
  )
)

(princ)

(vl-catch-all-apply 'gro--nap-net nil)
(princ)

(setq *ohta-guro-da-nap* T)
(princ)
