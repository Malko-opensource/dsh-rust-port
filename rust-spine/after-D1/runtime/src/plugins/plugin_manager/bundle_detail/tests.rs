//! bundle-detail.spec.ts and the plugin-detail document cases, with CDN
//! answers recorded by a fake fetcher (no network).
use super::super::operations::tests::fixture;
use super::super::profile::ProfileFacts;
use super::super::service::{Config, PluginManager};
use super::*;
use crate::plugin_host::{Root, RootFacts};
use std::fs;
use std::sync::Mutex;

struct Recorded {
    calls: Mutex<Vec<String>>,
    answer: Box<dyn Fn(&str) -> Result<FetchedBody, DetailFailure> + Send + Sync>,
}

impl Fetcher for Recorded {
    fn get(&self, url: String, _max: u64, _timeout: Duration, _signal: Option<Signal>) -> BoxFuture<'static, Result<FetchedBody, DetailFailure>> {
        self.calls.lock().unwrap().push(url.clone());
        let answer = (self.answer)(&url);
        Box::pin(async move { answer })
    }
}

fn recorded(answer: impl Fn(&str) -> Result<FetchedBody, DetailFailure> + Send + Sync + 'static) -> Arc<Recorded> {
    Arc::new(Recorded { calls: Mutex::default(), answer: Box::new(answer) })
}

fn write_bundle(dir: &Path, name: &str, files: &[(&str, &str)]) {
    let root = dir.join("node_modules").join(name);
    for (file, contents) in std::iter::once(&("cordis.patch.yml", "[]")).chain(files) {
        let path = root.join(file);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, contents).unwrap();
    }
    fs::write(root.join("package.json"), json!({"name": name, "version": "1.0.0", "dsh": {"bundle": {"patch": "./cordis.patch.yml"}}}).to_string()).unwrap();
}

fn manager(config: Config) -> (super::super::operations::tests::Fixture, Arc<PluginManager>) {
    let f = fixture();
    f.on("config", "echo https://registry.npmjs.org/");
    write_bundle(&f.dir, "documented", &[
        ("locale/en.json", r#"{"meta":{"detail":"guide/DETAIL.md"}}"#),
        ("locale/zh.json", r#"{"meta":{"detail":"guide/DETAIL.zh.md"}}"#),
        ("guide/DETAIL.md", "---\ntitle: x\n---\n# Documented\n\n![shot](img/shot.svg)\n"),
        ("guide/DETAIL.zh.md", "# 有说明\n"),
        ("guide/img/shot.svg", "<svg xmlns=\"http://www.w3.org/2000/svg\"/>"),
    ]);
    write_bundle(&f.dir, "plain", &[("readme.md", "# Plain")]);
    write_bundle(&f.dir, "bare", &[]);
    write_bundle(&f.dir, "broken", &[("locale/en.json", r#"{"meta":{"detail":"../outside.md"}}"#)]);
    fs::write(
        f.dir.join("package.json"),
        json!({"name": "dsh-profile-test", "dependencies": {"documented": "1.0.0", "plain": "1.0.0", "bare": "1.0.0", "broken": "1.0.0"}, "dsh": {"profile": {"bundles": []}}}).to_string(),
    )
    .unwrap();
    let ctx = Root::new(RootFacts { home: std::env::temp_dir(), cwd: "/".into(), env: Default::default(), platform: "darwin", resolve_package: Box::new(|_| None) });
    let profile = ProfileFacts { name: "test".into(), dir: f.dir.clone(), patch_path: f.dir.join("cordis.patch.yml"), started_bundles: vec![], cwd: f.cwd.clone(), home: f.dir.parent().unwrap().parent().unwrap().to_path_buf(), ..Default::default() };
    let manager = PluginManager::with_package_manager(&ctx, profile, config, f.manager.clone()).unwrap();
    (f, manager)
}

#[tokio::test]
async fn reads_an_installed_bundles_localized_detail_or_readme_without_network() {
    let (_f, m) = manager(Config::default());
    let fetcher = recorded(|_| Err(failure("network", "no network")));
    m.set_fetcher(fetcher.clone());
    assert_eq!(
        m.read_bundle_detail("documented", "en-US", &[]).await.unwrap(),
        json!({"status": "found", "origin": "locale", "path": "guide/DETAIL.md", "markdown": "# Documented\n\n![shot](img/shot.svg)\n"})
    );
    assert_eq!(m.read_bundle_detail("documented", "zh-CN", &[]).await.unwrap()["markdown"], "# 有说明\n");
    assert_eq!(m.read_bundle_detail("plain", "en", &[]).await.unwrap(), json!({"status": "found", "origin": "readme", "path": "readme.md", "markdown": "# Plain"}));
    assert_eq!(m.read_bundle_detail("bare", "en", &[]).await.unwrap(), json!({"status": "none"}));
    assert!(fetcher.calls.lock().unwrap().is_empty());
    let broken = m.read_bundle_detail("broken", "en", &[]).await.unwrap_err();
    assert_eq!((broken.code.as_str(), broken.details.clone()), ("plugin-manager/detail-unavailable", json!({"reason": "invalid"})));
    let absent = m.read_bundle_detail("absent", "en", &[]).await.unwrap_err();
    assert_eq!((absent.code.as_str(), absent.details.clone()), ("plugin-manager/unknown-bundle", json!({"name": "absent"})));
    let language = m.read_bundle_detail("plain", "x y", &[]).await.unwrap_err();
    assert_eq!((language.code.as_str(), language.details.clone()), ("plugin-manager/invalid-language", json!({"language": "x y"})));
}

#[tokio::test]
async fn serves_images_beside_a_document_and_refuses_other_paths() {
    let (_f, m) = manager(Config { detail_image_max_bytes: 20, ..Config::default() });
    let ok = m.serve_detail_file("bundle=documented&document=guide%2FDETAIL.md&path=img%2Fshot.svg").await.unwrap();
    assert_eq!(ok.status, 413);
    assert_eq!(ok.headers[0].1, "text/plain; charset=utf-8");
    assert_eq!(ok.headers[1].1, "no-store");
    assert!(ok.headers[3].1.starts_with("sandbox"));
    assert_eq!(ok.body, b"too-large");
    for query in [
        "bundle=documented&document=guide%2FDETAIL.md&path=..%2F..%2Fpackage.json",
        "bundle=documented&document=guide%2FDETAIL.md&path=img%2Fmissing.png",
        "bundle=absent&document=README.md&path=a.png",
    ] {
        assert_eq!(m.serve_detail_file(query).await.unwrap().status, 404, "{query}");
    }
    assert_eq!(m.serve_detail_file("bundle=documented&document=README.md").await.unwrap().status, 400);
    let (_g, roomy) = manager(Config::default());
    let served = roomy.serve_detail_file("bundle=documented&document=guide%2FDETAIL.md&path=img%2Fshot.svg").await.unwrap();
    assert_eq!((served.status, served.headers[0].1.as_str(), served.headers[1].1.as_str()), (200, "image/svg+xml", "no-store"));
    assert!(String::from_utf8_lossy(&served.body).contains("<svg"));
}

#[tokio::test]
async fn reads_an_offered_official_bundle_from_the_cdns_npmmirror_first_when_asked() {
    let (_f, m) = manager(Config::default());
    let name = crate::plugins::plugin_manager::catalog::package_name(&crate::plugins::plugin_manager::catalog::OFFICIAL_ON_DEMAND_CATALOG[0]).to_owned();
    let version = super::super::profile::runtime_version().unwrap();
    let readme = format!("https://registry.npmmirror.com/{name}/{version}/files/README.md");
    let fetcher = recorded(move |url| if url == readme { Ok(FetchedBody::Ok(b"# Official".to_vec())) } else { Ok(FetchedBody::Status(404)) });
    m.set_fetcher(fetcher.clone());
    assert_eq!(
        m.read_bundle_detail(&name, "en", &["npmmirror".into()]).await.unwrap(),
        json!({"status": "found", "origin": "readme", "path": "README.md", "markdown": "# Official"})
    );
    assert_eq!(fetcher.calls.lock().unwrap()[0], format!("https://registry.npmmirror.com/{name}/{version}/files/locale/en.json"));
    fetcher.calls.lock().unwrap().clear();
    let query = format!("bundle={}&document=README.md&path=a.png&sources=npmmirror", url::form_urlencoded::byte_serialize(name.as_bytes()).collect::<String>());
    assert_eq!(m.serve_detail_file(&query).await.unwrap().status, 404);
    assert_eq!(fetcher.calls.lock().unwrap()[0], format!("https://registry.npmmirror.com/{name}/{version}/files/a.png"));
    m.set_fetcher(recorded(|url| Err(failure("network", format!("Could not fetch {url}: offline")))));
    let offline = m.read_bundle_detail(&name, "en", &[]).await.unwrap_err();
    assert_eq!(offline.details, json!({"reason": "network"}));
    let query = format!("bundle={}&document=README.md&path=a.png", url::form_urlencoded::byte_serialize(name.as_bytes()).collect::<String>());
    assert_eq!(m.serve_detail_file(&query).await.unwrap().status, 502);
}

#[tokio::test]
async fn asks_the_cdns_in_configured_order_unless_one_is_preferred() {
    let (_f, m) = manager(Config { detail_npm_file_sources: vec!["unpkg".into(), "npmmirror".into()], ..Config::default() });
    let fetcher = recorded(|_| Ok(FetchedBody::Status(404)));
    m.set_fetcher(fetcher.clone());
    let name = crate::plugins::plugin_manager::catalog::package_name(&crate::plugins::plugin_manager::catalog::OFFICIAL_ON_DEMAND_CATALOG[0]).to_owned();
    let version = super::super::profile::runtime_version().unwrap();
    assert_eq!(m.read_bundle_detail(&name, "en", &[]).await.unwrap(), json!({"status": "none"}));
    assert_eq!(fetcher.calls.lock().unwrap()[0], format!("https://unpkg.com/{name}@{version}/locale/en.json"));
}

#[test]
fn chooses_languages_paths_and_images_as_plugin_detail_does() {
    assert_eq!(language_chain("zh-Hans-CN").unwrap(), ["zh-hans-cn", "zh-hans", "zh", "en"]);
    assert_eq!(language_chain("EN").unwrap(), ["en"]);
    assert!(language_chain("x y").is_err());
    assert_eq!(markdown_of("\u{FEFF}---\r\na: 1\r\n---\r\n# Hi".as_bytes()), "# Hi");
    assert_eq!(detail_image("guide/DETAIL.md", "img/a.PNG?x#y"), Some(("guide/img/a.PNG".into(), "image/png")));
    assert_eq!(detail_image("guide/DETAIL.md", "/top.svg"), Some(("top.svg".into(), "image/svg+xml")));
    assert_eq!(detail_image("DETAIL.md", "../x.png"), None);
    assert_eq!(detail_image("DETAIL.md", "x.txt"), None);
    assert_eq!(detail_image("DETAIL.md", "%E0%A4%A.png"), None);
    assert_eq!(npm_file_source_order(&["jsdelivr".into(), "unpkg".into(), "npmmirror".into()], &["npmmirror".into(), "other".into()]), ["npmmirror", "jsdelivr", "unpkg"]);
    assert_eq!(readme_name(&["README".into(), "readme.md".into(), "README.md".into()]), Some("README.md".into()));
    assert_eq!(encode_path("a b/c#d"), "a%20b/c%23d");
}

#[tokio::test]
async fn stops_a_body_without_a_length_at_its_bound() {
    use std::io::{Read, Write};
    // A local server that streams 4 KiB without Content-Length.
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let served = tokio::spawn(crate::offthread::blocking(move || {
        let (mut socket, _) = listener.accept().unwrap();
        let mut request = [0u8; 1024];
        let _ = socket.read(&mut request);
        let _ = socket.write_all(b"HTTP/1.1 200 OK\r\nConnection: close\r\n\r\n");
        for _ in 0..64 {
            if socket.write_all(&[b'x'; 64]).is_err() {
                break;
            }
        }
    }));
    let answer = HttpFetcher.get(format!("http://127.0.0.1:{port}/README.md"), 100, Duration::from_secs(5), None).await;
    assert_eq!(answer.unwrap_err().reason, "too-large");
    let _ = served.await;
}

#[tokio::test]
async fn refuses_a_local_file_over_the_bound() {
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join("big.md"), "0123456789").unwrap();
    let files = DetailFiles::Local { root: dir.path().into() };
    let read = files.read("big.md", 5, &None).await;
    assert_eq!(read.unwrap_err().reason, "too-large");
}

/// Spine ask B8 (index.ts:408-412, bundle-detail.spec.ts "registers the
/// detail-file route"): the route waits for `connection`, then serves the
/// manager's `serveDetailFile` for an owner GET and leaves with its fiber.
#[tokio::test(flavor = "current_thread")]
async fn the_detail_file_route_registers_on_the_connection() {
    use crate::plugin_host::registries::connection::{Connection, FetchRequest, SERVICE};
    let (_f, m) = manager(Config::default());
    let ctx = Root::new(RootFacts { home: std::env::temp_dir(), cwd: "/".into(), env: Default::default(), platform: "darwin", resolve_package: Box::new(|_| None) });
    let fiber = ctx
        .plugin(Arc::new(super::super::DetailFileRoute(Arc::downgrade(&m))), serde_json::Value::Null, Default::default())
        .unwrap();
    let connection = Connection::new();
    ctx.provide(SERVICE, connection.clone(), None).unwrap();
    assert_eq!(connection.paths(), [DETAIL_FILE_PATH]);
    let request = |query: &str| FetchRequest { method: "GET".into(), url: format!("{DETAIL_FILE_PATH}?{query}"), ..FetchRequest::default() };
    let served = connection.fetch(request("bundle=documented&document=guide%2FDETAIL.md&path=img%2Fshot.svg"), true).await.unwrap();
    assert_eq!(served.status, 200);
    assert!(served.headers.iter().any(|(name, value)| name == "Content-Type" && value == "image/svg+xml"), "{:?}", served.headers);
    assert!(String::from_utf8_lossy(&served.body).contains("<svg"));
    assert_eq!(connection.fetch(request("bundle=absent&document=README.md&path=a.png"), true).await.unwrap().status, 404);
    fiber.stop(&ctx);
    assert!(connection.paths().is_empty());
}
