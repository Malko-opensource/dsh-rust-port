<<<<
/// A late result of an old agent instance continues its own chain and never
====
/// JavaScript number text, including a shortest-digits tie, which goes to
/// the even digit (Number::toString; values printed by Node).
#[test]
fn js_number_text_breaks_ties_to_even() {
    use super::repeat_tool_reminder::js_number_string;
    for (value, text) in [
        (78125.0 / 131072.0, "0.5960464477539062"),
        (5e-324, "5e-324"),
        (1.5e21, "1.5e+21"),
        (0.1 + 0.2, "0.30000000000000004"),
        (3.0 * 2f64.powi(-20), "0.00000286102294921875"),
        (-0.5, "-0.5"),
    ] {
        assert_eq!(js_number_string(value), text);
    }
}

/// A late result of an old agent instance continues its own chain and never
>>>>
