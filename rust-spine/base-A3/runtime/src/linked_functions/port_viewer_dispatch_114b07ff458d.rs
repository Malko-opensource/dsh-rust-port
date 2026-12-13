#![allow(non_snake_case, unused_parens, unused_variables, dead_code)]

pub(crate) fn f_linked_expression_at_23891(p_elapsedMs: f64) -> bool {
    return (p_elapsedMs > ({ use crate::data_values::Declaration as D; match &crate::data_modules::lookup("packages/experimental/liveshare/src/read-budgets.ts").expect("generated module").1.iter().find(|(n, public, alias, _)| *n == "STREAM_POLL_HOLD_MS" && *public && !*alias).expect("generated binding").3 { D::Number(v) => *v, _ => unreachable!("generated primitive") } } + { use crate::data_values::Declaration as D; match &crate::data_modules::lookup("packages/experimental/liveshare/src/read-budgets.ts").expect("generated module").1.iter().find(|(n, public, alias, _)| *n == "STREAM_POLL_SLACK_MS" && *public && !*alias).expect("generated binding").3 { D::Number(v) => *v, _ => unreachable!("generated primitive") } }));
}

