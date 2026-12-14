use super::*;
use std::io::Cursor;
use zip::{write::SimpleFileOptions, ZipWriter};
fn budget() -> Budget<'static> {
    Budget {
        until: Instant::now() + Duration::from_secs(10),
        cancelled: &|| false,
    }
}
fn archive(parts: &[(&str, &str)]) -> Vec<u8> {
    let mut out = ZipWriter::new(Cursor::new(Vec::new()));
    for (name, data) in parts {
        out.start_file(*name, SimpleFileOptions::default()).unwrap();
        out.write_all(data.as_bytes()).unwrap();
    }
    out.finish().unwrap().into_inner()
}
#[test]
fn preflight_distinguishes_legacy_headers_and_bounded_xml_font_metadata() {
    let mut ole = vec![0u8; 1024];
    ole[..8].copy_from_slice(contract::SIGNATURE);
    for (offset, value) in [(26, 3u16), (28, 65534), (30, 9), (32, 6)] {
        ole[offset..offset + 2].copy_from_slice(&value.to_le_bytes());
    }
    let options = EngineOptions::default();
    assert!(preflight::inspect(&ole, "doc", &options, &budget())
        .unwrap()
        .families
        .is_empty());
    ole.pop();
    assert!(
        matches!(preflight::inspect(&ole,"doc",&options,&budget()),Err(KitFailure::Code(code)) if code=="invalid-document")
    );
    let data = archive(&[
        ("_rels/.rels", ""),
        ("[Content_Types].xml", contract::MAIN_PARTS[0].2),
        (
            "word/document.xml",
            r#"<w:rFonts xmlns:w="urn:wordprocessingml/2006/main" w:ascii="A;+mn-ea; ＦＯＮＴ ">東</w:rFonts>"#,
        ),
        (
            "word/fontTable.xml",
            r#"<w:rFonts xmlns:w="urn:wordprocessingml/main" w:ascii="ignored"/>"#,
        ),
    ]);
    let parsed = preflight::inspect(&data, "docx", &options, &budget()).unwrap();
    assert_eq!(
        parsed
            .families
            .keys()
            .map(String::as_str)
            .collect::<Vec<_>>(),
        ["a", "font"]
    );
    assert!(parsed.points.contains(&'東'));
    for limits in [
        EngineOptions {
            max_archive_entries: 3,
            ..Default::default()
        },
        EngineOptions {
            max_uncompressed_bytes: 8,
            ..Default::default()
        },
    ] {
        assert!(
            matches!(preflight::inspect(&data,"docx",&limits,&budget()),Err(KitFailure::Code(code)) if code=="invalid-document")
        );
    }
}
#[test]
fn pdf_requires_resolvable_catalog_page_tree_and_direct_page_count() {
    let mut data = b"%PDF-1.7\n".to_vec();
    let catalog = data.len();
    data.extend_from_slice(b"1 0 obj\n<< /Type /Catalog /Pages 2 0 R >>\nendobj\n");
    let pages = data.len();
    data.extend_from_slice(b"2 0 obj\n<< /Type /Pages /Count 7 >>\nendobj\n");
    let table = data.len();
    let cross=format!("xref\n0 3\n0000000000 65535 f\n{catalog:010} 00000 n\n{pages:010} 00000 n\ntrailer\n<< /Root 1 0 R >>\nstartxref\n{table}\n%%EOF\n");
    data.extend_from_slice(cross.as_bytes());
    assert_eq!(pdf::page_count(&data).unwrap(), 7);
    data[pages] = b'9';
    assert!(pdf::page_count(&data).is_err());
}
