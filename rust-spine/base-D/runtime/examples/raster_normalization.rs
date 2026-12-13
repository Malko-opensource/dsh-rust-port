use base64::{engine::general_purpose::STANDARD, Engine};
use ported_runtime::{
    attachment_store::{ImageInput, StoreFailure},
    raster::{self, Policy, Settings},
    read_image::{Limits, MediaType},
    wire::{MaybeMissing, WireText},
};
use serde::{Deserialize, Serialize};
use serde_json::value::{to_raw_value, RawValue};
use std::io;
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Input {
    data: String,
    media_type: MediaType,
    #[serde(default)]
    name: MaybeMissing<WireText>,
    limits: Limits,
    policy: Policy,
}
#[derive(Deserialize)]
struct Cases {
    images: Vec<Input>,
    geometry: Vec<(f64, f64, f64, Option<f64>, Option<f64>)>,
    edges: Vec<(f64, f64, f64)>,
}
fn raw(x: impl Serialize) -> Box<RawValue> {
    to_raw_value(&x).unwrap()
}
#[derive(Serialize)]
struct Object {
    data: String,
    #[serde(rename = "ref")]
    reference: ported_runtime::read_image::AttachmentRef,
}
fn main() {
    let input: Cases = serde_json::from_reader(io::stdin().lock()).unwrap();
    let images:Vec<_>=input.images.into_iter().map(|i|match raster::prepare(
        ImageInput{data:STANDARD.decode(i.data).unwrap(),media_type:i.media_type,name:i.name},
        &Settings{limits:i.limits,policy:i.policy}){
        Ok(p)=>raw(Object{data:STANDARD.encode(p.data),reference:p.reference}),
        Err(StoreFailure::Attachment(e))=>raw(serde_json::json!({"code":e.field("code"),"message":e.message_string(),"cause":std::error::Error::source(&e).map(ToString::to_string)})),
        Err(e)=>panic!("unexpected raster failure: {e:?}")
    }).collect();
    let geometry: Vec<_> = input
        .geometry
        .into_iter()
        .map(|(w, h, p, m, n)| raster::request_image_dimensions(w, h, p, m, n))
        .collect();
    let edges: Vec<_> = input
        .edges
        .into_iter()
        .map(|(w, h, e)| raster::long_edge_dimensions(w, h, e))
        .collect();
    #[derive(Serialize)]
    struct Report {
        images: Vec<Box<RawValue>>,
        geometry: Vec<raster::Dimensions>,
        edges: Vec<raster::Dimensions>,
    }
    serde_json::to_writer(
        io::stdout().lock(),
        &Report {
            images,
            geometry,
            edges,
        },
    )
    .unwrap();
}
