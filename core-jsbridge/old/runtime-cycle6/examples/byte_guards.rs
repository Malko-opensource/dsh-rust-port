use serde_json::{json,Value};
use ported_runtime::error_classes::{ErrorModuleBindings,NativeError};
use ported_runtime::byte_guards::SliceInput;
fn snapshot(e:&NativeError)->Value {
    json!({"class":e.constructor().unwrap().descriptor().name(),"name":e.name().0,"message":e.message.0,
        "cause":e.cause.as_ref().map(|c|snapshot(c.downcast_ref::<NativeError>().unwrap()))})
}
fn main(){ let mut realm=ErrorModuleBindings::default(); let mut out=Vec::<Value>::new();
{let backing:&[u8]=&[99,98,97,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_0_8057(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_0_8057",0,value]));}
{let backing:&[u8]=&[99,98,97,82,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_0_8057(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_0_8057",1,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_0_8057(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_0_8057",2,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_0_8057(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_0_8057",3,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_0_8057(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_0_8057",4,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_0_8057(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_0_8057",5,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_0_8057(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_0_8057",6,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_0_8057(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_0_8057",7,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_0_8057(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_0_8057",8,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,36,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_0_8057(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_0_8057",9,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,37,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,1,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_0_8057(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_0_8057",10,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,38,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,2,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_0_8057(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_0_8057",11,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,39,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,3,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_0_8057(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_0_8057",12,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_0_8057(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_0_8057",13,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,41,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,5,0,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_0_8057(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_0_8057",14,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,120,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,84,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_0_8057(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_0_8057",15,value]));}
{let backing:&[u8]=&[99,98,97,210,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_0_8057(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_0_8057",16,value]));}
{let backing:&[u8]=&[99,98,97,82,201,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_0_8057(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_0_8057",17,value]));}
{let backing:&[u8]=&[99,98,97,82,73,198,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_0_8057(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_0_8057",18,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,198,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_0_8057(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_0_8057",19,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,168,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_0_8057(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_0_8057",20,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,128,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_0_8057(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_0_8057",21,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,128,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_0_8057(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_0_8057",22,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,128,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_0_8057(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_0_8057",23,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,215,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_0_8057(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_0_8057",24,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,193,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_0_8057(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_0_8057",25,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,214,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_0_8057(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_0_8057",26,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,197,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_0_8057(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_0_8057",27,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,230,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_0_8057(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_0_8057",28,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,237,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_0_8057(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_0_8057",29,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,244,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_0_8057(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_0_8057",30,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,160,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_0_8057(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_0_8057",31,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,144,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_0_8057(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_0_8057",32,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,128,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_0_8057(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_0_8057",33,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,128,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_0_8057(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_0_8057",34,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,128,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_0_8057(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_0_8057",35,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,129,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_0_8057(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_0_8057",36,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,128,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_0_8057(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_0_8057",37,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,129,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_0_8057(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_0_8057",38,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,128,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_0_8057(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_0_8057",39,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,0,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_0_8057(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_0_8057",40,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,190,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_0_8057(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_0_8057",41,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,128,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_0_8057(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_0_8057",42,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,128,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_0_8057(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_0_8057",43,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,128,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_0_8057(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_0_8057",44,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,253,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_0_8057(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_0_8057",45,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,128,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_0_8057(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_0_8057",46,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,128,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_0_8057(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_0_8057",47,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,130,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_0_8057(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_0_8057",48,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,128,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_0_8057(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_0_8057",49,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,144,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_0_8057(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_0_8057",50,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,128,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_0_8057(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_0_8057",51,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,228,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_0_8057(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_0_8057",52,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,225,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_0_8057(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_0_8057",53,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,244,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_0_8057(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_0_8057",54,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,225,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_0_8057(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_0_8057",55,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,132,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_0_8057(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_0_8057",56,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,128,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_0_8057(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_0_8057",57,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,128,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_0_8057(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_0_8057",58,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,128,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_0_8057(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_0_8057",59,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_0_8057(&mut realm,&input,f64::from_bits(0x7ff8000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_0_8057",60,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_0_8057(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_0_8057",61,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_0_8057(&mut realm,&input,f64::from_bits(0xfff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_0_8057",62,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_0_8057(&mut realm,&input,f64::from_bits(0x8000000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_0_8057",63,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_0_8057(&mut realm,&input,f64::from_bits(0xbff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_0_8057",64,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_0_8057(&mut realm,&input,f64::from_bits(0x0000000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_0_8057",65,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_0_8057(&mut realm,&input,f64::from_bits(0x3f00624dd2f1a9fc));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_0_8057",66,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_0_8057(&mut realm,&input,f64::from_bits(0x3f10624dd2f1a9fc));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_0_8057",67,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_0_8057(&mut realm,&input,f64::from_bits(0x3f20624dd2f1a9fc));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_0_8057",68,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_0_8057(&mut realm,&input,f64::from_bits(0x4047800000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_0_8057",69,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_0_8057(&mut realm,&input,f64::from_bits(0x4048000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_0_8057",70,value]));}
{let backing:&[u8]=&[99,98,97,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_1_857(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_1_857",0,value]));}
{let backing:&[u8]=&[99,98,97,82,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_1_857(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_1_857",1,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_1_857(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_1_857",2,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_1_857(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_1_857",3,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_1_857(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_1_857",4,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_1_857(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_1_857",5,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_1_857(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_1_857",6,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_1_857(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_1_857",7,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_1_857(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_1_857",8,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,36,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_1_857(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_1_857",9,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,37,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,1,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_1_857(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_1_857",10,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,38,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,2,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_1_857(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_1_857",11,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,39,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,3,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_1_857(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_1_857",12,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_1_857(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_1_857",13,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,41,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,5,0,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_1_857(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_1_857",14,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,120,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,84,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_1_857(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_1_857",15,value]));}
{let backing:&[u8]=&[99,98,97,210,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_1_857(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_1_857",16,value]));}
{let backing:&[u8]=&[99,98,97,82,201,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_1_857(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_1_857",17,value]));}
{let backing:&[u8]=&[99,98,97,82,73,198,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_1_857(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_1_857",18,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,198,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_1_857(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_1_857",19,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,168,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_1_857(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_1_857",20,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,128,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_1_857(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_1_857",21,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,128,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_1_857(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_1_857",22,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,128,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_1_857(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_1_857",23,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,215,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_1_857(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_1_857",24,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,193,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_1_857(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_1_857",25,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,214,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_1_857(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_1_857",26,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,197,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_1_857(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_1_857",27,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,230,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_1_857(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_1_857",28,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,237,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_1_857(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_1_857",29,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,244,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_1_857(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_1_857",30,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,160,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_1_857(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_1_857",31,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,144,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_1_857(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_1_857",32,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,128,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_1_857(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_1_857",33,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,128,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_1_857(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_1_857",34,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,128,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_1_857(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_1_857",35,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,129,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_1_857(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_1_857",36,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,128,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_1_857(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_1_857",37,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,129,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_1_857(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_1_857",38,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,128,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_1_857(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_1_857",39,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,0,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_1_857(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_1_857",40,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,190,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_1_857(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_1_857",41,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,128,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_1_857(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_1_857",42,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,128,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_1_857(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_1_857",43,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,128,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_1_857(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_1_857",44,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,253,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_1_857(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_1_857",45,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,128,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_1_857(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_1_857",46,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,128,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_1_857(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_1_857",47,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,130,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_1_857(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_1_857",48,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,128,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_1_857(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_1_857",49,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,144,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_1_857(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_1_857",50,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,128,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_1_857(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_1_857",51,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,228,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_1_857(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_1_857",52,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,225,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_1_857(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_1_857",53,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,244,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_1_857(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_1_857",54,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,225,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_1_857(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_1_857",55,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,132,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_1_857(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_1_857",56,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,128,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_1_857(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_1_857",57,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,128,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_1_857(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_1_857",58,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,128,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_1_857(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_1_857",59,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_1_857(&mut realm,&input,f64::from_bits(0x7ff8000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_1_857",60,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_1_857(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_1_857",61,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_1_857(&mut realm,&input,f64::from_bits(0xfff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_1_857",62,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_1_857(&mut realm,&input,f64::from_bits(0x8000000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_1_857",63,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_1_857(&mut realm,&input,f64::from_bits(0xbff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_1_857",64,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_1_857(&mut realm,&input,f64::from_bits(0x0000000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_1_857",65,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_1_857(&mut realm,&input,f64::from_bits(0x3f00624dd2f1a9fc));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_1_857",66,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_1_857(&mut realm,&input,f64::from_bits(0x3f10624dd2f1a9fc));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_1_857",67,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_1_857(&mut realm,&input,f64::from_bits(0x3f20624dd2f1a9fc));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_1_857",68,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_1_857(&mut realm,&input,f64::from_bits(0x4047800000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_1_857",69,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_1_857(&mut realm,&input,f64::from_bits(0x4048000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_1_857",70,value]));}
{let backing:&[u8]=&[99,98,97,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_2_1097(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_2_1097",0,value]));}
{let backing:&[u8]=&[99,98,97,82,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_2_1097(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_2_1097",1,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_2_1097(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_2_1097",2,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_2_1097(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_2_1097",3,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_2_1097(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_2_1097",4,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_2_1097(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_2_1097",5,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_2_1097(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_2_1097",6,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_2_1097(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_2_1097",7,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_2_1097(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_2_1097",8,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,36,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_2_1097(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_2_1097",9,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,37,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,1,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_2_1097(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_2_1097",10,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,38,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,2,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_2_1097(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_2_1097",11,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,39,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,3,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_2_1097(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_2_1097",12,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_2_1097(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_2_1097",13,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,41,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,5,0,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_2_1097(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_2_1097",14,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,120,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,84,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_2_1097(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_2_1097",15,value]));}
{let backing:&[u8]=&[99,98,97,210,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_2_1097(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_2_1097",16,value]));}
{let backing:&[u8]=&[99,98,97,82,201,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_2_1097(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_2_1097",17,value]));}
{let backing:&[u8]=&[99,98,97,82,73,198,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_2_1097(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_2_1097",18,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,198,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_2_1097(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_2_1097",19,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,168,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_2_1097(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_2_1097",20,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,128,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_2_1097(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_2_1097",21,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,128,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_2_1097(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_2_1097",22,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,128,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_2_1097(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_2_1097",23,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,215,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_2_1097(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_2_1097",24,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,193,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_2_1097(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_2_1097",25,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,214,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_2_1097(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_2_1097",26,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,197,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_2_1097(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_2_1097",27,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,230,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_2_1097(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_2_1097",28,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,237,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_2_1097(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_2_1097",29,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,244,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_2_1097(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_2_1097",30,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,160,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_2_1097(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_2_1097",31,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,144,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_2_1097(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_2_1097",32,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,128,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_2_1097(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_2_1097",33,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,128,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_2_1097(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_2_1097",34,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,128,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_2_1097(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_2_1097",35,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,129,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_2_1097(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_2_1097",36,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,128,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_2_1097(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_2_1097",37,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,129,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_2_1097(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_2_1097",38,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,128,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_2_1097(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_2_1097",39,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,0,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_2_1097(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_2_1097",40,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,190,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_2_1097(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_2_1097",41,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,128,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_2_1097(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_2_1097",42,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,128,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_2_1097(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_2_1097",43,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,128,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_2_1097(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_2_1097",44,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,253,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_2_1097(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_2_1097",45,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,128,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_2_1097(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_2_1097",46,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,128,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_2_1097(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_2_1097",47,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,130,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_2_1097(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_2_1097",48,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,128,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_2_1097(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_2_1097",49,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,144,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_2_1097(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_2_1097",50,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,128,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_2_1097(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_2_1097",51,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,228,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_2_1097(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_2_1097",52,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,225,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_2_1097(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_2_1097",53,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,244,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_2_1097(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_2_1097",54,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,225,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_2_1097(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_2_1097",55,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,132,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_2_1097(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_2_1097",56,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,128,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_2_1097(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_2_1097",57,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,128,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_2_1097(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_2_1097",58,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,128,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_2_1097(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_2_1097",59,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_2_1097(&mut realm,&input,f64::from_bits(0x7ff8000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_2_1097",60,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_2_1097(&mut realm,&input,f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_2_1097",61,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_2_1097(&mut realm,&input,f64::from_bits(0xfff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_2_1097",62,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_2_1097(&mut realm,&input,f64::from_bits(0x8000000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_2_1097",63,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_2_1097(&mut realm,&input,f64::from_bits(0xbff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_2_1097",64,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_2_1097(&mut realm,&input,f64::from_bits(0x0000000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_2_1097",65,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_2_1097(&mut realm,&input,f64::from_bits(0x3f00624dd2f1a9fc));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_2_1097",66,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_2_1097(&mut realm,&input,f64::from_bits(0x3f10624dd2f1a9fc));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_2_1097",67,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_2_1097(&mut realm,&input,f64::from_bits(0x3f20624dd2f1a9fc));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_2_1097",68,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_2_1097(&mut realm,&input,f64::from_bits(0x4047800000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_2_1097",69,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_wave_1ab53ce15424::call_2_1097(&mut realm,&input,f64::from_bits(0x4048000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text/src/wave.ts","call_2_1097",70,value]));}
{let backing:&[u8]=&[99,98,97,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_input_afffd45b2802::call_0_1468(&mut realm,&input,&[97,117,116,111],f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text-sensevoice/src/input.ts","call_0_1468",0,value]));}
{let backing:&[u8]=&[99,98,97,82,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_input_afffd45b2802::call_0_1468(&mut realm,&input,&[97,117,116,111],f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text-sensevoice/src/input.ts","call_0_1468",1,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_input_afffd45b2802::call_0_1468(&mut realm,&input,&[97,117,116,111],f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text-sensevoice/src/input.ts","call_0_1468",2,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_input_afffd45b2802::call_0_1468(&mut realm,&input,&[97,117,116,111],f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text-sensevoice/src/input.ts","call_0_1468",3,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_input_afffd45b2802::call_0_1468(&mut realm,&input,&[97,117,116,111],f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text-sensevoice/src/input.ts","call_0_1468",4,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_input_afffd45b2802::call_0_1468(&mut realm,&input,&[97,117,116,111],f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text-sensevoice/src/input.ts","call_0_1468",5,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_input_afffd45b2802::call_0_1468(&mut realm,&input,&[97,117,116,111],f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text-sensevoice/src/input.ts","call_0_1468",6,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_input_afffd45b2802::call_0_1468(&mut realm,&input,&[97,117,116,111],f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text-sensevoice/src/input.ts","call_0_1468",7,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_input_afffd45b2802::call_0_1468(&mut realm,&input,&[97,117,116,111],f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text-sensevoice/src/input.ts","call_0_1468",8,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,36,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_input_afffd45b2802::call_0_1468(&mut realm,&input,&[97,117,116,111],f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text-sensevoice/src/input.ts","call_0_1468",9,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,37,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,1,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_input_afffd45b2802::call_0_1468(&mut realm,&input,&[97,117,116,111],f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text-sensevoice/src/input.ts","call_0_1468",10,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,38,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,2,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_input_afffd45b2802::call_0_1468(&mut realm,&input,&[97,117,116,111],f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text-sensevoice/src/input.ts","call_0_1468",11,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,39,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,3,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_input_afffd45b2802::call_0_1468(&mut realm,&input,&[97,117,116,111],f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text-sensevoice/src/input.ts","call_0_1468",12,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_input_afffd45b2802::call_0_1468(&mut realm,&input,&[97,117,116,111],f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text-sensevoice/src/input.ts","call_0_1468",13,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,41,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,5,0,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_input_afffd45b2802::call_0_1468(&mut realm,&input,&[97,117,116,111],f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text-sensevoice/src/input.ts","call_0_1468",14,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,120,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,84,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_input_afffd45b2802::call_0_1468(&mut realm,&input,&[97,117,116,111],f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text-sensevoice/src/input.ts","call_0_1468",15,value]));}
{let backing:&[u8]=&[99,98,97,210,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_input_afffd45b2802::call_0_1468(&mut realm,&input,&[97,117,116,111],f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text-sensevoice/src/input.ts","call_0_1468",16,value]));}
{let backing:&[u8]=&[99,98,97,82,201,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_input_afffd45b2802::call_0_1468(&mut realm,&input,&[97,117,116,111],f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text-sensevoice/src/input.ts","call_0_1468",17,value]));}
{let backing:&[u8]=&[99,98,97,82,73,198,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_input_afffd45b2802::call_0_1468(&mut realm,&input,&[97,117,116,111],f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text-sensevoice/src/input.ts","call_0_1468",18,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,198,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_input_afffd45b2802::call_0_1468(&mut realm,&input,&[97,117,116,111],f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text-sensevoice/src/input.ts","call_0_1468",19,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,168,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_input_afffd45b2802::call_0_1468(&mut realm,&input,&[97,117,116,111],f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text-sensevoice/src/input.ts","call_0_1468",20,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,128,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_input_afffd45b2802::call_0_1468(&mut realm,&input,&[97,117,116,111],f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text-sensevoice/src/input.ts","call_0_1468",21,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,128,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_input_afffd45b2802::call_0_1468(&mut realm,&input,&[97,117,116,111],f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text-sensevoice/src/input.ts","call_0_1468",22,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,128,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_input_afffd45b2802::call_0_1468(&mut realm,&input,&[97,117,116,111],f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text-sensevoice/src/input.ts","call_0_1468",23,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,215,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_input_afffd45b2802::call_0_1468(&mut realm,&input,&[97,117,116,111],f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text-sensevoice/src/input.ts","call_0_1468",24,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,193,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_input_afffd45b2802::call_0_1468(&mut realm,&input,&[97,117,116,111],f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text-sensevoice/src/input.ts","call_0_1468",25,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,214,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_input_afffd45b2802::call_0_1468(&mut realm,&input,&[97,117,116,111],f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text-sensevoice/src/input.ts","call_0_1468",26,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,197,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_input_afffd45b2802::call_0_1468(&mut realm,&input,&[97,117,116,111],f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text-sensevoice/src/input.ts","call_0_1468",27,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,230,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_input_afffd45b2802::call_0_1468(&mut realm,&input,&[97,117,116,111],f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text-sensevoice/src/input.ts","call_0_1468",28,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,237,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_input_afffd45b2802::call_0_1468(&mut realm,&input,&[97,117,116,111],f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text-sensevoice/src/input.ts","call_0_1468",29,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,244,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_input_afffd45b2802::call_0_1468(&mut realm,&input,&[97,117,116,111],f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text-sensevoice/src/input.ts","call_0_1468",30,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,160,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_input_afffd45b2802::call_0_1468(&mut realm,&input,&[97,117,116,111],f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text-sensevoice/src/input.ts","call_0_1468",31,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,144,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_input_afffd45b2802::call_0_1468(&mut realm,&input,&[97,117,116,111],f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text-sensevoice/src/input.ts","call_0_1468",32,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,128,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_input_afffd45b2802::call_0_1468(&mut realm,&input,&[97,117,116,111],f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text-sensevoice/src/input.ts","call_0_1468",33,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,128,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_input_afffd45b2802::call_0_1468(&mut realm,&input,&[97,117,116,111],f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text-sensevoice/src/input.ts","call_0_1468",34,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,128,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_input_afffd45b2802::call_0_1468(&mut realm,&input,&[97,117,116,111],f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text-sensevoice/src/input.ts","call_0_1468",35,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,129,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_input_afffd45b2802::call_0_1468(&mut realm,&input,&[97,117,116,111],f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text-sensevoice/src/input.ts","call_0_1468",36,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,128,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_input_afffd45b2802::call_0_1468(&mut realm,&input,&[97,117,116,111],f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text-sensevoice/src/input.ts","call_0_1468",37,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,129,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_input_afffd45b2802::call_0_1468(&mut realm,&input,&[97,117,116,111],f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text-sensevoice/src/input.ts","call_0_1468",38,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,128,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_input_afffd45b2802::call_0_1468(&mut realm,&input,&[97,117,116,111],f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text-sensevoice/src/input.ts","call_0_1468",39,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,0,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_input_afffd45b2802::call_0_1468(&mut realm,&input,&[97,117,116,111],f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text-sensevoice/src/input.ts","call_0_1468",40,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,190,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_input_afffd45b2802::call_0_1468(&mut realm,&input,&[97,117,116,111],f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text-sensevoice/src/input.ts","call_0_1468",41,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,128,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_input_afffd45b2802::call_0_1468(&mut realm,&input,&[97,117,116,111],f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text-sensevoice/src/input.ts","call_0_1468",42,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,128,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_input_afffd45b2802::call_0_1468(&mut realm,&input,&[97,117,116,111],f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text-sensevoice/src/input.ts","call_0_1468",43,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,128,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_input_afffd45b2802::call_0_1468(&mut realm,&input,&[97,117,116,111],f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text-sensevoice/src/input.ts","call_0_1468",44,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,253,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_input_afffd45b2802::call_0_1468(&mut realm,&input,&[97,117,116,111],f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text-sensevoice/src/input.ts","call_0_1468",45,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,128,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_input_afffd45b2802::call_0_1468(&mut realm,&input,&[97,117,116,111],f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text-sensevoice/src/input.ts","call_0_1468",46,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,128,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_input_afffd45b2802::call_0_1468(&mut realm,&input,&[97,117,116,111],f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text-sensevoice/src/input.ts","call_0_1468",47,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,130,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_input_afffd45b2802::call_0_1468(&mut realm,&input,&[97,117,116,111],f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text-sensevoice/src/input.ts","call_0_1468",48,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,128,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_input_afffd45b2802::call_0_1468(&mut realm,&input,&[97,117,116,111],f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text-sensevoice/src/input.ts","call_0_1468",49,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,144,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_input_afffd45b2802::call_0_1468(&mut realm,&input,&[97,117,116,111],f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text-sensevoice/src/input.ts","call_0_1468",50,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,128,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_input_afffd45b2802::call_0_1468(&mut realm,&input,&[97,117,116,111],f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text-sensevoice/src/input.ts","call_0_1468",51,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,228,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_input_afffd45b2802::call_0_1468(&mut realm,&input,&[97,117,116,111],f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text-sensevoice/src/input.ts","call_0_1468",52,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,225,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_input_afffd45b2802::call_0_1468(&mut realm,&input,&[97,117,116,111],f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text-sensevoice/src/input.ts","call_0_1468",53,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,244,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_input_afffd45b2802::call_0_1468(&mut realm,&input,&[97,117,116,111],f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text-sensevoice/src/input.ts","call_0_1468",54,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,225,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_input_afffd45b2802::call_0_1468(&mut realm,&input,&[97,117,116,111],f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text-sensevoice/src/input.ts","call_0_1468",55,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,132,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_input_afffd45b2802::call_0_1468(&mut realm,&input,&[97,117,116,111],f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text-sensevoice/src/input.ts","call_0_1468",56,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,128,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_input_afffd45b2802::call_0_1468(&mut realm,&input,&[97,117,116,111],f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text-sensevoice/src/input.ts","call_0_1468",57,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,128,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_input_afffd45b2802::call_0_1468(&mut realm,&input,&[97,117,116,111],f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text-sensevoice/src/input.ts","call_0_1468",58,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,128,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_input_afffd45b2802::call_0_1468(&mut realm,&input,&[97,117,116,111],f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text-sensevoice/src/input.ts","call_0_1468",59,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_input_afffd45b2802::call_0_1468(&mut realm,&input,&[97,117,116,111],f64::from_bits(0x7ff8000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text-sensevoice/src/input.ts","call_0_1468",60,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_input_afffd45b2802::call_0_1468(&mut realm,&input,&[97,117,116,111],f64::from_bits(0x7ff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text-sensevoice/src/input.ts","call_0_1468",61,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_input_afffd45b2802::call_0_1468(&mut realm,&input,&[97,117,116,111],f64::from_bits(0xfff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text-sensevoice/src/input.ts","call_0_1468",62,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_input_afffd45b2802::call_0_1468(&mut realm,&input,&[97,117,116,111],f64::from_bits(0x8000000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text-sensevoice/src/input.ts","call_0_1468",63,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_input_afffd45b2802::call_0_1468(&mut realm,&input,&[97,117,116,111],f64::from_bits(0xbff0000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text-sensevoice/src/input.ts","call_0_1468",64,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_input_afffd45b2802::call_0_1468(&mut realm,&input,&[97,117,116,111],f64::from_bits(0x0000000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text-sensevoice/src/input.ts","call_0_1468",65,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_input_afffd45b2802::call_0_1468(&mut realm,&input,&[97,117,116,111],f64::from_bits(0x3f00624dd2f1a9fc));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text-sensevoice/src/input.ts","call_0_1468",66,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_input_afffd45b2802::call_0_1468(&mut realm,&input,&[97,117,116,111],f64::from_bits(0x3f10624dd2f1a9fc));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text-sensevoice/src/input.ts","call_0_1468",67,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_input_afffd45b2802::call_0_1468(&mut realm,&input,&[97,117,116,111],f64::from_bits(0x3f20624dd2f1a9fc));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text-sensevoice/src/input.ts","call_0_1468",68,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_input_afffd45b2802::call_0_1468(&mut realm,&input,&[97,117,116,111],f64::from_bits(0x4047800000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text-sensevoice/src/input.ts","call_0_1468",69,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_input_afffd45b2802::call_0_1468(&mut realm,&input,&[97,117,116,111],f64::from_bits(0x4048000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text-sensevoice/src/input.ts","call_0_1468",70,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_input_afffd45b2802::call_0_1468(&mut realm,&input,&[],f64::from_bits(0x4048000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text-sensevoice/src/input.ts","call_0_1468",71,value]));}
{let backing:&[u8]=&[99,98,97,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_input_afffd45b2802::call_0_1468(&mut realm,&input,&[],f64::from_bits(0x0000000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text-sensevoice/src/input.ts","call_0_1468",72,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_input_afffd45b2802::call_0_1468(&mut realm,&input,&[122,104],f64::from_bits(0x4048000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text-sensevoice/src/input.ts","call_0_1468",73,value]));}
{let backing:&[u8]=&[99,98,97,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_input_afffd45b2802::call_0_1468(&mut realm,&input,&[122,104],f64::from_bits(0x0000000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text-sensevoice/src/input.ts","call_0_1468",74,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_input_afffd45b2802::call_0_1468(&mut realm,&input,&[101,110],f64::from_bits(0x4048000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text-sensevoice/src/input.ts","call_0_1468",75,value]));}
{let backing:&[u8]=&[99,98,97,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_input_afffd45b2802::call_0_1468(&mut realm,&input,&[101,110],f64::from_bits(0x0000000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text-sensevoice/src/input.ts","call_0_1468",76,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_input_afffd45b2802::call_0_1468(&mut realm,&input,&[121,117,101],f64::from_bits(0x4048000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text-sensevoice/src/input.ts","call_0_1468",77,value]));}
{let backing:&[u8]=&[99,98,97,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_input_afffd45b2802::call_0_1468(&mut realm,&input,&[121,117,101],f64::from_bits(0x0000000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text-sensevoice/src/input.ts","call_0_1468",78,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_input_afffd45b2802::call_0_1468(&mut realm,&input,&[106,97],f64::from_bits(0x4048000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text-sensevoice/src/input.ts","call_0_1468",79,value]));}
{let backing:&[u8]=&[99,98,97,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_input_afffd45b2802::call_0_1468(&mut realm,&input,&[106,97],f64::from_bits(0x0000000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text-sensevoice/src/input.ts","call_0_1468",80,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_input_afffd45b2802::call_0_1468(&mut realm,&input,&[107,111],f64::from_bits(0x4048000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text-sensevoice/src/input.ts","call_0_1468",81,value]));}
{let backing:&[u8]=&[99,98,97,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_input_afffd45b2802::call_0_1468(&mut realm,&input,&[107,111],f64::from_bits(0x0000000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text-sensevoice/src/input.ts","call_0_1468",82,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_input_afffd45b2802::call_0_1468(&mut realm,&input,&[65,85,84,79],f64::from_bits(0x4048000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text-sensevoice/src/input.ts","call_0_1468",83,value]));}
{let backing:&[u8]=&[99,98,97,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_input_afffd45b2802::call_0_1468(&mut realm,&input,&[65,85,84,79],f64::from_bits(0x0000000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text-sensevoice/src/input.ts","call_0_1468",84,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_input_afffd45b2802::call_0_1468(&mut realm,&input,&[55296],f64::from_bits(0x4048000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text-sensevoice/src/input.ts","call_0_1468",85,value]));}
{let backing:&[u8]=&[99,98,97,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_input_afffd45b2802::call_0_1468(&mut realm,&input,&[55296],f64::from_bits(0x0000000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text-sensevoice/src/input.ts","call_0_1468",86,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_input_afffd45b2802::call_0_1468(&mut realm,&input,&[97,117,116,111,0],f64::from_bits(0x4048000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text-sensevoice/src/input.ts","call_0_1468",87,value]));}
{let backing:&[u8]=&[99,98,97,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_input_afffd45b2802::call_0_1468(&mut realm,&input,&[97,117,116,111,0],f64::from_bits(0x0000000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text-sensevoice/src/input.ts","call_0_1468",88,value]));}
{let backing:&[u8]=&[99,98,97,82,73,70,70,40,0,0,0,87,65,86,69,102,109,116,32,16,0,0,0,1,0,1,0,128,62,0,0,0,125,0,0,2,0,16,0,100,97,116,97,4,0,0,0,0,0,0,0,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_input_afffd45b2802::call_0_1468(&mut realm,&input,&[97,117,116,111,32],f64::from_bits(0x4048000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text-sensevoice/src/input.ts","call_0_1468",89,value]));}
{let backing:&[u8]=&[99,98,97,96,95];let input=SliceInput(&backing[3..backing.len()-2]);
let got=ported_runtime::byte_guards::port_input_afffd45b2802::call_0_1468(&mut realm,&input,&[97,117,116,111,32],f64::from_bits(0x0000000000000000));
let value=match got {Ok(n)=>json!(format!("{:016x}",n.to_bits())),Err(e)=>snapshot(&e)};
out.push(json!(["packages/experimental/speech-to-text-sensevoice/src/input.ts","call_0_1468",90,value]));}
serde_json::to_writer(std::io::stdout().lock(),&out).unwrap();
}
