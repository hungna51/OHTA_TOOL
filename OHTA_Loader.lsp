(vl-load-com)

(setq *ohta-reg-key* "HKEY_CURRENT_USER\\Software\\OFT_Lisp\\OhtaTool")

(defun ohta--la-zwcad-p ( / prod verstr )
  (setq prod   (getvar "PRODUCT")
        verstr (ver)
  )
  (or
    (and prod (wcmatch (strcase prod) "*ZWCAD*"))
    (and verstr (wcmatch (strcase verstr) "*ZWCAD*,*ZWSOFT*"))
  )
)

(defun ohta--bo-gach-cuoi ( p / len ch )
  (if (and p (> (strlen p) 0))
    (progn
      (setq p   (vl-string-translate "/" "\\" p)
            len (strlen p)
            ch  (substr p len 1)
      )
      (while (and (> len 3) (= ch "\\"))
        (setq p   (substr p 1 (1- len))
              len (strlen p)
              ch  (substr p len 1)
        )
      )
      p
    )
    nil
  )
)

(defun ohta--thu-muc-hop-le-p ( dir / d )
  (setq d (ohta--bo-gach-cuoi dir))
  (and d
       (not (wcmatch (strcase d) "*\\.CLAUDE\\WORKTREES\\*"))
       (or
         (vl-file-directory-p (strcat d "\\_system"))
         (findfile (strcat d "\\GEMINI.md"))
       )
  )
)

(defun ohta--thu-muc-loader ( / key names n v found )
  (setq key (vl-catch-all-apply 'vlax-product-key nil))
  (if (and key (not (vl-catch-all-error-p key)))
    (progn
      (setq key   (strcat "HKEY_CURRENT_USER\\" key "\\Profiles\\" (getvar "CPROFILE") "\\Dialogs\\Appload\\Startup")
            names (vl-catch-all-apply 'vl-registry-descendents (list key T))
      )
      (if (and names (not (vl-catch-all-error-p names)))
        (foreach n names
          (if (and (not found)
                   (wcmatch (strcase n) "*STARTUP")
                   (= (type (setq v (vl-registry-read key n))) 'STR)
                   (wcmatch (strcase v) "*\\OHTA_LOADER.LSP")
                   (findfile v)
                   (ohta--thu-muc-hop-le-p (vl-filename-directory v))
              )
            (setq found (ohta--bo-gach-cuoi (vl-filename-directory v)))
          )
        )
      )
    )
  )
  (if (and (not found)
           (setq v (findfile "OHTA_Loader.lsp"))
           (ohta--thu-muc-hop-le-p (vl-filename-directory v))
      )
    (setq found (ohta--bo-gach-cuoi (vl-filename-directory v)))
  )
  found
)

(defun ohta--tim-root-dir ( / ff reg dwg candidates c found picked )
  (cond
    ((and *ohta-root-dir* (ohta--thu-muc-hop-le-p *ohta-root-dir*))
      (ohta--bo-gach-cuoi *ohta-root-dir*)
    )
    ((setq ff (ohta--thu-muc-loader))
      ff
    )
    ((and (setq reg (vl-registry-read *ohta-reg-key* "RootDir"))
          (ohta--thu-muc-hop-le-p reg)
     )
      (ohta--bo-gach-cuoi reg)
    )
    (T
      (setq dwg (getvar "DWGPREFIX"))
      (setq candidates
        (list
          (if dwg (strcat (ohta--bo-gach-cuoi dwg) "\\OHTA_TOOL") nil)
          (if dwg (ohta--bo-gach-cuoi dwg) nil)
          "D:\\OneDrive - OFT\\laptrinhlisp\\OHTA_TOOL"
          "C:\\Users\\oftby\\OneDrive - OFT\\laptrinhlisp\\OHTA_TOOL"
          "C:\\OHTA_TOOL"
          "D:\\OHTA_TOOL"
        )
      )
      (setq found nil)
      (foreach c candidates
        (if (and (not found) c (ohta--thu-muc-hop-le-p c))
          (setq found (ohta--bo-gach-cuoi c))
        )
      )
      (if (not found)
        (progn
          (setq picked
            (getfiled
              "Chon file OHTA_Loader.lsp trong thu muc du an OHTA_TOOL"
              "OHTA_Loader.lsp"
              "lsp"
              0
            )
          )
          (if (and picked (ohta--thu-muc-hop-le-p (vl-filename-directory picked)))
            (setq found (ohta--bo-gach-cuoi (vl-filename-directory picked)))
          )
        )
      )
      found
    )
  )
)

(defun ohta--duong-dan-dll ( root / sub p )
  (if root
    (progn
      (setq sub (if (ohta--la-zwcad-p) "ZwCAD" "AutoCAD")
            p   (strcat (ohta--bo-gach-cuoi root) "\\_system\\bin\\" sub "\\OHTATOOL.dll")
      )
      (if (findfile p) p nil)
    )
    nil
  )
)

(defun ohta--nap-grotool ( root / p )
  (setq p (strcat (ohta--bo-gach-cuoi root) "\\03_Guro\\bin\\"
                  (if (ohta--la-zwcad-p) "ZwCAD" "AutoCAD") "\\GROTOOL.dll"))
  (if (and (findfile p) (not (vl-symbol-value 'gro_net_cong_tac)))
    (vl-catch-all-apply 'vl-cmdf (list "NETLOAD" p))
  )
)

(defun ohta--nap-net ( / root dll old-ce old-fd )
  (setq root (ohta--tim-root-dir))
  (if root
    (progn
      (setq *ohta-root-dir* root)
      (vl-catch-all-apply 'vl-registry-write (list *ohta-reg-key* "RootDir" root))
    )
  )
  (if (or (vl-symbol-value 'ohta_net_open) (vl-bb-ref 'ohta--net-da-nap))
    T
    (if (not root)
      (progn
        (alert "Khong tim thay thu muc du an OHTA_TOOL!\nHay dat OHTA_TOOL vao Support File Search Path hoac chon dung OHTA_Loader.lsp.")
        nil
      )
      (progn
        (setq dll (ohta--duong-dan-dll root))
        (if (not dll)
          (progn
            (alert
              (strcat
                "Chua tim thay file DLL bien dich cho "
                (if (ohta--la-zwcad-p) "ZWCAD" "AutoCAD")
                "!\nHay chay script: OHTA_TOOL\\build_ohta.ps1"
              )
            )
            nil
          )
          (progn
            (setq old-ce (getvar "CMDECHO")
                  old-fd (getvar "FILEDIA")
            )
            (setvar "CMDECHO" 0)
            (setvar "FILEDIA" 0)
            (vl-catch-all-apply 'vl-cmdf (list "NETLOAD" (vl-string-translate "/" "\\" dll)))
            (ohta--nap-grotool root)
            (setvar "FILEDIA" old-fd)
            (setvar "CMDECHO" old-ce)
            (if (vl-symbol-value 'ohta_net_open)
              (progn
                (vl-bb-set 'ohta--net-da-nap T)
                (vl-bb-set 'ohta--net-dll dll)
                (princ (strcat "\n[OHTA] Da nap ban .NET: " dll))
                T
              )
              (progn
                (princ (strcat "\n[OHTA] Khong nap duoc " dll))
                (princ "\n[OHTA] Go NETLOAD va chon file tren de xem thong bao loi chi tiet cua ZWCAD/AutoCAD.")
                nil
              )
            )
          )
        )
      )
    )
  )
)

(defun c:OHTA ( / *error* old-ce )
  (setq old-ce (getvar "CMDECHO"))
  (defun *error* ( msg )
    (if old-ce (setvar "CMDECHO" old-ce))
    (if (and msg (not (wcmatch (strcase msg) "*BREAK*,*CANCEL*,*EXIT*")))
      (princ (strcat "\n[OHTA] Loi: " msg))
    )
    (princ)
  )
  (if (ohta--nap-net)
    (if (vl-symbol-value 'ohta_net_open)
      (vl-catch-all-apply 'ohta_net_open nil)
      (progn
        (setvar "CMDECHO" 0)
        (vl-catch-all-apply 'vl-cmdf (list "OHTA_OPEN"))
        (setvar "CMDECHO" old-ce)
      )
    )
  )
  (princ)
)

(defun c:OHTARELOAD ( / *error* old-ce )
  (setq old-ce (getvar "CMDECHO"))
  (defun *error* ( msg )
    (if old-ce (setvar "CMDECHO" old-ce))
    (princ)
  )
  (if (ohta--nap-net)
    (if (vl-symbol-value 'ohta_net_reload)
      (vl-catch-all-apply 'ohta_net_reload nil)
      (progn
        (setvar "CMDECHO" 0)
        (vl-catch-all-apply 'vl-cmdf (list "OHTA_RELOAD"))
        (setvar "CMDECHO" old-ce)
      )
    )
  )
  (princ)
)

(defun c:OHTACLOSE ( / *error* old-ce )
  (setq old-ce (getvar "CMDECHO"))
  (defun *error* ( msg )
    (if old-ce (setvar "CMDECHO" old-ce))
    (princ)
  )
  (if (ohta--nap-net)
    (if (vl-symbol-value 'ohta_net_close)
      (vl-catch-all-apply 'ohta_net_close nil)
      (progn
        (setvar "CMDECHO" 0)
        (vl-catch-all-apply 'vl-cmdf (list "OHTA_CLOSE"))
        (setvar "CMDECHO" old-ce)
      )
    )
  )
  (princ)
)

(defun c:OHTAINFO ( / *error* old-ce )
  (setq old-ce (getvar "CMDECHO"))
  (defun *error* ( msg )
    (if old-ce (setvar "CMDECHO" old-ce))
    (princ)
  )
  (if (ohta--nap-net)
    (if (vl-symbol-value 'ohta_net_info)
      (vl-catch-all-apply 'ohta_net_info nil)
      (progn
        (setvar "CMDECHO" 0)
        (vl-catch-all-apply 'vl-cmdf (list "OHTA_INFO"))
        (setvar "CMDECHO" old-ce)
      )
    )
  )
  (princ)
)

(defun c:OHTAUPDATE ( / *error* old-ce )
  (setq old-ce (getvar "CMDECHO"))
  (defun *error* ( msg )
    (if old-ce (setvar "CMDECHO" old-ce))
    (princ)
  )
  (if (ohta--nap-net)
    (if (vl-symbol-value 'ohta_net_update)
      (vl-catch-all-apply 'ohta_net_update nil)
      (progn
        (setvar "CMDECHO" 0)
        (vl-catch-all-apply 'vl-cmdf (list "OHTA_UPDATE"))
        (setvar "CMDECHO" old-ce)
      )
    )
  )
  (princ)
)

(defun c:OHTAROLLBACK ( / *error* old-ce )
  (setq old-ce (getvar "CMDECHO"))
  (defun *error* ( msg )
    (if old-ce (setvar "CMDECHO" old-ce))
    (princ)
  )
  (if (ohta--nap-net)
    (if (vl-symbol-value 'ohta_net_rollback)
      (vl-catch-all-apply 'ohta_net_rollback nil)
      (progn
        (setvar "CMDECHO" 0)
        (vl-catch-all-apply 'vl-cmdf (list "OHTA_ROLLBACK"))
        (setvar "CMDECHO" old-ce)
      )
    )
  )
  (princ)
)

(defun ohta--kiem-tra-cap-nhat ( / root )
  (setq root (cond
               ((and *ohta-root-dir* (ohta--thu-muc-hop-le-p *ohta-root-dir*)) *ohta-root-dir*)
               ((ohta--thu-muc-loader))
             )
  )
  (if (and root (ohta--duong-dan-dll root))
    (progn
      (setq *ohta-root-dir* root)
      (if (and (not (vl-catch-all-error-p (vl-catch-all-apply 'ohta--nap-net nil)))
               (vl-symbol-value 'ohta_net_update_check))
        (vl-catch-all-apply 'ohta_net_update_check nil)
      )
    )
  )
  (princ)
)

(if (setq *ohta-root-dir* (ohta--thu-muc-loader))
  (vl-catch-all-apply 'vl-registry-write (list *ohta-reg-key* "RootDir" *ohta-root-dir*))
)
(if (and *ohta-root-dir* (vl-bb-ref 'ohta--net-dll) (ohta--duong-dan-dll *ohta-root-dir*)
         (/= (strcase (vl-bb-ref 'ohta--net-dll)) (strcase (ohta--duong-dan-dll *ohta-root-dir*))))
  (princ (strcat "\n[OHTA TOOL] DLL dang chay tu " (vl-bb-ref 'ohta--net-dll)
                 "\n[OHTA TOOL] Khoi dong lai CAD de nap DLL tai thu muc moi: " *ohta-root-dir*))
)

(defun ohta--nap-autoload ( / root reg d f )
  (setq root (cond
               (*ohta-root-dir*)
               ((and (setq reg (vl-registry-read *ohta-reg-key* "RootDir"))
                     (ohta--thu-muc-hop-le-p reg))
                 (ohta--bo-gach-cuoi reg)
               )
             )
  )
  (if (and root (not *ohta-root-dir*))
    (setq *ohta-root-dir* root)
  )
  (if root
    (foreach d (vl-directory-files root nil -1)
      (if (and (not (wcmatch d "_*,.*"))
               (setq f (findfile (strcat root "\\" d "\\lisp\\autoload.lsp")))
          )
        (if (vl-catch-all-error-p (vl-catch-all-apply 'load (list f)))
          (princ (strcat "\n[OHTA TOOL] Loi khi nap " f))
        )
      )
    )
  )
)
(ohta--nap-autoload)

(if (and (listp S::STARTUP)
         (not (member '(ohta--kiem-tra-cap-nhat) S::STARTUP)))
  (vl-catch-all-apply
    '(lambda ()
       (setq S::STARTUP (append (if S::STARTUP S::STARTUP '(nil)) '((ohta--kiem-tra-cap-nhat))))
     )
  )
)

(princ "\n[OHTA TOOL] Da nap OHTA_Loader.lsp. Go lenh OHTA de mo Tool Palettes (OHTARELOAD de lam moi Tab).\n")
(princ)

