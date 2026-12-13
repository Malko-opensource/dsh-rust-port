#![allow(non_snake_case,unused_parens,unused_variables)]
pub fn C_languages(realm:&mut crate::error_classes::ErrorModuleBindings)->crate::data_values::Value { realm.literal("packages/experimental/speech-to-text-sensevoice/src/input.ts","languages",crate::literal_initializers::port_input_afffd45b2802::init_languages) }
pub use crate::error_classes::port_input_afffd45b2802::{C_SpeechInputError,T_SpeechInputError,SpeechInputError};
pub fn f_validateInput(realm:&mut crate::error_classes::ErrorModuleBindings,p_audio:&dyn super::ByteInput,p_language:&[u16],p_maxAudioBytes:f64)->Result<f64,crate::error_classes::NativeError> {
    if (!super::includes(&C_languages(realm),p_language)) { return Err(super::error(realm,&C_SpeechInputError,&[85,110,115,117,112,112,111,114,116,101,100,32,83,101,110,115,101,86,111,105,99,101,32,108,97,110,103,117,97,103,101],None)); }
    if ((p_audio.byte_length() as f64) > p_maxAudioBytes) { return Err(super::error(realm,&C_SpeechInputError,&[83,112,101,101,99,104,32,97,117,100,105,111,32,101,120,99,101,101,100,115,32,116,104,101,32,119,111,114,107,101,114,32,98,121,116,101,32,108,105,109,105,116],None)); }
    (|| -> Result<f64,crate::error_classes::NativeError> { Ok(super::port_wave_1ab53ce15424::f_validateWave(realm, p_audio,(p_maxAudioBytes / f64::from_bits(0x40df400000000000)))?) })().map_err(|caught| super::error(realm,&C_SpeechInputError,&[73,110,118,97,108,105,100,32,115,112,101,101,99,104,32,87,65,86],Some(crate::error_classes::NativeCause::from_error(caught))))
}
pub fn call_0_1468(realm:&mut crate::error_classes::ErrorModuleBindings,p_audio:&dyn super::ByteInput,p_language:&[u16],p_maxAudioBytes:f64)->Result<f64,crate::error_classes::NativeError> { f_validateInput(realm,p_audio,p_language,p_maxAudioBytes) }
