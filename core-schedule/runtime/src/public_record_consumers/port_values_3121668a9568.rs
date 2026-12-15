#![allow(non_snake_case,unused_parens)]

pub fn F_clientHandle(a0:&crate::wire::WireText)->Result<crate::public_types::port_ids_ad921bc4de48::T_ClientRemoteObjectHandle,super::Rejection>{crate::public_record_consumers::port_identity_2fe58ab20584::F_inspectorId::<crate::public_types::B_a1232b6ed8de2b7b8cfc11ee7527240f7e39983da226e1439efc4161ca1b9be2>(a0,&crate::wire::WireText(vec![67,108,105,101,110,116,32,111,98,106,101,99,116,32,104,97,110,100,108,101]))}

pub fn F_backendHandle(a0:&crate::wire::WireText)->Result<crate::public_types::port_ids_3b62ccdb4536::T_RuntimeBackendObjectHandle,super::Rejection>{crate::public_record_consumers::port_identity_2fe58ab20584::F_inspectorId::<crate::public_types::B_894064a45cf63885c444adb1387b095ed0c6760bb98cf4ce0af6c90ca04fe334>(a0,&crate::wire::WireText(vec![82,117,110,116,105,109,101,32,98,97,99,107,101,110,100,32,111,98,106,101,99,116,32,104,97,110,100,108,101]))}

pub fn F_clientRemoteObject(a0:&crate::public_types::port_commands_7a1c002ba341::T_ClientRuntimeRemoteObject)->Result<crate::public_types::port_remote_object_5310cce89f91::T_RuntimeRemoteObject<crate::public_types::port_ids_3b62ccdb4536::T_RuntimeBackendObjectHandle>,super::Rejection>{
    let v_0=(a0.clone()).f_descriptor();
    let v_1=match (a0.clone()).f_object(){crate::public_types::MaybeMissing::Missing=>crate::public_types::MaybeUndefined::Undefined,crate::public_types::MaybeMissing::Present(v)=>crate::public_types::MaybeUndefined::Value(v)};
    let v_5=if matches!(v_1,crate::public_types::MaybeUndefined::Undefined){crate::public_types::MaybeMissing::Missing}else{let v_2=((match match (a0.clone()).f_object(){crate::public_types::MaybeMissing::Missing=>crate::public_types::MaybeUndefined::Undefined,crate::public_types::MaybeMissing::Present(v)=>crate::public_types::MaybeUndefined::Value(v)}{crate::public_types::MaybeUndefined::Value(v)=>v,_=>unreachable!("checked native property")}).f_handle()).value().clone();let v_3=crate::public_record_consumers::port_values_3121668a9568::F_backendHandle(&v_2)?;let v_4=crate::public_types::MaybeMissing::Present(<crate::public_types::port_remote_object_5310cce89f91::T_RuntimeBackendObjectReference<crate::public_types::port_ids_3b62ccdb4536::T_RuntimeBackendObjectHandle>>::new(v_3));v_4};
    let v_6=match (a0.clone()).f_semanticReference(){crate::public_types::MaybeMissing::Missing=>crate::public_types::MaybeUndefined::Undefined,crate::public_types::MaybeMissing::Present(v)=>crate::public_types::MaybeUndefined::Value(v)};
    let v_8=if matches!(v_6,crate::public_types::MaybeUndefined::Undefined){crate::public_types::MaybeMissing::Missing}else{let v_7=crate::public_types::MaybeMissing::Present(match match (a0.clone()).f_semanticReference(){crate::public_types::MaybeMissing::Missing=>crate::public_types::MaybeUndefined::Undefined,crate::public_types::MaybeMissing::Present(v)=>crate::public_types::MaybeUndefined::Value(v)}{crate::public_types::MaybeUndefined::Value(v)=>v,_=>unreachable!("checked native property")});v_7};
    Ok(<crate::public_types::port_remote_object_5310cce89f91::T_RuntimeRemoteObject<crate::public_types::port_ids_3b62ccdb4536::T_RuntimeBackendObjectHandle>>::new(v_0,v_5,v_8))
}

pub fn F_clientProperty(a0:&crate::public_types::port_commands_7a1c002ba341::T_ClientRuntimePropertyDescriptor)->Result<crate::public_types::port_property_fee607f1b131::T_RuntimePropertyDescriptor<crate::public_types::port_ids_3b62ccdb4536::T_RuntimeBackendObjectHandle>,super::Rejection>{
    let v_0=(a0.clone()).f_value();
    let v_1=match v_0{crate::public_types::MaybeMissing::Missing=>crate::public_types::MaybeUndefined::Undefined,crate::public_types::MaybeMissing::Present(v)=>crate::public_types::MaybeUndefined::Value(v)};
    let v_2=(a0.clone()).f_get();
    let v_3=match v_2{crate::public_types::MaybeMissing::Missing=>crate::public_types::MaybeUndefined::Undefined,crate::public_types::MaybeMissing::Present(v)=>crate::public_types::MaybeUndefined::Value(v)};
    let v_4=(a0.clone()).f_set();
    let v_5=match v_4{crate::public_types::MaybeMissing::Missing=>crate::public_types::MaybeUndefined::Undefined,crate::public_types::MaybeMissing::Present(v)=>crate::public_types::MaybeUndefined::Value(v)};
    let v_6=(a0.clone()).f_symbol();
    let v_7=match v_6{crate::public_types::MaybeMissing::Missing=>crate::public_types::MaybeUndefined::Undefined,crate::public_types::MaybeMissing::Present(v)=>crate::public_types::MaybeUndefined::Value(v)};
    let v_8=a0.clone();
    let v_9=(v_8).f_name();
    let v_10=(v_8).f_writable();
    let v_11=(v_8).f_configurable();
    let v_12=(v_8).f_enumerable();
    let v_13=(v_8).f_wasThrown();
    let v_14=(v_8).f_isOwn();
    let v_15=v_1.clone();
    let v_18=if matches!(v_15,crate::public_types::MaybeUndefined::Undefined){crate::public_types::MaybeMissing::Missing}else{let v_16=match v_1.clone(){crate::public_types::MaybeUndefined::Value(v)=>v,_=>unreachable!("checked native property")};let v_17=crate::public_types::MaybeMissing::Present(crate::public_record_consumers::port_values_3121668a9568::F_clientRemoteObject(&v_16)?);v_17};
    let v_19=v_3.clone();
    let v_22=if matches!(v_19,crate::public_types::MaybeUndefined::Undefined){crate::public_types::MaybeMissing::Missing}else{let v_20=match v_3.clone(){crate::public_types::MaybeUndefined::Value(v)=>v,_=>unreachable!("checked native property")};let v_21=crate::public_types::MaybeMissing::Present(crate::public_record_consumers::port_values_3121668a9568::F_clientRemoteObject(&v_20)?);v_21};
    let v_23=v_5.clone();
    let v_26=if matches!(v_23,crate::public_types::MaybeUndefined::Undefined){crate::public_types::MaybeMissing::Missing}else{let v_24=match v_5.clone(){crate::public_types::MaybeUndefined::Value(v)=>v,_=>unreachable!("checked native property")};let v_25=crate::public_types::MaybeMissing::Present(crate::public_record_consumers::port_values_3121668a9568::F_clientRemoteObject(&v_24)?);v_25};
    let v_27=v_7.clone();
    let v_30=if matches!(v_27,crate::public_types::MaybeUndefined::Undefined){crate::public_types::MaybeMissing::Missing}else{let v_28=match v_7.clone(){crate::public_types::MaybeUndefined::Value(v)=>v,_=>unreachable!("checked native property")};let v_29=crate::public_types::MaybeMissing::Present(crate::public_record_consumers::port_values_3121668a9568::F_clientRemoteObject(&v_28)?);v_29};
    Ok(<crate::public_types::port_property_fee607f1b131::T_RuntimePropertyDescriptor<crate::public_types::port_ids_3b62ccdb4536::T_RuntimeBackendObjectHandle>>::new(v_9,v_18,v_10,v_22,v_26,v_11,v_12,v_13,v_14,v_30))
}

pub fn F_clientInternalProperty(a0:&crate::public_types::port_property_fee607f1b131::T_RuntimeInternalPropertyDescriptor<crate::public_types::port_ids_ad921bc4de48::T_ClientRemoteObjectHandle>)->Result<crate::public_types::port_property_fee607f1b131::T_RuntimeInternalPropertyDescriptor<crate::public_types::port_ids_3b62ccdb4536::T_RuntimeBackendObjectHandle>,super::Rejection>{
    let v_0=(a0.clone()).f_name();
    let v_1=match (a0.clone()).f_value(){crate::public_types::MaybeMissing::Missing=>crate::public_types::MaybeUndefined::Undefined,crate::public_types::MaybeMissing::Present(v)=>crate::public_types::MaybeUndefined::Value(v)};
    let v_4=if matches!(v_1,crate::public_types::MaybeUndefined::Undefined){crate::public_types::MaybeMissing::Missing}else{let v_2=match match (a0.clone()).f_value(){crate::public_types::MaybeMissing::Missing=>crate::public_types::MaybeUndefined::Undefined,crate::public_types::MaybeMissing::Present(v)=>crate::public_types::MaybeUndefined::Value(v)}{crate::public_types::MaybeUndefined::Value(v)=>v,_=>unreachable!("checked native property")};let v_3=crate::public_types::MaybeMissing::Present(crate::public_record_consumers::port_values_3121668a9568::F_clientRemoteObject(&v_2)?);v_3};
    Ok(<crate::public_types::port_property_fee607f1b131::T_RuntimeInternalPropertyDescriptor<crate::public_types::port_ids_3b62ccdb4536::T_RuntimeBackendObjectHandle>>::new(v_0,v_4))
}
