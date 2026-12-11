;; ============================================================================
;; OHTA TOOL - More: DSC (Dat DIMSCALE: nhap so hoac pick dim)
;; Encoding: 100% Pure 7-bit ASCII (No BOM)
;; ============================================================================

(vl-load-com)

(defun dsc--tu-dim (/ en r)
  (while (and (setq en (car (entsel "\n[DSC] Pick dim: ")))
              (/= (cdr (assoc 0 (entget en))) "DIMENSION"))
    (princ "\n[DSC] Khong phai dim.")
  )
  (if en
    (progn
      (setq r (vl-catch-all-apply 'vla-get-ScaleFactor (list (vlax-ename->vla-object en))))
      (if (not (vl-catch-all-error-p r)) r)
    )
  )
)

(defun c:DSC (/ cur v)
  (setq cur (getvar "DIMSCALE"))
  (initget 6 "Pick")
  (setq v (getreal (strcat "\n[DSC] DIMSCALE hien tai " (rtos cur 2 4)
                           ". Nhap so hoac [Pick dim] <Pick>: ")))
  (if (or (null v) (= v "Pick")) (setq v (dsc--tu-dim)))
  (if (and (numberp v) (> v 0))
    (progn
      (setvar "DIMSCALE" v)
      (princ (strcat "\n[DSC] DIMSCALE = " (rtos v 2 4)))
    )
    (princ "\n[DSC] Khong doi.")
  )
  (princ)
)

(princ)
