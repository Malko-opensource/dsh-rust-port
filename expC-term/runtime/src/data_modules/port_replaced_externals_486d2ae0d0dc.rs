use crate::data_values::Declaration as D;

pub static DECLARATIONS: &[(&str, bool, bool, D)] = &[
    ("REPLACED_EXTERNAL_PACKAGES", true, false, D::Array(&[D::Text("@earendil-works/pi-ai"),
D::Text("@earendil-works/pi-coding-agent"),
D::Text("@vscode/ripgrep"),
D::Text("@deepseek-ai/libreoffice-kit"),
D::Text("@deepseek-ai/libreoffice-kit/editor"),
D::Text("@deepseek-ai/node-addon-system/flock"),
D::Text("koffi"),
D::Text("node-pty"),
D::Text("execa"),
D::Text("got"),
D::Text("node-addon-require-builtin"),
D::Text("sharp"),
D::Text("ws")])),
];
