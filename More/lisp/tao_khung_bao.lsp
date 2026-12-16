;; Selection Set Bounding Box  -  Lee Mac
;; Returns a list of the lower-left and upper-right WCS coordinates of a
;; rectangular frame bounding all objects in a supplied selection set.
;; sel - [sel] Selection set for which to return bounding box

(defun LM:ssboundingbox (sel / idx llp ls1 ls2 obj urp) 
  (repeat (setq idx (sslength sel)) 
    (setq obj (vlax-ename->vla-object (ssname sel (setq idx (1- idx)))))
    (if 
      (and (vlax-method-applicable-p obj 'getboundingbox) 
           (not 
             (vl-catch-all-error-p 
               (vl-catch-all-apply 'vla-getboundingbox (list obj 'llp 'urp))
             )
           )
      )
      (setq ls1 (mapcar 'min 
                        (vlax-safearray->list llp)
                        (cond (ls1) ((vlax-safearray->list llp)))
                )
            ls2 (mapcar 'max 
                        (vlax-safearray->list urp)
                        (cond (ls2) ((vlax-safearray->list urp)))
                )
      )
    )
  )
  (if (and ls1 ls2) (list ls1 ls2))
)
(defun offsetBox (box hs / ang di ls1 ls2) 
  (setq ang (vl-catch-all-apply 'angle box)
        di  (* (/ (- hs 1) 2) (distance (car box) (cadr box)))
        ls1 (polar (car box) 
                   (+ pi ang)
                   di
            )
        ls2 (polar (cadr box) 
                   ang
                   di
            )
  )
  (if (and ls1 ls2) (list ls1 ls2))
)                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                          
(defun c:Bou (/ box obj sel spc oldlayer hs) 
  (setq oldlayer (getvar 'clayer))
  (setvar 'clayer "Khung_IN")
  (if 
    (and (setq sel (ssget)) 
         (progn
           ;; Lấy HS lần trước: biến toàn cục -> registry -> mặc định 1.0
           (if (not *Bou_HS*)
             (setq *Bou_HS*
                    (cond ((distof (cond ((vl-registry-read "HKEY_CURRENT_USER\\Software\\LispBou" "HS")) ("")) 2))
                          (1.0))))
           (setq hs (getreal (strcat "\nNhập HS [1 = giữ nguyên] <" (rtos *Bou_HS* 2 4) ">: "))
                 hs (if (or (not hs) (<= hs 0.0)) *Bou_HS* hs)
                 *Bou_HS* hs)
           (vl-registry-write "HKEY_CURRENT_USER\\Software\\LispBou" "HS" (rtos hs 2 8))
           hs)
         (setq box (offsetBox (LM:ssboundingbox sel) hs))
    )
    (progn 

      (setq spc (vlax-get-property (vla-get-activedocument (vlax-get-acad-object)) 
                                   (if (= 1 (getvar 'cvport)) 
                                     'paperspace
                                     'modelspace
                                   )
                )
      )
      (if (equal 0.0 (apply '- (mapcar 'caddr box)) 1e-6) 
        (progn 
          (setq obj (vlax-invoke spc 
                                 'addlightweightpolyline
                                 (apply 'append 
                                        (mapcar 
                                          '(lambda (x) 
                                             (mapcar '(lambda (y) ((eval y) box)) 
                                                     x
                                             )
                                           )
                                          '((caar cadar)
                                            (caadr cadar)
                                            (caadr cadadr)
                                            (caar cadadr)
                                           )
                                        )
                                 )
                    )
          )
          (vla-put-closed obj :vlax-true)
          (vla-put-elevation obj (caddar box))
        )
        (apply 'vlax-invoke 
               (vl-list* spc 
                         'addbox
                         (apply 'mapcar 
                                (cons '(lambda (a b) (/ (+ a b) 2.0)) box)
                         )
                         (apply 'mapcar (cons '- (reverse box)))
               )
        )
      )
    )
  )
  (setvar 'clayer oldlayer)
  (princ)
)
(vl-load-com)
(princ)
                                      
