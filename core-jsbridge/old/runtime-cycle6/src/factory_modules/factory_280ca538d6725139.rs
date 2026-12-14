use crate::factory_bindings::{Definition, Expr as E, Recipe};
static RECIPE: Recipe = Recipe { message: &[&[119, 101, 98, 45, 112, 114, 101, 118, 105, 101, 119, 58, 32], &[46], &[32, 105, 115, 32, 110, 111, 116, 32, 97, 118, 97, 105, 108, 97, 98, 108, 101, 32, 105, 110, 32, 116, 104, 101, 32, 119, 111, 114, 107, 101, 114, 32, 104, 111, 115, 116]], substitutions: &[0, 1], field: "code", value: &[69, 82, 82, 95, 70, 69, 65, 84, 85, 82, 69, 95, 85, 78, 65, 86, 65, 73, 76, 65, 66, 76, 69, 95, 79, 78, 95, 80, 76, 65, 84, 70, 79, 82, 77], closure_name: "refuse" };
pub static DEFINITION: Definition = Definition {
    path: "packages/experimental/webworker-runtime/src/node/notImplementedFail.ts",
    imports: &[],
    bindings: &[
        ("notImplementedFail", E::Factory("notImplementedFail", &RECIPE)),
        ("notAvailableError", E::ErrorProducer("notAvailableError", &RECIPE)),
        ("FEATURE_UNAVAILABLE_ON_PLATFORM", E::Text(&[69, 82, 82, 95, 70, 69, 65, 84, 85, 82, 69, 95, 85, 78, 65, 86, 65, 73, 76, 65, 66, 76, 69, 95, 79, 78, 95, 80, 76, 65, 84, 70, 79, 82, 77])),
    ],
    exports: &[("notImplementedFail", "notImplementedFail"), ("notAvailableError", "notAvailableError")],
};
