use lopdf::{Bookmark, Document, Object, ObjectId};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

pub fn gop_pdf(vao: &[PathBuf], ra: &Path, python_exe: Option<&str>) -> Result<(), String> {
    if vao.is_empty() {
        return Err("Không có tệp PDF đầu vào để gộp.".into());
    }
    if let Some(parent) = ra.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let tam = ra.with_extension("PDF.tmp");
    if tam.exists() {
        let _ = std::fs::remove_file(&tam);
    }

    match gop_pdf_lopdf(vao, &tam) {
        Ok(()) => {
            if ra.exists() {
                let _ = std::fs::remove_file(ra);
            }
            std::fs::rename(&tam, ra).map_err(|e| format!("Không ghi được {}: {e}", ra.display()))
        }
        Err(err_lopdf) => {
            let _ = std::fs::remove_file(&tam);
            if let Some(py) = python_exe {
                if gop_pdf_pymupdf(py, vao, &tam).is_ok() {
                    if ra.exists() {
                        let _ = std::fs::remove_file(ra);
                    }
                    return std::fs::rename(&tam, ra)
                        .map_err(|e| format!("Không ghi được {}: {e}", ra.display()));
                }
            }
            Err(err_lopdf)
        }
    }
}

/// Cắt `vao` lấy các trang `tu..=den` (đếm từ 1) ghi ra `ra`.
pub fn cat_trang(vao: &Path, tu: u32, den: u32, ra: &Path) -> Result<(), String> {
    let mut doc = Document::load(vao).map_err(|e| format!("Không đọc được PDF {}: {e}", vao.display()))?;
    let bo: Vec<u32> = doc.get_pages().keys().copied().filter(|n| *n < tu || *n > den).collect();
    if bo.len() == doc.get_pages().len() {
        return Err(format!("{}: không có trang {tu}-{den}", vao.display()));
    }
    doc.delete_pages(&bo);
    doc.prune_objects();
    doc.save(ra).map(|_| ()).map_err(|e| format!("Không ghi được {}: {e}", ra.display()))
}

/// Số trang của một PDF.
pub fn so_trang(f: &Path) -> Result<u32, String> {
    Document::load(f).map(|d| d.get_pages().len() as u32).map_err(|e| format!("Không đọc được PDF {}: {e}", f.display()))
}

fn gop_pdf_lopdf(vao: &[PathBuf], ra: &Path) -> Result<(), String> {
    let mut max_id = 1u32;
    let mut documents_pages: BTreeMap<ObjectId, Object> = BTreeMap::new();
    let mut documents_objects: BTreeMap<ObjectId, Object> = BTreeMap::new();
    let mut bookmarks: Vec<(ObjectId, String)> = Vec::new();

    for path in vao {
        let mut doc = Document::load(path)
            .map_err(|e| format!("Không đọc được PDF {}: {e}", path.display()))?;
        doc.renumber_objects_with(max_id);
        max_id = doc.max_id + 1;

        let title = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("PDF")
            .to_string();
        let mut first_page: Option<ObjectId> = None;

        for (_page_num, page_id) in doc.get_pages() {
            if let Ok(obj) = doc.get_object(page_id) {
                if first_page.is_none() {
                    first_page = Some(page_id);
                }
                documents_pages.insert(page_id, obj.clone());
            }
        }
        if let Some(fp) = first_page {
            bookmarks.push((fp, title));
        }

        documents_objects.extend(doc.objects);
    }

    let mut document = Document::with_version("1.5");
    let mut catalog_object: Option<(ObjectId, Object)> = None;
    let mut pages_object: Option<(ObjectId, Object)> = None;

    for (object_id, object) in documents_objects {
        match object.type_name().unwrap_or("") {
            "Catalog" => {
                if catalog_object.is_none() {
                    catalog_object = Some((object_id, object));
                }
            }
            "Pages" => {
                if let Ok(dictionary) = object.as_dict() {
                    let mut dictionary = dictionary.clone();
                    if let Some((_, ref existing)) = pages_object {
                        if let Ok(old_dictionary) = existing.as_dict() {
                            dictionary.extend(old_dictionary);
                        }
                    }
                    pages_object = Some((
                        if let Some((id, _)) = pages_object {
                            id
                        } else {
                            object_id
                        },
                        Object::Dictionary(dictionary),
                    ));
                }
            }
            "Page" | "Outlines" | "Outline" => {}
            _ => {
                document.objects.insert(object_id, object);
            }
        }
    }

    let Some((pages_id, pages_obj)) = pages_object else {
        return Err("Tài liệu PDF không có cây /Pages hợp lệ.".into());
    };
    let Some((catalog_id, catalog_obj)) = catalog_object else {
        return Err("Tài liệu PDF không có /Catalog hợp lệ.".into());
    };

    for (object_id, object) in documents_pages.iter() {
        if let Ok(dictionary) = object.as_dict() {
            let mut dictionary = dictionary.clone();
            dictionary.set("Parent", pages_id);
            document
                .objects
                .insert(*object_id, Object::Dictionary(dictionary));
        }
    }

    if let Ok(dictionary) = pages_obj.as_dict() {
        let mut dictionary = dictionary.clone();
        dictionary.set("Count", documents_pages.len() as u32);
        dictionary.set(
            "Kids",
            documents_pages
                .keys()
                .map(|id| Object::Reference(*id))
                .collect::<Vec<_>>(),
        );
        document
            .objects
            .insert(pages_id, Object::Dictionary(dictionary));
    }

    if let Ok(dictionary) = catalog_obj.as_dict() {
        let mut dictionary = dictionary.clone();
        dictionary.set("Pages", pages_id);
        dictionary.remove(b"Outlines");
        document
            .objects
            .insert(catalog_id, Object::Dictionary(dictionary));
    }

    document.trailer.set("Root", catalog_id);
    document.max_id = max_id.max(document.objects.keys().map(|(id, _)| *id).max().unwrap_or(1));
    document.renumber_objects();
    document.adjust_zero_pages();

    for (page_id, title) in bookmarks {
        if document.objects.contains_key(&page_id) {
            let bm = Bookmark::new(title, [0.0, 0.0, 1.0], 0, page_id);
            document.add_bookmark(bm, None);
        }
    }
    if let Some(n) = document.build_outline() {
        if let Ok(Object::Dictionary(dict)) = document.get_object_mut(catalog_id) {
            dict.set("Outlines", Object::Reference(n));
        }
    }
    document.compress();
    document
        .save(ra)
        .map(|_| ())
        .map_err(|e| format!("Không lưu được PDF gộp {}: {e}", ra.display()))
}

fn gop_pdf_pymupdf(python_exe: &str, vao: &[PathBuf], ra: &Path) -> Result<(), String> {
    let mut parts: Vec<&str> = python_exe.split_whitespace().collect();
    let exe = parts.remove(0);
    let script = r#"
import sys, fitz
out = fitz.open()
for f in sys.argv[2:]:
    with fitz.open(f) as src:
        out.insert_pdf(src)
out.save(sys.argv[1])
"#;
    let mut cmd = crate::lenh_an(exe);
    for a in parts {
        cmd.arg(a);
    }
    cmd.arg("-c").arg(script).arg(ra);
    for p in vao {
        cmd.arg(p);
    }
    let out = cmd.output().map_err(|e| e.to_string())?;
    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr).trim().to_string());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use lopdf::{dictionary, content::Content};

    fn tao_pdf_don_gian(path: &Path) {
        let mut doc = Document::with_version("1.5");
        let pages_id = doc.new_object_id();
        let content_id = doc.add_object(lopdf::Stream::new(dictionary! {}, Content { operations: vec![] }.encode().unwrap()));
        let page_id = doc.add_object(dictionary! {
            "Type" => "Page",
            "Parent" => pages_id,
            "MediaBox" => vec![0.into(), 0.into(), 595.into(), 842.into()],
            "Contents" => content_id,
        });
        let pages = dictionary! {
            "Type" => "Pages",
            "Kids" => vec![page_id.into()],
            "Count" => 1,
        };
        doc.objects.insert(pages_id, Object::Dictionary(pages));
        let catalog_id = doc.add_object(dictionary! {
            "Type" => "Catalog",
            "Pages" => pages_id,
        });
        doc.trailer.set("Root", catalog_id);
        doc.save(path).unwrap();
    }

    #[test]
    fn cat_trang_lay_dung_so_trang() {
        let dir = std::env::temp_dir().join(format!("ohta_pdf_cat_{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        let (a, b, ab) = (dir.join("a.pdf"), dir.join("b.pdf"), dir.join("ab.pdf"));
        tao_pdf_don_gian(&a);
        tao_pdf_don_gian(&b);
        gop_pdf(&[a.clone(), b, a], &ab, None).unwrap();
        assert_eq!(so_trang(&ab).unwrap(), 3);
        let dau = dir.join("dau.pdf");
        cat_trang(&ab, 1, 2, &dau).unwrap();
        assert_eq!(so_trang(&dau).unwrap(), 2);
        let sau = dir.join("sau.pdf");
        cat_trang(&ab, 3, 3, &sau).unwrap();
        assert_eq!(so_trang(&sau).unwrap(), 1);
        assert!(cat_trang(&ab, 4, 9, &dir.join("x.pdf")).is_err());
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn gop_hai_pdf_thanh_hai_trang() {
        let dir = std::env::temp_dir().join(format!("ohta_pdf_test_{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        let p1 = dir.join("a.pdf");
        let p2 = dir.join("b.pdf");
        let out = dir.join("out-番号.PDF");
        tao_pdf_don_gian(&p1);
        tao_pdf_don_gian(&p2);
        gop_pdf(&[p1, p2], &out, None).expect("gop_pdf thanh cong");
        let merged = Document::load(&out).expect("mo lai PDF da gop");
        assert_eq!(merged.get_pages().len(), 2);
        let _ = std::fs::remove_dir_all(dir);
    }
}
