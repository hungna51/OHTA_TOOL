;;; GOMDXF - Gom tat ca file DXF trong 1 thu muc vao ban ve hien hanh
;;; Moi file chen thanh 1 block (ten = ten file), xep thanh hang ngang tu trai sang phai.
;;; Cach dung: mo 1 ban ve MOI, APPLOAD file nay, go GOMDXF, chon 1 file DXF bat ky trong thu muc.

(defun c:GOMDXF (/ f dir files x obj mn mx w n oldecho oldattreq res)
  (vl-load-com)
  (setq f (getfiled "Chon 1 file DXF trong thu muc can gom" "" "dxf" 0))
  (if f
    (progn
      (setq dir     (vl-filename-directory f)
            files   (vl-sort (vl-directory-files dir "*.dxf" 1) '<)
            x       0.0
            n       0
            oldecho (getvar "CMDECHO")
            oldattreq (getvar "ATTREQ"))
      (setvar "CMDECHO" 0)
      (setvar "ATTREQ" 0)
      (foreach fn files
        (setq res
          (vl-catch-all-apply
            '(lambda ()
               (command "_.-INSERT" (strcat dir "\\" fn) "_non" "0,0" "1" "1" "0")
               (setq obj (vlax-ename->vla-object (entlast)))
               (vla-getboundingbox obj 'mn 'mx)
               (setq mn (vlax-safearray->list mn)
                     mx (vlax-safearray->list mx)
                     w  (- (car mx) (car mn)))
               ;; dua goc trai-duoi cua ban ve ve (x,0)
               (vla-move obj (vlax-3d-point mn) (vlax-3d-point (list x 0.0 0.0)))
               ;; khoang cach giua cac ban = 20% chieu rong ban vua chen
               (setq x (+ x w (* 0.2 (max w 1.0)))
                     n (1+ n)))))
        (if (vl-catch-all-error-p res)
          (princ (strcat "\nLoi/bo qua: " fn " - " (vl-catch-all-error-message res)))))
      (setvar "CMDECHO" oldecho)
      (setvar "ATTREQ" oldattreq)
      (command "_.ZOOM" "_E")
      (princ (strcat "\nDa gom " (itoa n) "/" (itoa (length files)) " file DXF."))))
  (princ))

(princ "\nGo GOMDXF de gom cac file DXF.")
(princ)
