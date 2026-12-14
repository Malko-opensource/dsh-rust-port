#![allow(non_snake_case,unused_parens)]

pub fn F_goalRef(a0:&crate::public_types::port_types_74a68c3e5545::T_GoalView)->Result<crate::public_types::port_types_74a68c3e5545::T_GoalRef,super::Rejection>{
    let v_0=(a0.clone()).f_id();
    let v_1=(a0.clone()).f_revision();
    Ok(<crate::public_types::port_types_74a68c3e5545::T_GoalRef>::new(v_0,v_1))
}
