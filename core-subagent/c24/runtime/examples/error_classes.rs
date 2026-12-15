use ported_runtime::{
    error_classes::{construct, constructor, ErrorModuleBindings, NativeCause, CODE_LISTS},
    wire::WireText,
};
use serde::{Deserialize, Serialize};
use std::io;

#[derive(Deserialize)]
struct Input {
    path: String,
    class: String,
    strings: Vec<WireText>,
    cause: u8,
    parents: Vec<String>,
}
#[derive(Serialize)]
struct Output<'a> {
    chain: Vec<(&'static str, &'static str)>,
    bindings: [bool; 4],
    #[serde(rename = "ownMessage")]
    own_message: bool,
    parents: Vec<String>,
    name: WireText,
    message: WireText,
    text: WireText,
    harness: bool,
    fields: Vec<Vec<WireText>>,
    cause: &'a str,
}

fn main() {
    let inputs: Vec<Input> = serde_json::from_reader(io::stdin().lock()).unwrap();
    let mut output = Vec::new();
    for input in inputs {
        let provided = match input.cause {
            1 => Some(NativeCause::new("identity")),
            2 => Some(NativeCause::new(())),
            _ => None,
        };
        let error = construct(&input.path, &input.class, &input.strings, provided.clone())
            .expect("generated constructor");
        assert_eq!(error.owner, input.path);
        assert_eq!(error.class, input.class);
        assert!(error.is_instance_of(&input.path, &input.class));
        assert!(!error.is_instance_of("another-package", &input.class));
        let declared = constructor(&input.path, &input.class).expect("canonical source owner");
        assert!(error
            .constructor()
            .unwrap()
            .same_identity(&declared.native_binding()));
        let first = ErrorModuleBindings::default();
        let second = ErrorModuleBindings::default();
        let binding = declared.in_realm(&first);
        let from_realm = binding.construct(&input.strings, provided.clone()).unwrap();
        assert!(from_realm.constructor().unwrap().same_identity(&binding));
        assert!(from_realm.instance_of_binding(&declared.in_realm(&first)));
        assert!(!from_realm.instance_of_binding(&declared.in_realm(&second)));
        assert!(!from_realm.instance_of(declared));
        assert!(!error.instance_of_binding(&binding));
        if let Some(parent) = binding.base() {
            assert!(from_realm.instance_of_binding(&parent));
            assert!(parent.same_identity(&declared.base().unwrap().in_realm(&first)));
        }
        let chain = std::iter::successors(declared.base(), |class| class.base())
            .map(|class| {
                assert!(error.instance_of(class));
                (class.owner(), class.name())
            })
            .collect();
        let cause = match &error.cause {
            None => "absent",
            Some(cause) => {
                assert!(cause.identical(provided.as_ref().unwrap()));
                if cause.downcast_ref::<()>().is_some() {
                    "undefined"
                } else {
                    "identity"
                }
            }
        };
        let fields = error
            .fields
            .iter()
            .map(|(name, value)| {
                let mut pair = vec![WireText::from(*name)];
                pair.extend(value.iter().cloned());
                pair
            })
            .collect();
        output.push(Output {
            chain,
            bindings: [
                from_realm.constructor().unwrap().same_identity(&binding),
                binding.same_identity(&declared.in_realm(&first)),
                binding.same_identity(&declared.in_realm(&second)),
                from_realm.instance_of_binding(&declared.in_realm(&second)),
            ],
            own_message: error.has_own_message,
            parents: input
                .parents
                .into_iter()
                .filter(|class| error.is_instance_of(&input.path, class))
                .collect(),
            name: error.name(),
            text: error.to_js_string(),
            message: error.message.clone(),
            harness: error.is_instance_of("packages/util/error/src/index.ts", "HarnessError"),
            fields,
            cause,
        });
    }
    serde_json::to_writer(io::stdout().lock(), &(output, CODE_LISTS)).unwrap();
}
