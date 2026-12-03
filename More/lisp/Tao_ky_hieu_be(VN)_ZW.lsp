;;; ------------------------------------------------------------------
;;; Tao ky hieu be (lenh: VN)  --  BAN DANH CHO ZWCAD 2026
;;; Port tu "Tao_ky_hieu_be(VN).lsp" (ban AutoCAD). File goc giu nguyen.
;;;
;;; Cac diem da chinh cho ZWCAD:
;;;   1. getpropertyvalue KHONG ton tai tren ZWCAD -> probe symbol truoc khi
;;;      goi (vl-catch-all-apply KHONG bat duoc loi "undefined function").
;;;      Duong lui lay so le goc: xdata DSTYLE (179) -> DIMADEC -> AUPREC.
;;;   2. Moi chuoi princ/prompt de ASCII thuan: ZWCAD doc source .lsp theo
;;;      CP932 nen chu Viet co dau go truc tiep se ra mojibake tren dong lenh.
;;;   3. Thay (command "_.text" "J" "MC" ...) bang entmake: tranh lech chuoi
;;;      tra loi khi text style hien hanh co chieu cao co dinh, va dat thang
;;;      layer + mau vao entity (khong phai doi CLAYER/CECOLOR).
;;;   4. Tao layer "1-SUNPOU" neu chua co (gan layer khong ton tai se loi).
;;;   5. (assoc 42 dim) co the vang -> lui ve vla-get-Measurement.
;;;   6. Khong dung (exit): thoat bang co "abort" de luon chay het phan
;;;      khoi phuc bien he thong.
;;;   7. *error* khoi phuc day du CMDECHO / CLAYER / CECOLOR va dong undo mark.
;;; ------------------------------------------------------------------

(vl-load-com)

(defun rtod (radian)
  (* radian (/ 180.0 pi))
)

(defun midpoint (p1 p2)
  (mapcar '(lambda (a b) (/ (+ a b) 2.0)) p1 p2)
)

;; --- Probe: ham getpropertyvalue co goi duoc khong? ---------------------
;; Phai lay GIA TRI cua symbol. atoms-family bao "co" ngay ca khi symbol chi
;; duoc intern boi chinh doan code nay -> ket qua sai.
(setq *VN-has-getprop*
      (progn
        (setq *VN-probe* (vl-catch-all-apply 'eval (list 'getpropertyvalue)))
        (if (and (not (vl-catch-all-error-p *VN-probe*)) *VN-probe*) T nil)
      )
)
(setq *VN-probe* nil)

;; --- Doc override DIMADEC (DXF 179) tu xdata DSTYLE cua dimension -------
(defun VN--xdata-dimvar (ed code / xd lst res)
  (setq xd (cdr (assoc -3 ed)))
  (foreach app xd
    (if (= (strcase (car app)) "ACAD")
      (progn
        (setq lst (cdr app))
        (while (and lst (not res))
          (if (and (= 1070 (car (car lst)))
                   (= code (cdr (car lst)))
                   (cadr lst)
                   (= 1070 (car (cadr lst)))
              )
            (setq res (cdr (cadr lst)))
          )
          (setq lst (cdr lst))
        )
      )
    )
  )
  res
)

;; --- So chu so thap phan cho goc, lay tu chinh dimension duoc chon ------
(defun VN--dimadec (ent / v ed)
  (setq v nil)
  (if *VN-has-getprop*
    (progn
      (setq v (vl-catch-all-apply 'getpropertyvalue (list ent "dimadec")))
      (if (or (vl-catch-all-error-p v) (not (numberp v)) (< v 0)) (setq v nil))
    )
  )
  (if (null v)
    (progn
      (setq ed (entget ent '("ACAD"))
            v  (VN--xdata-dimvar ed 179)
      )
      (if (and v (or (not (numberp v)) (< v 0))) (setq v nil))
    )
  )
  (if (null v)
    (progn
      (setq v (getvar "DIMADEC"))
      (if (or (null v) (not (numberp v)) (< v 0)) (setq v nil))
    )
  )
  (if (null v) (setq v (getvar "AUPREC")))
  (if (or (null v) (not (numberp v))) (setq v 0))
  v
)

;; --- Goc do (radian) cua dimension: uu tien DXF 42, lui ve Measurement --
(defun VN--dim-angle (ent ed / v)
  (setq v (cdr (assoc 42 ed)))
  (if (not (numberp v))
    (progn
      (setq v (vl-catch-all-apply 'vla-get-Measurement
                                  (list (vlax-ename->vla-object ent))
              )
      )
      (if (or (vl-catch-all-error-p v) (not (numberp v))) (setq v nil))
    )
  )
  v
)

;; --- Bao dam layer ton tai truoc khi gan cho entity ---------------------
(defun VN--ensure-layer (name)
  (if (not (tblsearch "LAYER" name))
    (entmake (list '(0 . "LAYER")
                   '(100 . "AcDbSymbolTableRecord")
                   '(100 . "AcDbLayerTableRecord")
                   (cons 2 name)
                   '(70 . 0)
                   '(62 . 7)
                   '(6 . "CONTINUOUS")
             )
    )
  )
  (if (tblsearch "LAYER" name) name "0")
)

(defun c:VN (/ *error* _StartUndo _EndUndo doc object key gocbe dimdec dim
               height eline line sel start end mid angleline contents
               oldCmdEcho oldlayer oldColor colnum lay abort rad meas
            )

  (defun *error* (msg)
    (if oldlayer   (vl-catch-all-apply 'setvar (list "CLAYER" oldlayer)))
    (if oldColor   (vl-catch-all-apply 'setvar (list "CECOLOR" oldColor)))
    (if oldCmdEcho (vl-catch-all-apply 'setvar (list "CMDECHO" oldCmdEcho)))
    (and doc (_EndUndo doc))
    (or (not msg)
        (wcmatch (strcase msg) "*BREAK,*CANCEL*,*EXIT*")
        (princ (strcat "\n** Error: " msg " **"))
    )
    (princ)
  )
  (defun _StartUndo (doc) (vla-StartUndoMark doc))
  (defun _EndUndo (doc)
    (if (= 8 (logand 8 (getvar 'UNDOCTL))) (vla-EndUndomark doc))
  )

  (setq doc (vla-get-ActiveDocument (vlax-get-acad-object)))
  (_EndUndo doc)
  (_StartUndo doc)

  (setq oldCmdEcho (getvar "CMDECHO")
        oldlayer   (getvar "CLAYER")
        oldColor   (getvar "CECOLOR")
        abort      nil
  )
  (setvar "CMDECHO" 0)

  ;; --- chon huong be ---------------------------------------------------
  (initget 1 "V N")
  (setq key (getkword "\nChon huong be [V/N]: "))

  ;; --- goc be: nhap tay hoac lay tu dimension goc -----------------------
  (initget 14 "Select")
  (setq gocbe (getreal "\nNhap goc be [Select] <90>: "))

  (cond
    ((null gocbe) (setq gocbe "90"))

    ((= "Select" gocbe)
     (setq object nil)
     (while (and (not abort)
                 (null (and object
                            (wcmatch (strcase (vla-get-objectname
                                                (vlax-ename->vla-object object)
                                              )
                                     )
                                     "*ANGULARDIMENSION"
                            )
                       )
                 )
            )
       (setq sel (entsel "\nChon dimension goc be (Enter de huy): "))
       (cond
         (sel (setq object (car sel)))
         ((= 52 (getvar "ERRNO")) (setq abort T))
         (T (setq object nil)
            (princ "\nKhong phai dimension goc. Chon lai.")
         )
       )
     )
     (if (not abort)
       (progn
         (setq dimdec (VN--dimadec object)
               dim    (entget object)
               meas   (VN--dim-angle object dim)
         )
         (if meas
           (setq gocbe (rtos (rtod meas) 2 dimdec))
           (progn
             (princ "\n** Khong doc duoc goc do cua dimension. **")
             (setq abort T)
           )
         )
       )
     )
    )

    (T (setq gocbe (rtos gocbe)))
  )

  ;; --- chieu cao chu (nho gia tri lan truoc qua bien toan cuc) ----------
  (if (not abort)
    (if (null heightText)
      (progn
        (initget 14)
        (setq height (getint "\nNhap chieu cao chu <30>: "))
        (if (null height) (setq height 30))
        (setq heightText height)
      )
      (progn
        (initget 14)
        (setq height (getint (strcat "\nNhap chieu cao chu <"
                                     (itoa heightText)
                                     ">: "
                             )
                     )
        )
        (if (null height)
          (setq height heightText)
          (setq heightText height)
        )
      )
    )
  )

  ;; --- chon duong be ---------------------------------------------------
  (if (not abort)
    (progn
      (setq line nil)
      (while (and (not abort) (null line))
        (setq sel (entsel "\nChon duong be (Enter de huy): "))
        (cond
          (sel (setq line (car sel)))
          ((= 52 (getvar "ERRNO")) (setq abort T))
        )
      )
    )
  )

  (if (not abort)
    (progn
      (setq eline (entget line)
            start (cdr (assoc 10 eline))
            end   (cdr (assoc 11 eline))
      )
      (if (or (null start) (null end))
        (progn
          (princ "\n** Doi tuong khong co diem 10/11. Hay chon LINE. **")
          (setq abort T)
        )
      )
    )
  )

  ;; --- tao TEXT bang entmake (canh giua-giua: 72=1, 73=2) ---------------
  (if (not abort)
    (progn
      (setq mid       (trans (midpoint start end) 0 1)
            angleline (* (angle start end) (/ 180.0 pi))
      )
      (if (>= angleline 180.0) (setq angleline (- angleline 180.0)))
      (if (equal angleline 180.0 0.1) (setq angleline 0.0))

      (setq contents (strcat key "(" gocbe "%%D)")
            colnum   (if (= key "V") 1 3)
            lay      (VN--ensure-layer "1-SUNPOU")
            rad      (* angleline (/ pi 180.0))
      )

      (entmake (list '(0 . "TEXT")
                     '(100 . "AcDbEntity")
                     (cons 8 lay)
                     (cons 62 colnum)
                     '(100 . "AcDbText")
                     (cons 10 (trans mid 1 0))
                     (cons 40 (float height))
                     (cons 1 contents)
                     (cons 50 rad)
                     (cons 7 (getvar "TEXTSTYLE"))
                     '(72 . 1)
                     '(73 . 2)
                     (cons 11 (trans mid 1 0))
                     '(210 0.0 0.0 1.0)
               )
      )
    )
    (princ "\nDa huy lenh.")
  )

  (setvar "CLAYER" oldlayer)
  (setvar "CECOLOR" oldColor)
  (setvar "CMDECHO" oldCmdEcho)
  (_EndUndo doc)
  (princ)
)

(princ "\nDa nap ban ZWCAD: go VN de tao ky hieu be.")
(princ)
