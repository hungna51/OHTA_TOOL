;; ============================================================================
;; OHTA TOOL - More: MC / MCX / MCY (Mirror quanh tam bounding box, xoa ban goc)
;; MC : chon cum, dong truc tu tam   MCX: lat qua truc X   MCY: lat qua truc Y
;; Encoding: 100% Pure 7-bit ASCII (No BOM)
;; ============================================================================

(vl-load-com)

(defun mc--tam (ss / i mn mx x1 y1 x2 y2)
  (setq i 0)
  (repeat (sslength ss)
    (if (not (vl-catch-all-error-p
               (vl-catch-all-apply 'vla-GetBoundingBox
                 (list (vlax-ename->vla-object (ssname ss i)) 'mn 'mx))))
      (setq mn (vlax-safearray->list mn) mx (vlax-safearray->list mx)
            x1 (if x1 (min x1 (car mn)) (car mn)) y1 (if y1 (min y1 (cadr mn)) (cadr mn))
            x2 (if x2 (max x2 (car mx)) (car mx)) y2 (if y2 (max y2 (cadr mx)) (cadr mx))))
    (setq i (1+ i))
  )
  (if x1 (list (/ (+ x1 x2) 2.0) (/ (+ y1 y2) 2.0) 0.0))
)

(defun mc--chay (che / *error* ss c p ce)
  (setq ce (getvar "CMDECHO"))
  (defun *error* (m)
    (setvar "CMDECHO" ce)
    (if (not (wcmatch (strcase m) "*CANCEL*,*QUIT*,*BREAK*")) (princ (strcat "\n[MC] Loi: " m)))
    (princ)
  )
  (princ "\n[MC] Chon cum doi tuong: ")
  (cond
    ((not (setq ss (ssget))) nil)
    ((not (setq c (mc--tam ss))) (princ "\n[MC] Khong tinh duoc bounding box."))
    ((setq p (cond ((= che "X") (mapcar '+ c '(1.0 0.0 0.0)))
                   ((= che "Y") (mapcar '+ c '(0.0 1.0 0.0)))
                   ((setq p (getpoint (trans c 0 1) "\n[MC] Dong truc tu tam, pick diem thu 2: "))
                    (trans p 1 0))))
     (if (< (distance c p) 1e-9)
       (princ "\n[MC] Diem truc trung tam.")
       (progn
         (setvar "CMDECHO" 0)
         (command "_.MIRROR" ss "" "_non" (trans c 0 1) "_non" (trans p 0 1) "_Y")
         (setvar "CMDECHO" ce)
       )
     )
    )
  )
  (princ)
)

(defun c:MC () (mc--chay nil))
(defun c:MCX () (mc--chay "X"))
(defun c:MCY () (mc--chay "Y"))

(princ)
