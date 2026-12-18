;; ============================================================================
;; OHTA TOOL - More: NMK (Ma khac tu N= cua F-name)
;; Tao MTEXT ma khac (3-KEGAKI, cao 10) = gia tri N= cua F-name, roi chi dua
;; ma khac vao hinh bang gro_net_dat_mk (cung quy tac move cua Guro); F-name dung yen.
;; Encoding: 100% Pure 7-bit ASCII (No BOM)
;; ============================================================================

(vl-load-com)

(defun nmk--bb (e / mn mx)
  (if (not (vl-catch-all-error-p
             (vl-catch-all-apply 'vla-GetBoundingBox (list (vlax-ename->vla-object e) 'mn 'mx))))
    (progn
      (setq mn (vlax-safearray->list mn) mx (vlax-safearray->list mx))
      (list (car mn) (cadr mn) (car mx) (cadr mx))
    )
  )
)

(defun nmk--gop-bb (a b)
  (list (min (car a) (car b)) (min (cadr a) (cadr b)) (max (caddr a) (caddr b)) (max (cadddr a) (cadddr b)))
)

(defun nmk--cham (a b g)
  (and (<= (car a) (+ (caddr b) g)) (<= (car b) (+ (caddr a) g))
       (<= (cadr a) (+ (cadddr b) g)) (<= (cadr b) (+ (cadddr a) g)))
)

;; shortcut: gom hinh theo bbox chong nhau, 2 tam co bbox long nhau se bi gop; khi can thi gom theo net noi nhau
(defun nmk--gom (bbs / cum doi moi b)
  (foreach b bbs
    (setq moi b doi nil)
    (foreach c cum (if (nmk--cham c moi 0.01) (setq moi (nmk--gop-bb c moi)) (setq doi (cons c doi))))
    (setq cum (cons moi doi))
  )
  (setq doi T)
  (while doi
    (setq doi nil bbs cum cum nil)
    (foreach b bbs
      (setq moi b)
      (foreach c cum (if (nmk--cham c moi 0.01) (setq moi (nmk--gop-bb c moi) doi T)))
      (setq cum (cons moi (vl-remove-if '(lambda (c) (nmk--cham c moi 0.01)) cum)))
    )
  )
  cum
)

(defun nmk--chu (e / ed tp s a r)
  (setq ed (entget e) tp (cdr (assoc 0 ed)))
  (cond
    ((wcmatch tp "MTEXT,MULTILEADER")
     (setq r (vl-catch-all-apply 'vla-get-TextString (list (vlax-ename->vla-object e))))
     (if (vl-catch-all-error-p r) (cdr (assoc 1 ed)) r))
    ((= tp "INSERT")
     (setq s "" a (entnext e))
     (while (and a (= (cdr (assoc 0 (entget a))) "ATTRIB"))
       (setq s (strcat s "," (cdr (assoc 1 (entget a)))) a (entnext a)))
     s)
    (t (cdr (assoc 1 ed)))
  )
)

(defun nmk--n (s / p q)
  (if (setq p (vl-string-search "N=" s))
    (progn
      (setq s (substr s (+ p 3)))
      (foreach k '("," "\\P" "\n" "\r" ";" " ")
        (if (setq q (vl-string-search k s)) (setq s (substr s 1 q))))
      (setq s (vl-string-trim " {}" s))
      (if (/= s "") s)
    )
  )
)

(defun nmk--kc (bb x y)
  (distance '(0 0) (list (max (- (car bb) x) 0 (- x (caddr bb)))
                         (max (- (cadr bb) y) 0 (- y (cadddr bb)))))
)

(defun nmk--so (v) (rtos v 2 8))
(defun nmk--bb-str (b)
  (strcat (nmk--so (car b)) "," (nmk--so (cadr b)) "," (nmk--so (caddr b)) "," (nmk--so (cadddr b)))
)

(defun nmk--san-net ()
  (if (and (null (vl-symbol-value 'gro_net_dat_mk)) (vl-symbol-value 'gro--nap-net))
    (vl-catch-all-apply 'gro--nap-net nil))
  (vl-symbol-value 'gro_net_dat_mk)
)

(defun c:NMK (/ *error* doc ss i e ed lay typ bb kak fns khac mks cums fb cx cy hinh n mk ds tao bo kq h0 vs)
  (setq doc (vla-get-ActiveDocument (vlax-get-acad-object)))
  (defun *error* (m)
    (vla-EndUndoMark doc)
    (if (not (wcmatch (strcase m) "*CANCEL*,*QUIT*,*BREAK*"))
      (princ (strcat "\n[NMK] Loi: " m)))
    (princ)
  )
  (princ "\n[NMK] Quet chon cac tam (hinh + F-name): ")
  (if (setq ss (ssget))
    (progn
      (setq i 0 tao 0 bo 0)
      (repeat (sslength ss)
        (setq e (ssname ss i) i (1+ i)
              ed (entget e) lay (strcase (cdr (assoc 8 ed))) typ (cdr (assoc 0 ed)))
        (cond
          ((wcmatch typ "TEXT,MTEXT,MULTILEADER,INSERT")
           (cond
             ((= lay "3-KEGAKI") (setq mks (cons (nmk--chu e) mks) khac (cons e khac)))
             ((setq n (nmk--n (nmk--chu e))) (setq fns (cons (list e n) fns)))
             (t (setq khac (cons e khac)))
           ))
          ((and (= lay "0-KAKOU") (setq bb (nmk--bb e))) (setq kak (cons bb kak)))
        )
      )
      (setq cums (nmk--gom kak))
      (cond
        ((null fns)
         (princ "\n[NMK] Khong co text F-name nao co N= trong vung chon. Da chon:")
         (setq i 0)
         (repeat (sslength ss)
           (setq e (ssname ss i) i (1+ i) ed (entget e))
           (princ (strcat "\n   " (cdr (assoc 0 ed)) " | layer " (cdr (assoc 8 ed)) " | "
                          (substr (cond ((nmk--chu e)) ("")) 1 60)))))
        ((null cums) (princ "\n[NMK] Khong co hinh 0-KAKOU nao."))
        (t
         (vla-StartUndoMark doc)
         (foreach f fns
           (setq n (cadr f))
           (if (member n mks)
             (setq bo (1+ bo))
             (progn
               (setq fb (nmk--bb (car f))
                     cx (/ (+ (car fb) (caddr fb)) 2.0)
                     cy (/ (+ (cadr fb) (cadddr fb)) 2.0)
                     hinh nil)
               (foreach c cums
                 (if (or (null hinh) (< (nmk--kc c cx cy) (nmk--kc hinh cx cy))) (setq hinh c)))
               (if (entmake (list '(0 . "MTEXT") '(100 . "AcDbEntity") '(8 . "3-KEGAKI")
                                  '(100 . "AcDbMText")
                                  (list 10 (car fb) (+ (cadddr fb) 12.0) 0.0)
                                  '(40 . 10.0) '(50 . 0.0) '(71 . 1) (cons 1 n)))
                 (progn
                   (setq mk (entlast) tao (1+ tao) mks (cons n mks))
                   (setq ds (cons (strcat "T|" n "|" (nmk--bb-str hinh) "|"
                                          (nmk--bb-str (nmk--bb mk)) "||"
                                          (cdr (assoc 5 (entget mk))))
                                  ds))
                 )
               )
             )
           )
         )
         (if ds
           (progn
             (foreach e (append khac (mapcar 'car fns)) (if (setq bb (nmk--bb e)) (setq vs (cons (strcat "V|" (nmk--bb-str bb)) vs))))
             (if (nmk--san-net)
               (progn
                 (setq kq (vl-catch-all-apply 'gro_net_dat_mk (append (reverse ds) vs)))
                 (if (vl-catch-all-error-p kq)
                   (princ (strcat "\n[NMK] Loi dat ma khac (.NET): " (vl-catch-all-error-message kq)
                                  " - ma khac dang nam tren F-name, move thu cong.")))
               )
               (princ "\n[NMK] Chua nap GROTOOL.dll (go NETDST) - ma khac dang nam tren F-name, move thu cong.")
             )
           )
         )
         (vla-EndUndoMark doc)
         (princ (strcat "\n[NMK] Tao " (itoa tao) " ma khac, bo qua " (itoa bo) " tam da co ma khac."))
        )
      )
    )
  )
  (princ)
)

(princ)
