
use crate::error_classes::{ErrorModuleBindings,NativeCause,NativeError,NativeErrorConstructor};
use crate::wire::WireText;

// The adapter captures precisely the view requested by Buffer.from(buffer,byteOffset,byteLength).
// A backing-store owner can propagate its own detach/resize errors or provide shared, live reads.
pub trait ByteInput {
    fn byte_length(&self)->usize;
    fn buffer_view(&self)->Result<Box<dyn ByteWindow+'_>,NativeError>;
}
pub trait ByteWindow {
    fn len(&self)->usize;
    fn ascii(&self,start:usize,end:usize)->Vec<u16>;
    fn read_le(&self,offset:usize,width:usize)->Result<f64,NativeError>;
}
pub struct SliceInput<'a>(pub &'a [u8]);
struct SliceWindow<'a>(&'a [u8]);
impl ByteInput for SliceInput<'_> {
    fn byte_length(&self)->usize { self.0.len() }
    fn buffer_view(&self)->Result<Box<dyn ByteWindow+'_>,NativeError> { Ok(Box::new(SliceWindow(self.0))) }
}
impl ByteWindow for SliceWindow<'_> {
    fn len(&self)->usize { self.0.len() }
    fn ascii(&self,start:usize,end:usize)->Vec<u16> {
        let start=start.min(self.0.len());
        self.0[start..end.min(self.0.len()).max(start)].iter().map(|b|u16::from(b&127)).collect()
    }
    fn read_le(&self,offset:usize,width:usize)->Result<f64,NativeError> {
        // The compiler proves the input length on every path reaching this fixed-width read.
        let bytes=&self.0[offset..offset+width];
        Ok(bytes.iter().rev().fold(0u32,|n,b|(n<<8)|u32::from(*b)) as f64)
    }
}
fn error(realm:&ErrorModuleBindings,class:&'static NativeErrorConstructor,message:&[u16],cause:Option<NativeCause>)->NativeError {
    class.in_realm(realm).construct(&[WireText(message.to_vec())],cause).expect("verified Error constructor")
}
fn includes(array:&crate::data_values::Value,key:&[u16])->bool {
    let crate::data_values::Value::Array(items)=array else { unreachable!("string array binding") };
    items.borrow().iter().any(|v|matches!(v,crate::data_values::Value::Text(text) if text==key))
}

pub mod port_wave_1ab53ce15424;
pub mod port_input_afffd45b2802;
