use crate::data_values::Declaration as D;

pub static DECLARATIONS: &[(&str, bool, bool, D)] = &[
    ("FETCH_TOPICS", true, false, D::Array(&[D::Text("fetch/start"),
D::Text("fetch/request-body-chunk"),
D::Text("fetch/request-body-end"),
D::Text("fetch/response"),
D::Text("fetch/response-body-chunk"),
D::Text("fetch/end"),
D::Text("fetch/error")])),
];
