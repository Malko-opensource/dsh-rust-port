use crate::data_values::Declaration as D;

pub static DECLARATIONS: &[(&str, bool, bool, D)] = &[
    ("DEFAULT_ROOT", true, false, D::Text("/dsh")),
    ("IMAGE_FILE_NAME", true, false, D::Text("vfs-image.tar.gz")),
    ("IMAGE_MANIFEST_PATH", true, false, D::Text("config/vfs-manifest.json")),
    ("IMAGE_LAZY_DIRECTORY", true, false, D::Text("lazy")),
    ("IMAGE_HOME_DIRECTORY", true, false, D::Text("home")),
    ("PLATFORM_ENTRY_CONFIG", true, false, D::Object(&[("session-persistence-jsonl", D::Object(&[("compression", D::Text("none"))]))])),
    ("IMAGE_EMPTY_DIRECTORIES", true, false, D::Array(&[D::Text("home/"),
D::Text("workspace/"),
D::Text("tmp/")])),
    ("IMAGE_OVERLAY_DIRECTORIES", true, false, D::Array(&[D::Text("home"),
D::Text("workspace")])),
    ("LOWERING_VERSION", true, false, D::Text("dsh-worker-transform/1")),
    ("WRAPPER_PARAMS", true, false, D::Array(&[D::Text("exports"),
D::Text("require"),
D::Text("module"),
D::Text("__filename"),
D::Text("__dirname"),
D::Text("__dsh$meta"),
D::Text("__als")])),
];
