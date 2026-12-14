//! Thrown values crossing a synchronous native callback. The value owner supplies
//! its observable property access and template-literal conversion on demand.
use crate::error_classes::{NativeCause, NativeError};
use crate::wire::WireText;
use std::rc::Rc;

#[derive(Clone)]
pub struct CallbackException {
    cause: NativeCause,
    message: Rc<dyn Fn(&NativeCause) -> Result<WireText, CallbackException>>,
}

impl CallbackException {
    pub fn new(
        cause: NativeCause,
        message: impl Fn(&NativeCause) -> Result<WireText, Self> + 'static,
    ) -> Self {
        Self { cause, message: Rc::new(message) }
    }

    pub fn from_native(error: NativeError) -> Self {
        Self::new(NativeCause::new(error), |cause| {
            let error = cause.downcast_ref::<NativeError>().expect("stored native error");
            Ok(error.message.clone())
        })
    }

    pub fn template_message(&self) -> Result<WireText, Self> {
        (self.message)(&self.cause)
    }

    pub fn cause(&self) -> &NativeCause {
        &self.cause
    }

    pub fn into_cause(self) -> NativeCause {
        self.cause
    }
}
