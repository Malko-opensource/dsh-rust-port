#[allow(dead_code)]
fn sha1(chunks: &[Vec<u8>]) -> Vec<u8> {
    let mut hash = sha1_smol::Sha1::new();
    for bytes in chunks { hash.update(bytes); }
    hash.digest().bytes().to_vec()
}

#[allow(dead_code)]
fn sha256(chunks: &[Vec<u8>]) -> Vec<u8> {
    use sha2::{Digest, Sha256};
    let mut hash = Sha256::new();
    for bytes in chunks { hash.update(bytes); }
    hash.finalize().to_vec()
}

#[allow(dead_code)]
fn encode(bytes: &[u8], format: &str) -> Vec<u16> {
    use base64::{engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD}, Engine};
    let s = match format {
        "hex" => crate::digest::hex(bytes),
        "base64" => STANDARD.encode(bytes),
        "base64url" => URL_SAFE_NO_PAD.encode(bytes),
        _ => unreachable!("literal Node digest format"),
    };
    s.encode_utf16().collect()
}

#[allow(dead_code)]
fn decode_base64(text: &[u16]) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(text.len() / 4 * 3);
    let mut pending = 0u16;
    let mut bits = 0;
    for &unit in text {
        let digit = match unit {
            65..=90 => unit - 65,
            97..=122 => unit - 97 + 26,
            48..=57 => unit - 48 + 52,
            43 | 45 => 62,
            47 | 95 => 63,
            61 => break,
            _ => continue,
        };
        pending = (pending << 6) | digit;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            bytes.push((pending >> bits) as u8);
        }
    }
    bytes
}

fn quote_text(text: &[u16]) -> Vec<u16> {
    crate::js_text::to_json(text).expect("quoted primitive string").get().encode_utf16().collect()
}

#[derive(Debug)]
pub struct FileUrlError {
    pub name: &'static str,
    pub code: Option<&'static str>,
    pub message: &'static str,
    pub input: Option<String>,
    pub base: Option<String>,
}
impl FileUrlError {
    fn new(name: &'static str, code: Option<&'static str>, message: &'static str) -> Self {
        Self { name, code, message, input: None, base: None }
    }
}

// Source ESM supplies its owning module URL. Resolving a URL performs no filesystem access.
fn module_file_path(base: &url::Url, relative: &str) -> Result<Vec<u16>, FileUrlError> {
    let resource = base.join(relative).map_err(|_| FileUrlError {
        name: "TypeError", code: Some("ERR_INVALID_URL"), message: "Invalid URL",
        input: Some(relative.into()), base: Some(base.to_string()),
    })?;
    if resource.scheme() != "file" {
        return Err(FileUrlError::new("TypeError", Some("ERR_INVALID_URL_SCHEME"), "The URL must be of scheme file"));
    }
    let windows = cfg!(windows);
    let host = resource.host_str().unwrap_or("");
    if !windows && !host.is_empty() {
        let message = if cfg!(target_os = "macos") { "File URL host must be \"localhost\" or empty on darwin" }
                      else { "File URL host must be \"localhost\" or empty on linux" };
        return Err(FileUrlError::new("TypeError", Some("ERR_INVALID_FILE_URL_HOST"), message));
    }
    let path_error = |message| FileUrlError {
        name: "TypeError", code: Some("ERR_INVALID_FILE_URL_PATH"), message,
        input: Some(resource.to_string()), base: None,
    };
    let bytes = resource.path().as_bytes();
    // Node checks encoded separators before decoding, even if another escape is malformed.
    if bytes.windows(3).any(|part| part.eq_ignore_ascii_case(b"%2f") || windows && part.eq_ignore_ascii_case(b"%5c")) {
        return Err(path_error(if windows { "File URL path must not include encoded \\ or / characters" }
                              else { "File URL path must not include encoded / characters" }));
    }
    let malformed = || FileUrlError::new("URIError", None, "URI malformed");
    let mut decoded = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' {
            let hi = bytes.get(i+1).and_then(|b| (*b as char).to_digit(16)).ok_or_else(malformed)?;
            let lo = bytes.get(i+2).and_then(|b| (*b as char).to_digit(16)).ok_or_else(malformed)?;
            decoded.push((hi*16+lo) as u8);
            i += 3;
        } else {
            decoded.push(if windows && bytes[i] == b'/' { b'\\' } else { bytes[i] });
            i += 1;
        }
    }
    let path = String::from_utf8(decoded).map_err(|_| malformed())?;
    if !windows { return Ok(path.encode_utf16().collect()); }
    if !host.is_empty() {
        let name = if matches!(resource.host(), Some(url::Host::Domain(_))) { url::quirks::domain_to_unicode(host) } else { host.into() };
        return Ok(format!("\\\\{}{}",name,path).encode_utf16().collect());
    }
    if !path.as_bytes().get(1).is_some_and(u8::is_ascii_alphabetic) || path.as_bytes().get(2) != Some(&b':') {
        return Err(path_error("File URL path must be absolute"));
    }
    Ok(path[1..].encode_utf16().collect())
}

#[derive(Clone)]
pub struct ReadonlyStringSet(StringSet);
impl ReadonlyStringSet {
    pub fn has(&self,key:&[u16])->bool { self.0.has(key) }
    pub fn size(&self)->usize { self.0.size() }
    pub fn keys(&self)->StringSetIter { self.0.keys() }
    pub fn values(&self)->StringSetIter { self.0.values() }
    pub fn entries(&self)->impl Iterator<Item=(crate::wire::WireText,crate::wire::WireText)> { self.0.entries() }
    pub fn for_each<E>(&self,mut visit:impl FnMut(&crate::wire::WireText,&crate::wire::WireText,&Self)->Result<(),E>)->Result<(),E>{
        self.0.for_each(|value,key,_|visit(value,key,self))
    }
    pub fn same_set(&self,other:&Self)->bool { self.0.same_set(&other.0) }
    // Explicit JS object access preserves mutable aliases of an object viewed through ReadonlySet.
    pub fn as_js_object(&self)->StringSet { self.0.clone() }
}
#[derive(Clone)]
pub struct StringSet(std::rc::Rc<std::cell::RefCell<StringSetState>>);
#[derive(Default)]
struct StringSetState { slots:Vec<Option<crate::wire::WireText>>, iterators:usize }
impl StringSet {
    pub fn new(values: Vec<crate::wire::WireText>) -> Self {
        let set=Self(std::rc::Rc::default());
        for value in values { set.add(value); }
        set
    }
    pub fn readonly(&self)->ReadonlyStringSet { ReadonlyStringSet(self.clone()) }
    pub fn same_set(&self, other:&Self)->bool { std::rc::Rc::ptr_eq(&self.0,&other.0) }
    pub fn size(&self)->usize { self.0.borrow().slots.iter().flatten().count() }
    pub fn has(&self, key:&[u16])->bool { self.0.borrow().slots.iter().flatten().any(|v|v.0==key) }
    pub fn add(&self, value:crate::wire::WireText)->Self {
        if !self.has(&value.0) { self.0.borrow_mut().slots.push(Some(value)); } self.clone()
    }
    pub fn delete(&self, key:&[u16])->bool {
        let mut state=self.0.borrow_mut();
        let Some(index)=state.slots.iter().position(|s|s.as_ref().is_some_and(|v|v.0==key)) else { return false; };
        if state.iterators==0 { state.slots.remove(index); } else { state.slots[index]=None; }
        true
    }
    pub fn clear(&self) {
        let mut state=self.0.borrow_mut();
        if state.iterators==0 { state.slots.clear(); } else { state.slots.fill(None); }
    }
    pub fn values(&self)->StringSetIter {
        self.0.borrow_mut().iterators+=1;
        StringSetIter {set:Some(self.clone()), index:0}
    }
    pub fn keys(&self)->StringSetIter { self.values() }
    pub fn entries(&self)->impl Iterator<Item=(crate::wire::WireText,crate::wire::WireText)> {
        self.values().map(|value|(value.clone(),value))
    }
    pub fn for_each<E>(&self,mut visit:impl FnMut(&crate::wire::WireText,&crate::wire::WireText,&Self)->Result<(),E>)->Result<(),E>{
        for value in self.values() { visit(&value,&value,self)?; } Ok(())
    }
}
pub struct StringSetIter { set:Option<StringSet>,index:usize }
impl StringSetIter {
    fn finish(&mut self) {
        if let Some(set)=self.set.take() {
            let mut state=set.0.borrow_mut(); state.iterators-=1;
            if state.iterators==0 { state.slots.retain(Option::is_some); }
        }
    }
}
impl Drop for StringSetIter { fn drop(&mut self) { self.finish(); } }
impl Iterator for StringSetIter {
    type Item=crate::wire::WireText;
    fn next(&mut self)->Option<Self::Item> {
        let set=self.set.as_ref()?;
        let state=set.0.borrow();
        while self.index<state.slots.len() {
            let item=state.slots[self.index].clone(); self.index+=1; if item.is_some(){return item}
        }
        drop(state); self.finish(); None
    }
}

pub struct FrozenDescriptor<T>(pub T);
impl<T> FrozenDescriptor<T> {
    pub fn writable(&self)->bool { false }
    pub fn enumerable(&self)->bool { true }
    pub fn configurable(&self)->bool { false }
}
// Mutable nested JSON remains owned by its originating object; freezing applies only to the outer class instance.
#[derive(Clone)]
pub enum JsonContainer {
    Array(crate::public_types::NativeArray<LiveJson>),
    Object(crate::public_types::Dictionary<LiveJson>),
}
#[derive(Clone)]
pub enum LiveJson { Null, Boolean(bool), Number(f64), String(crate::wire::WireText), Container(JsonContainer) }

pub mod port_base64_ee433cbcff02;
pub mod port_skills_129f8dd3e55d;
pub mod port_skills_30c8357a99ba;
pub mod port_digest_12e4e7dd40b1;
pub mod port_base64_url_22224b557650;
pub mod port_prompt_4dd594ebbb2b;
pub mod port_wrapup_b169bc3bfa5a;
pub mod port_image_0e9a632d0ff8;
pub mod port_inspectable_value_c83e47d77ded;
pub mod port_workspace_sid_5a0198abddd2;
pub mod port_plugin_manager_b27be3db80dd;
