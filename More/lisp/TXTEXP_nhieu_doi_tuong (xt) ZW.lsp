;; ------------------------------------------------------------------
;; xt - TXTEXP hang loat TEXT/MTEXT tren layer 3-KEGAKI
;; Ban port cho ZWCAD 2026.
;;
;; Loi goc: "Error: undefined function - C:TXTEXP"
;;   Tren AutoCAD, TXTEXP la Express Tool viet bang LISP nen ton tai
;;   symbol ham C:TXTEXP va goi truc tiep (C:TXTEXP) duoc.
;;   Tren ZWCAD 2026, TXTEXP ("Convert Text to Pline") la lenh Express
;;   Tools native (macro ^C^C_txtexp) - CHI co lenh, KHONG co ham LISP
;;   C:TXTEXP  ->  phai goi bang (command "_.TXTEXP" ...).
;; ------------------------------------------------------------------

(defun xt-err (msg)
  (if (and msg (/= msg "Function cancelled"))
    (princ (strcat "\nLoi: " msg))
  )
  (setvar "CMDECHO" (if *xt-echo* *xt-echo* 1))
  (princ)
)

(defun c:xt ( / *error* ss leng n a elast ssnew e ok)
  (setq *xt-echo* (getvar "CMDECHO"))
  (setq *error* xt-err)
  (setvar "CMDECHO" 0)

  (setq ss (ssget '((0 . "TEXT,MTEXT") (8 . "3-KEGAKI"))))
  (if (null ss)
    (princ "\nKhong co doi tuong TEXT/MTEXT nao tren layer 3-KEGAKI duoc chon.")
    (progn
      (setq leng (sslength ss)
            n    0
            ok   0
      )
      (while (< n leng)
        (setq a (ssname ss n))
        (command "_.Zoom" "_Object" a "")

        ;; Moc de nhan dien cac doi tuong TXTEXP sinh ra
        (setq elast (entlast))
        (command "_.TXTEXP" (ssadd a) "")

        ;; Gom cac entity moi tao ra sau moc elast
        (setq ssnew (ssadd))
        (setq e (if elast (entnext elast) (entnext)))
        (while e
          (ssadd e ssnew)
          (setq e (entnext e))
        )

        (if (> (sslength ssnew) 0)
          (progn
            (setq ok (1+ ok))
            (command ".change" ssnew "" "P" "color"   "bylayer"   "")
            (command ".change" ssnew "" "P" "lweight" "bylayer"   "")
            (command ".change" ssnew "" "P" "ltype"   "bylayer"   "")
            (command ".change" ssnew "" "P" "layer"   "3-KEGAKI"  "")
          )
        )
        (setq n (1+ n))
      )

      (if (= ok 0)
        (alert (strcat "TXTEXP khong tao ra doi tuong nao.\n"
                       "Kiem tra lenh TXTEXP co chay duoc khi go tay tren dong lenh ZWCAD khong."))
        (alert (strcat "DA TXTEXP " (itoa ok) "/" (itoa leng) " doi tuong!!!"))
      )
    )
  )

  (setvar "CMDECHO" *xt-echo*)
  (princ)
)
