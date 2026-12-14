//! Uses the actual staged native engine on Windows; all artifacts live in private temp directories.
use ported_runtime::{
    office_kit_engine::{EngineOptions, NativeKitRenderer},
    office_preview::{KitFailure, KitRenderer},
    wire::WireText,
};
use std::{fs, io::Write, path::Path};
use zip::{write::SimpleFileOptions, ZipWriter};

fn document(path: &Path) {
    let mut zip = ZipWriter::new(fs::File::create(path).unwrap());
    let parts = [
        (
            "[Content_Types].xml",
            r#"<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/></Types>"#,
        ),
        (
            "_rels/.rels",
            r#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="word/document.xml"/></Relationships>"#,
        ),
        (
            "word/document.xml",
            r#"<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:body><w:p><w:r><w:rPr><w:rFonts w:ascii="OfficeAdapterMissingFontTestingOnly"/></w:rPr><w:t>Windows preview</w:t></w:r></w:p></w:body></w:document>"#,
        ),
    ];
    for (name, text) in parts {
        zip.start_file(name, SimpleFileOptions::default()).unwrap();
        zip.write_all(text.as_bytes()).unwrap();
    }
    zip.finish().unwrap();
}
#[test]
fn published_windows_engine_converts_a_real_docx_and_returns_its_missing_font() {
    if !cfg!(windows) {
        return;
    }
    let package = Path::new(env!("CARGO_MANIFEST_DIR")).join("../node_modules/.dsh-office-kit");
    let engine = NativeKitRenderer::new(package, EngineOptions::default());
    let root = tempfile::tempdir().unwrap();
    let input = root.path().join("文書.docx");
    let output = root.path().join("오피스.pdf");
    document(&input);
    let missing = engine.render(&input, &output, &|| false).unwrap();
    assert_eq!(
        missing,
        [WireText::from("OfficeAdapterMissingFontTestingOnly")]
    );
    let pdf = fs::read(&output).unwrap();
    assert!(pdf.starts_with(b"%PDF-"));
    assert!(pdf.windows(5).any(|p| p == b"%%EOF"));
    assert!(engine.render(&input, &output, &|| false).is_err());
    assert_eq!(fs::read(&output).unwrap(), pdf);
}
#[test]
fn missing_installation_does_not_read_sources_or_create_output() {
    let root = tempfile::tempdir().unwrap();
    let engine = NativeKitRenderer::new(root.path().join("missing"), EngineOptions::default());
    let output = root.path().join("out.pdf");
    assert!(
        matches!(engine.render(&root.path().join("missing.doc"),&output,&||false),Err(KitFailure::Code(code)) if code=="unavailable")
    );
    assert!(!output.exists());
}
#[test]
fn invalid_policy_and_already_cancelled_call_never_spawn() {
    let root = tempfile::tempdir().unwrap();
    let config: EngineOptions = serde_json::from_str(
        r#"{"timeoutMs":0,"maxArchiveEntries":12,"fontFallbacks":[["A","B"]]}"#,
    )
    .unwrap();
    assert_eq!(config.max_archive_entries, 12);
    let engine = NativeKitRenderer::new(root.path().to_owned(), config);
    assert!(matches!(
        engine.render(
            &root.path().join("x.doc"),
            &root.path().join("out.pdf"),
            &|| false
        ),
        Err(KitFailure::InvalidArgument)
    ));
    assert!(matches!(
        engine.render(
            &root.path().join("x.doc"),
            &root.path().join("out.pdf"),
            &|| true
        ),
        Err(KitFailure::Other)
    ));
}
