//! Port of `src/image-layout.ts` and `src/storage/paths.ts`: the image layout
//! contract shared by the packer and the worker host.

/// Default virtual root; the runtime mounts the image here unless told otherwise.
pub const DEFAULT_ROOT: &str = "/dsh";
/// Leaf name of the packed base image.
pub const IMAGE_FILE_NAME: &str = "vfs-image.tar.gz";
/// Image path of the manifest.
pub const IMAGE_MANIFEST_PATH: &str = "config/vfs-manifest.json";
/// Directory, relative to the base image URL, holding the lazy chunk archives.
pub const IMAGE_LAZY_DIRECTORY: &str = "lazy";
/// Home directory under the root.
pub const IMAGE_HOME_DIRECTORY: &str = "home";
/// Config fields the Worker requires on Loader rows, by row id, as
/// `(row id, [(field, JSON value)])` in the original's key order.
pub const PLATFORM_ENTRY_CONFIG: &[(&str, &[(&str, &str)])] =
    &[("session-persistence-jsonl", &[("compression", "\"none\"")])];
/// Working directories the host tree expects to exist, empty.
pub const IMAGE_EMPTY_DIRECTORIES: &[&str] = &["home/", "workspace/", "tmp/"];
/// Top-level directories an overlay archive may populate.
pub const IMAGE_OVERLAY_DIRECTORIES: &[&str] = &["home", "workspace"];
/// Identity of the lowered code shape recorded in the image manifest.
pub const LOWERING_VERSION: &str = "dsh-worker-transform/1";
/// Free variables a lowered body expects from its wrapper, in order.
pub const WRAPPER_PARAMS: &[&str] = &[
    "exports",
    "require",
    "module",
    "__filename",
    "__dirname",
    "__dsh$meta",
    "__als",
];

/// `src/storage/paths.ts`: virtual filesystem root.
pub const DSH_ROOT: &str = "/dsh";
/// `$DSH_HOME` inside the image.
pub const DSH_HOME: &str = "/dsh/home";
/// Flat package tree resolved by the worker module loader.
pub const DSH_NODE_MODULES: &str = "/dsh/node_modules";
/// Image configuration directory.
pub const DSH_CONFIG: &str = "/dsh/config";
/// Default (empty) workspace directory.
pub const DSH_WORKSPACE: &str = "/dsh/workspace";
/// Temporary directory reported by `os.tmpdir()`.
pub const DSH_TMP: &str = "/dsh/tmp";
