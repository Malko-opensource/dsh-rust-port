use crate::data_values::Declaration as D;

pub static DECLARATIONS: &[(&str, bool, bool, D)] = &[
    ("rgPath", true, false, D::Text("/dsh/bin/rg")),
    ("__esModule", true, false, D::Bool(true)),
    ("default", true, true, D::Object(&[("rgPath", D::Ref("rgPath"))])),
];

pub fn default_export(realm: &mut crate::data_values::Modules) -> crate::data_values::Value {
    realm.load("packages/experimental/webworker-runtime/src/node/external_packages/ripgrep.ts").expect("registered data module")["default"].clone()
}
