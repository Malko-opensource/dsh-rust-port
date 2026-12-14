use ported_runtime::errno_predicates::{ErrnoValue, Kind};
use serde_json::json;
use std::{fs::{File,OpenOptions},io};
const MODES:&[&str]=&["null","undefined","number","string","boolean","symbol","plain","ordinary-error","foreign-error","inherited","function","nonstring","absent","proxy","change","throw-prototype","throw-has","throw-read"];
struct Sample<'a>{mode:&'a str,code:&'a str,reads:usize,trace:Vec<&'static str>}
impl<'a> Sample<'a>{
    fn new(mode:&'a str,code:&'a str)->Self{Self{mode,code,reads:0,trace:Vec::new()}}
    fn proxy(&self)->bool{matches!(self.mode,"proxy"|"change"|"throw-prototype"|"throw-has"|"throw-read")}
    fn primitive(&self)->bool{matches!(self.mode,"null"|"undefined"|"number"|"string"|"boolean"|"symbol")}
}
impl ErrnoValue for Sample<'_>{
    type Thrown=&'static str;
    fn kind(&self)->Kind{match self.mode{
        "null"=>Kind::Null,"undefined"=>Kind::Undefined,"function"|"number"|"string"|"boolean"|"symbol"=>Kind::Other,_=>Kind::Object}}
    fn instance_of_error(&mut self)->Result<bool,Self::Thrown>{
        if self.proxy(){self.trace.push("prototype");if self.mode=="throw-prototype"{return Err("marker");}return Ok(true);}
        Ok(matches!(self.mode,"ordinary-error"|"nonstring"|"absent"))
    }
    fn has_code(&mut self)->Result<bool,Self::Thrown>{
        if self.primitive(){return Err("TypeError");}
        if self.proxy(){self.trace.push("has:code");if self.mode=="throw-has"{return Err("marker");}}
        Ok(self.mode!="absent")
    }
    fn code_equals(&mut self,ascii:&str)->Result<bool,Self::Thrown>{
        if matches!(self.mode,"null"|"undefined"){return Err("TypeError");}
        if self.proxy(){self.trace.push("get:code");if self.mode=="throw-read"{return Err("marker");}}
        let current=if self.mode=="change"&&self.reads==0{"X"}else{self.code};
        self.reads+=1;
        Ok(!self.primitive()&&!matches!(self.mode,"absent"|"nonstring")&&current==ascii)
    }
}
fn file_errors()->Vec<io::Error>{
    let root=tempfile::tempdir().unwrap();
    let file=root.path().join("ordinary");
    std::fs::write(&file,b"bytes").unwrap();
    vec![File::open(root.path().join("absent")).unwrap_err(),
        File::open(root.path().join("absent").join("entry")).unwrap_err(),
        File::open(file.join("entry")).unwrap_err(),
        OpenOptions::new().write(true).create_new(true).open(file).unwrap_err()]
}

fn main(){
    let samples = file_errors();
    let mut observations=Vec::new();
    let mut files=Vec::new();
    for code in ["ENOENT","X"] { for mode in MODES {
        let mut v=Sample::new(mode,code);let result=ported_runtime::errno_predicates::port_profile_boot_95f45af53c4d::at_5996(&mut v);
        let outcome=match result {Ok(b)=>json!(b),Err(tag)=>json!(tag)};
        observations.push(json!(["apps/cli/src/profile-boot.ts","at_5996",code,mode,[outcome,v.trace]]));
    }}
    files.push(json!(["apps/cli/src/profile-boot.ts","at_5996",samples.iter().map(ported_runtime::errno_predicates::port_profile_boot_95f45af53c4d::io_at_5996).collect::<Vec<_>>() ]));
    for code in ["ENOENT","X"] { for mode in MODES {
        let mut v=Sample::new(mode,code);let result=ported_runtime::errno_predicates::port_command_installation_057ea818eb86::at_2140(&mut v);
        let outcome=match result {Ok(b)=>json!(b),Err(tag)=>json!(tag)};
        observations.push(json!(["apps/desktop/src/command-installation.ts","at_2140",code,mode,[outcome,v.trace]]));
    }}
    files.push(json!(["apps/desktop/src/command-installation.ts","at_2140",samples.iter().map(ported_runtime::errno_predicates::port_command_installation_057ea818eb86::io_at_2140).collect::<Vec<_>>() ]));
    for code in ["ENOENT","X"] { for mode in MODES {
        let mut v=Sample::new(mode,code);let result=ported_runtime::errno_predicates::port_command_installation_057ea818eb86::at_2862(&mut v);
        let outcome=match result {Ok(b)=>json!(b),Err(tag)=>json!(tag)};
        observations.push(json!(["apps/desktop/src/command-installation.ts","at_2862",code,mode,[outcome,v.trace]]));
    }}
    files.push(json!(["apps/desktop/src/command-installation.ts","at_2862",samples.iter().map(ported_runtime::errno_predicates::port_command_installation_057ea818eb86::io_at_2862).collect::<Vec<_>>() ]));
    for code in ["ENOENT","X"] { for mode in MODES {
        let mut v=Sample::new(mode,code);let result=ported_runtime::errno_predicates::port_command_installation_057ea818eb86::at_10814(&mut v);
        let outcome=match result {Ok(b)=>json!(b),Err(tag)=>json!(tag)};
        observations.push(json!(["apps/desktop/src/command-installation.ts","at_10814",code,mode,[outcome,v.trace]]));
    }}
    files.push(json!(["apps/desktop/src/command-installation.ts","at_10814",samples.iter().map(ported_runtime::errno_predicates::port_command_installation_057ea818eb86::io_at_10814).collect::<Vec<_>>() ]));
    for code in ["ENOENT","X"] { for mode in MODES {
        let mut v=Sample::new(mode,code);let result=ported_runtime::errno_predicates::port_crash_report_4b3bd234e55a::at_6989(&mut v);
        let outcome=match result {Ok(b)=>json!(b),Err(tag)=>json!(tag)};
        observations.push(json!(["apps/desktop/src/crash-report.ts","at_6989",code,mode,[outcome,v.trace]]));
    }}
    files.push(json!(["apps/desktop/src/crash-report.ts","at_6989",samples.iter().map(ported_runtime::errno_predicates::port_crash_report_4b3bd234e55a::io_at_6989).collect::<Vec<_>>() ]));
    for code in ["EEXIST","X"] { for mode in MODES {
        let mut v=Sample::new(mode,code);let result=ported_runtime::errno_predicates::port_file_actions_886d114d92b2::at_3686(&mut v);
        let outcome=match result {Ok(b)=>json!(b),Err(tag)=>json!(tag)};
        observations.push(json!(["apps/desktop/src/file-actions.ts","at_3686",code,mode,[outcome,v.trace]]));
    }}
    for code in ["ENOENT","X"] { for mode in MODES {
        let mut v=Sample::new(mode,code);let result=ported_runtime::errno_predicates::port_keybindings_975c5a1fe48c::at_1124(&mut v);
        let outcome=match result {Ok(b)=>json!(b),Err(tag)=>json!(tag)};
        observations.push(json!(["apps/desktop/src/keybindings.ts","at_1124",code,mode,[outcome,v.trace]]));
    }}
    files.push(json!(["apps/desktop/src/keybindings.ts","at_1124",samples.iter().map(ported_runtime::errno_predicates::port_keybindings_975c5a1fe48c::io_at_1124).collect::<Vec<_>>() ]));
    for code in ["ENOENT","X"] { for mode in MODES {
        let mut v=Sample::new(mode,code);let result=ported_runtime::errno_predicates::port_locale_cache_bc13ee04d427::at_829(&mut v);
        let outcome=match result {Ok(b)=>json!(b),Err(tag)=>json!(tag)};
        observations.push(json!(["apps/desktop/src/locale-cache.ts","at_829",code,mode,[outcome,v.trace]]));
    }}
    files.push(json!(["apps/desktop/src/locale-cache.ts","at_829",samples.iter().map(ported_runtime::errno_predicates::port_locale_cache_bc13ee04d427::io_at_829).collect::<Vec<_>>() ]));
    for code in ["ENOENT","X"] { for mode in MODES {
        let mut v=Sample::new(mode,code);let result=ported_runtime::errno_predicates::port_operation_history_17f8f5a6f24b::at_7458(&mut v);
        let outcome=match result {Ok(b)=>json!(b),Err(tag)=>json!(tag)};
        observations.push(json!(["apps/desktop/src/operation-history.ts","at_7458",code,mode,[outcome,v.trace]]));
    }}
    files.push(json!(["apps/desktop/src/operation-history.ts","at_7458",samples.iter().map(ported_runtime::errno_predicates::port_operation_history_17f8f5a6f24b::io_at_7458).collect::<Vec<_>>() ]));
    for code in ["ENOENT","X"] { for mode in MODES {
        let mut v=Sample::new(mode,code);let result=ported_runtime::errno_predicates::port_operation_journal_e72cab1c8b85::at_5031(&mut v);
        let outcome=match result {Ok(b)=>json!(b),Err(tag)=>json!(tag)};
        observations.push(json!(["apps/desktop/src/operation-journal.ts","at_5031",code,mode,[outcome,v.trace]]));
    }}
    files.push(json!(["apps/desktop/src/operation-journal.ts","at_5031",samples.iter().map(ported_runtime::errno_predicates::port_operation_journal_e72cab1c8b85::io_at_5031).collect::<Vec<_>>() ]));
    for code in ["ENOENT","X"] { for mode in MODES {
        let mut v=Sample::new(mode,code);let result=ported_runtime::errno_predicates::port_operation_journal_e72cab1c8b85::at_6328(&mut v);
        let outcome=match result {Ok(b)=>json!(b),Err(tag)=>json!(tag)};
        observations.push(json!(["apps/desktop/src/operation-journal.ts","at_6328",code,mode,[outcome,v.trace]]));
    }}
    files.push(json!(["apps/desktop/src/operation-journal.ts","at_6328",samples.iter().map(ported_runtime::errno_predicates::port_operation_journal_e72cab1c8b85::io_at_6328).collect::<Vec<_>>() ]));
    for code in ["ENOENT","X"] { for mode in MODES {
        let mut v=Sample::new(mode,code);let result=ported_runtime::errno_predicates::port_operation_journal_e72cab1c8b85::at_6536(&mut v);
        let outcome=match result {Ok(b)=>json!(b),Err(tag)=>json!(tag)};
        observations.push(json!(["apps/desktop/src/operation-journal.ts","at_6536",code,mode,[outcome,v.trace]]));
    }}
    files.push(json!(["apps/desktop/src/operation-journal.ts","at_6536",samples.iter().map(ported_runtime::errno_predicates::port_operation_journal_e72cab1c8b85::io_at_6536).collect::<Vec<_>>() ]));
    for code in ["EEXIST","X"] { for mode in MODES {
        let mut v=Sample::new(mode,code);let result=ported_runtime::errno_predicates::port_project_manager_4d09a9530ac8::at_4247(&mut v);
        let outcome=match result {Ok(b)=>json!(b),Err(tag)=>json!(tag)};
        observations.push(json!(["apps/desktop/src/project-manager.ts","at_4247",code,mode,[outcome,v.trace]]));
    }}
    for code in ["ENOENT","X"] { for mode in MODES {
        let mut v=Sample::new(mode,code);let result=ported_runtime::errno_predicates::port_settings_file_5c7566290ad1::at_4965(&mut v);
        let outcome=match result {Ok(b)=>json!(b),Err(tag)=>json!(tag)};
        observations.push(json!(["apps/desktop/src/settings-file.ts","at_4965",code,mode,[outcome,v.trace]]));
    }}
    files.push(json!(["apps/desktop/src/settings-file.ts","at_4965",samples.iter().map(ported_runtime::errno_predicates::port_settings_file_5c7566290ad1::io_at_4965).collect::<Vec<_>>() ]));
    for code in ["EEXIST","X"] { for mode in MODES {
        let mut v=Sample::new(mode,code);let result=ported_runtime::errno_predicates::port_settings_file_5c7566290ad1::at_9194(&mut v);
        let outcome=match result {Ok(b)=>json!(b),Err(tag)=>json!(tag)};
        observations.push(json!(["apps/desktop/src/settings-file.ts","at_9194",code,mode,[outcome,v.trace]]));
    }}
    for code in ["ENOENT","X"] { for mode in MODES {
        let mut v=Sample::new(mode,code);let result=ported_runtime::errno_predicates::port_discard_6d8d74a70aef::at_2239(&mut v);
        let outcome=match result {Ok(b)=>json!(b),Err(tag)=>json!(tag)};
        observations.push(json!(["apps/desktop/src/updates/electron-updater/discard.ts","at_2239",code,mode,[outcome,v.trace]]));
    }}
    files.push(json!(["apps/desktop/src/updates/electron-updater/discard.ts","at_2239",samples.iter().map(ported_runtime::errno_predicates::port_discard_6d8d74a70aef::io_at_2239).collect::<Vec<_>>() ]));
    for code in ["ENOENT","X"] { for mode in MODES {
        let mut v=Sample::new(mode,code);let result=ported_runtime::errno_predicates::port_web_document_13d2f429eba8::at_1460(&mut v);
        let outcome=match result {Ok(b)=>json!(b),Err(tag)=>json!(tag)};
        observations.push(json!(["apps/desktop/src/web-document.ts","at_1460",code,mode,[outcome,v.trace]]));
    }}
    files.push(json!(["apps/desktop/src/web-document.ts","at_1460",samples.iter().map(ported_runtime::errno_predicates::port_web_document_13d2f429eba8::io_at_1460).collect::<Vec<_>>() ]));
    for code in ["ENOENT","X"] { for mode in MODES {
        let mut v=Sample::new(mode,code);let result=ported_runtime::errno_predicates::port_file_store_0e045de161b7::at_6450(&mut v);
        let outcome=match result {Ok(b)=>json!(b),Err(tag)=>json!(tag)};
        observations.push(json!(["packages/attachment/attachment-local/src/file-store.ts","at_6450",code,mode,[outcome,v.trace]]));
    }}
    files.push(json!(["packages/attachment/attachment-local/src/file-store.ts","at_6450",samples.iter().map(ported_runtime::errno_predicates::port_file_store_0e045de161b7::io_at_6450).collect::<Vec<_>>() ]));
    for code in ["ENOENT","X"] { for mode in MODES {
        let mut v=Sample::new(mode,code);let result=ported_runtime::errno_predicates::port_request_image_c3afdbb9d5db::at_7255(&mut v);
        let outcome=match result {Ok(b)=>json!(b),Err(tag)=>json!(tag)};
        observations.push(json!(["packages/attachment/attachment-local/src/request-image.ts","at_7255",code,mode,[outcome,v.trace]]));
    }}
    files.push(json!(["packages/attachment/attachment-local/src/request-image.ts","at_7255",samples.iter().map(ported_runtime::errno_predicates::port_request_image_c3afdbb9d5db::io_at_7255).collect::<Vec<_>>() ]));
    for code in ["EEXIST","X"] { for mode in MODES {
        let mut v=Sample::new(mode,code);let result=ported_runtime::errno_predicates::port_store_98ead2638c19::at_11705(&mut v);
        let outcome=match result {Ok(b)=>json!(b),Err(tag)=>json!(tag)};
        observations.push(json!(["packages/attachment/attachment-local/src/store.ts","at_11705",code,mode,[outcome,v.trace]]));
    }}
    for code in ["EEXIST","X"] { for mode in MODES {
        let mut v=Sample::new(mode,code);let result=ported_runtime::errno_predicates::port_store_98ead2638c19::at_14704(&mut v);
        let outcome=match result {Ok(b)=>json!(b),Err(tag)=>json!(tag)};
        observations.push(json!(["packages/attachment/attachment-local/src/store.ts","at_14704",code,mode,[outcome,v.trace]]));
    }}
    for code in ["ENOENT","X"] { for mode in MODES {
        let mut v=Sample::new(mode,code);let result=ported_runtime::errno_predicates::port_store_98ead2638c19::at_16715(&mut v);
        let outcome=match result {Ok(b)=>json!(b),Err(tag)=>json!(tag)};
        observations.push(json!(["packages/attachment/attachment-local/src/store.ts","at_16715",code,mode,[outcome,v.trace]]));
    }}
    files.push(json!(["packages/attachment/attachment-local/src/store.ts","at_16715",samples.iter().map(ported_runtime::errno_predicates::port_store_98ead2638c19::io_at_16715).collect::<Vec<_>>() ]));
    for code in ["ENOENT","X"] { for mode in MODES {
        let mut v=Sample::new(mode,code);let result=ported_runtime::errno_predicates::port_store_98ead2638c19::at_18272(&mut v);
        let outcome=match result {Ok(b)=>json!(b),Err(tag)=>json!(tag)};
        observations.push(json!(["packages/attachment/attachment-local/src/store.ts","at_18272",code,mode,[outcome,v.trace]]));
    }}
    files.push(json!(["packages/attachment/attachment-local/src/store.ts","at_18272",samples.iter().map(ported_runtime::errno_predicates::port_store_98ead2638c19::io_at_18272).collect::<Vec<_>>() ]));
    for code in ["ENOENT","X"] { for mode in MODES {
        let mut v=Sample::new(mode,code);let result=ported_runtime::errno_predicates::port_compatibility_preflight_4b08c2cf469a::at_2892(&mut v);
        let outcome=match result {Ok(b)=>json!(b),Err(tag)=>json!(tag)};
        observations.push(json!(["packages/boot/app-boot/src/compatibility-preflight.ts","at_2892",code,mode,[outcome,v.trace]]));
    }}
    files.push(json!(["packages/boot/app-boot/src/compatibility-preflight.ts","at_2892",samples.iter().map(ported_runtime::errno_predicates::port_compatibility_preflight_4b08c2cf469a::io_at_2892).collect::<Vec<_>>() ]));
    for code in ["ENOENT","X"] { for mode in MODES {
        let mut v=Sample::new(mode,code);let result=ported_runtime::errno_predicates::port_collect_0b257686ec44::at_7632(&mut v);
        let outcome=match result {Ok(b)=>json!(b),Err(tag)=>json!(tag)};
        observations.push(json!(["packages/boot/app-boot/src/config-schema/collect.ts","at_7632",code,mode,[outcome,v.trace]]));
    }}
    files.push(json!(["packages/boot/app-boot/src/config-schema/collect.ts","at_7632",samples.iter().map(ported_runtime::errno_predicates::port_collect_0b257686ec44::io_at_7632).collect::<Vec<_>>() ]));
    for code in ["ENOENT","X"] { for mode in MODES {
        let mut v=Sample::new(mode,code);let result=ported_runtime::errno_predicates::port_collect_0b257686ec44::at_7954(&mut v);
        let outcome=match result {Ok(b)=>json!(b),Err(tag)=>json!(tag)};
        observations.push(json!(["packages/boot/app-boot/src/config-schema/collect.ts","at_7954",code,mode,[outcome,v.trace]]));
    }}
    files.push(json!(["packages/boot/app-boot/src/config-schema/collect.ts","at_7954",samples.iter().map(ported_runtime::errno_predicates::port_collect_0b257686ec44::io_at_7954).collect::<Vec<_>>() ]));
    for code in ["ENOENT","X"] { for mode in MODES {
        let mut v=Sample::new(mode,code);let result=ported_runtime::errno_predicates::port_index_ed505c0d4273::at_5958(&mut v);
        let outcome=match result {Ok(b)=>json!(b),Err(tag)=>json!(tag)};
        observations.push(json!(["packages/boot/app-boot/src/index.ts","at_5958",code,mode,[outcome,v.trace]]));
    }}
    files.push(json!(["packages/boot/app-boot/src/index.ts","at_5958",samples.iter().map(ported_runtime::errno_predicates::port_index_ed505c0d4273::io_at_5958).collect::<Vec<_>>() ]));
    for code in ["ENOENT","X"] { for mode in MODES {
        let mut v=Sample::new(mode,code);let result=ported_runtime::errno_predicates::port_index_ed505c0d4273::at_10324(&mut v);
        let outcome=match result {Ok(b)=>json!(b),Err(tag)=>json!(tag)};
        observations.push(json!(["packages/boot/app-boot/src/index.ts","at_10324",code,mode,[outcome,v.trace]]));
    }}
    files.push(json!(["packages/boot/app-boot/src/index.ts","at_10324",samples.iter().map(ported_runtime::errno_predicates::port_index_ed505c0d4273::io_at_10324).collect::<Vec<_>>() ]));
    for code in ["ENOENT","X"] { for mode in MODES {
        let mut v=Sample::new(mode,code);let result=ported_runtime::errno_predicates::port_index_ed505c0d4273::at_27467(&mut v);
        let outcome=match result {Ok(b)=>json!(b),Err(tag)=>json!(tag)};
        observations.push(json!(["packages/boot/app-boot/src/index.ts","at_27467",code,mode,[outcome,v.trace]]));
    }}
    files.push(json!(["packages/boot/app-boot/src/index.ts","at_27467",samples.iter().map(ported_runtime::errno_predicates::port_index_ed505c0d4273::io_at_27467).collect::<Vec<_>>() ]));
    for code in ["ENOENT","X"] { for mode in MODES {
        let mut v=Sample::new(mode,code);let result=ported_runtime::errno_predicates::port_profile_compatibility_7c390150607a::at_3672(&mut v);
        let outcome=match result {Ok(b)=>json!(b),Err(tag)=>json!(tag)};
        observations.push(json!(["packages/boot/app-boot/src/profile-compatibility.ts","at_3672",code,mode,[outcome,v.trace]]));
    }}
    files.push(json!(["packages/boot/app-boot/src/profile-compatibility.ts","at_3672",samples.iter().map(ported_runtime::errno_predicates::port_profile_compatibility_7c390150607a::io_at_3672).collect::<Vec<_>>() ]));
    for code in ["ENOENT","X"] { for mode in MODES {
        let mut v=Sample::new(mode,code);let result=ported_runtime::errno_predicates::port_profile_sanitize_728bb417cdde::at_1610(&mut v);
        let outcome=match result {Ok(b)=>json!(b),Err(tag)=>json!(tag)};
        observations.push(json!(["packages/boot/app-boot/src/profile-sanitize.ts","at_1610",code,mode,[outcome,v.trace]]));
    }}
    files.push(json!(["packages/boot/app-boot/src/profile-sanitize.ts","at_1610",samples.iter().map(ported_runtime::errno_predicates::port_profile_sanitize_728bb417cdde::io_at_1610).collect::<Vec<_>>() ]));
    for code in ["ENOENT","X"] { for mode in MODES {
        let mut v=Sample::new(mode,code);let result=ported_runtime::errno_predicates::port_profile_8e680696709e::at_13595(&mut v);
        let outcome=match result {Ok(b)=>json!(b),Err(tag)=>json!(tag)};
        observations.push(json!(["packages/boot/app-boot/src/profile.ts","at_13595",code,mode,[outcome,v.trace]]));
    }}
    files.push(json!(["packages/boot/app-boot/src/profile.ts","at_13595",samples.iter().map(ported_runtime::errno_predicates::port_profile_8e680696709e::io_at_13595).collect::<Vec<_>>() ]));
    for code in ["ENOENT","X"] { for mode in MODES {
        let mut v=Sample::new(mode,code);let result=ported_runtime::errno_predicates::port_profile_8e680696709e::at_14027(&mut v);
        let outcome=match result {Ok(b)=>json!(b),Err(tag)=>json!(tag)};
        observations.push(json!(["packages/boot/app-boot/src/profile.ts","at_14027",code,mode,[outcome,v.trace]]));
    }}
    files.push(json!(["packages/boot/app-boot/src/profile.ts","at_14027",samples.iter().map(ported_runtime::errno_predicates::port_profile_8e680696709e::io_at_14027).collect::<Vec<_>>() ]));
    for code in ["ENOENT","X"] { for mode in MODES {
        let mut v=Sample::new(mode,code);let result=ported_runtime::errno_predicates::port_profile_8e680696709e::at_15016(&mut v);
        let outcome=match result {Ok(b)=>json!(b),Err(tag)=>json!(tag)};
        observations.push(json!(["packages/boot/app-boot/src/profile.ts","at_15016",code,mode,[outcome,v.trace]]));
    }}
    files.push(json!(["packages/boot/app-boot/src/profile.ts","at_15016",samples.iter().map(ported_runtime::errno_predicates::port_profile_8e680696709e::io_at_15016).collect::<Vec<_>>() ]));
    for code in ["ENOENT","X"] { for mode in MODES {
        let mut v=Sample::new(mode,code);let result=ported_runtime::errno_predicates::port_profile_8e680696709e::at_27600(&mut v);
        let outcome=match result {Ok(b)=>json!(b),Err(tag)=>json!(tag)};
        observations.push(json!(["packages/boot/app-boot/src/profile.ts","at_27600",code,mode,[outcome,v.trace]]));
    }}
    files.push(json!(["packages/boot/app-boot/src/profile.ts","at_27600",samples.iter().map(ported_runtime::errno_predicates::port_profile_8e680696709e::io_at_27600).collect::<Vec<_>>() ]));
    for code in ["ENOENT","X"] { for mode in MODES {
        let mut v=Sample::new(mode,code);let result=ported_runtime::errno_predicates::port_index_ed43f9a3d8c4::at_14134(&mut v);
        let outcome=match result {Ok(b)=>json!(b),Err(tag)=>json!(tag)};
        observations.push(json!(["packages/boot/config-editor/src/index.ts","at_14134",code,mode,[outcome,v.trace]]));
    }}
    files.push(json!(["packages/boot/config-editor/src/index.ts","at_14134",samples.iter().map(ported_runtime::errno_predicates::port_index_ed43f9a3d8c4::io_at_14134).collect::<Vec<_>>() ]));
    for code in ["ENOENT","X"] { for mode in MODES {
        let mut v=Sample::new(mode,code);let result=ported_runtime::errno_predicates::port_index_75fcb6eb62a7::at_2095(&mut v);
        let outcome=match result {Ok(b)=>json!(b),Err(tag)=>json!(tag)};
        observations.push(json!(["packages/boot/hmr/src/index.ts","at_2095",code,mode,[outcome,v.trace]]));
    }}
    files.push(json!(["packages/boot/hmr/src/index.ts","at_2095",samples.iter().map(ported_runtime::errno_predicates::port_index_75fcb6eb62a7::io_at_2095).collect::<Vec<_>>() ]));
    for code in ["ENOENT","X"] { for mode in MODES {
        let mut v=Sample::new(mode,code);let result=ported_runtime::errno_predicates::port_index_75fcb6eb62a7::at_17084(&mut v);
        let outcome=match result {Ok(b)=>json!(b),Err(tag)=>json!(tag)};
        observations.push(json!(["packages/boot/hmr/src/index.ts","at_17084",code,mode,[outcome,v.trace]]));
    }}
    files.push(json!(["packages/boot/hmr/src/index.ts","at_17084",samples.iter().map(ported_runtime::errno_predicates::port_index_75fcb6eb62a7::io_at_17084).collect::<Vec<_>>() ]));
    for code in ["ENOENT","X"] { for mode in MODES {
        let mut v=Sample::new(mode,code);let result=ported_runtime::errno_predicates::port_watch_config_7cf0d2be9696::at_841(&mut v);
        let outcome=match result {Ok(b)=>json!(b),Err(tag)=>json!(tag)};
        observations.push(json!(["packages/boot/hmr/src/watch-config.ts","at_841",code,mode,[outcome,v.trace]]));
    }}
    files.push(json!(["packages/boot/hmr/src/watch-config.ts","at_841",samples.iter().map(ported_runtime::errno_predicates::port_watch_config_7cf0d2be9696::io_at_841).collect::<Vec<_>>() ]));
    for code in ["ENOENT","X"] { for mode in MODES {
        let mut v=Sample::new(mode,code);let result=ported_runtime::errno_predicates::port_build_approval_11f22aa82271::at_1548(&mut v);
        let outcome=match result {Ok(b)=>json!(b),Err(tag)=>json!(tag)};
        observations.push(json!(["packages/boot/plugin-manager/src/build-approval.ts","at_1548",code,mode,[outcome,v.trace]]));
    }}
    files.push(json!(["packages/boot/plugin-manager/src/build-approval.ts","at_1548",samples.iter().map(ported_runtime::errno_predicates::port_build_approval_11f22aa82271::io_at_1548).collect::<Vec<_>>() ]));
    for code in ["ENOENT","X"] { for mode in MODES {
        let mut v=Sample::new(mode,code);let result=ported_runtime::errno_predicates::port_index_59c8742e1990::at_88612(&mut v);
        let outcome=match result {Ok(b)=>json!(b),Err(tag)=>json!(tag)};
        observations.push(json!(["packages/boot/plugin-manager/src/index.ts","at_88612",code,mode,[outcome,v.trace]]));
    }}
    files.push(json!(["packages/boot/plugin-manager/src/index.ts","at_88612",samples.iter().map(ported_runtime::errno_predicates::port_index_59c8742e1990::io_at_88612).collect::<Vec<_>>() ]));
    for code in ["ENOENT","X"] { for mode in MODES {
        let mut v=Sample::new(mode,code);let result=ported_runtime::errno_predicates::port_operations_9cffff01d846::at_10134(&mut v);
        let outcome=match result {Ok(b)=>json!(b),Err(tag)=>json!(tag)};
        observations.push(json!(["packages/boot/plugin-manager/src/operations.ts","at_10134",code,mode,[outcome,v.trace]]));
    }}
    files.push(json!(["packages/boot/plugin-manager/src/operations.ts","at_10134",samples.iter().map(ported_runtime::errno_predicates::port_operations_9cffff01d846::io_at_10134).collect::<Vec<_>>() ]));
    for code in ["ENOENT","X"] { for mode in MODES {
        let mut v=Sample::new(mode,code);let result=ported_runtime::errno_predicates::port_patch_8a90bbdf442f::at_1755(&mut v);
        let outcome=match result {Ok(b)=>json!(b),Err(tag)=>json!(tag)};
        observations.push(json!(["packages/boot/plugin-manager/src/patch.ts","at_1755",code,mode,[outcome,v.trace]]));
    }}
    files.push(json!(["packages/boot/plugin-manager/src/patch.ts","at_1755",samples.iter().map(ported_runtime::errno_predicates::port_patch_8a90bbdf442f::io_at_1755).collect::<Vec<_>>() ]));
    for code in ["ENOENT","X"] { for mode in MODES {
        let mut v=Sample::new(mode,code);let result=ported_runtime::errno_predicates::port_index_a68b2cd06c68::at_3348(&mut v);
        let outcome=match result {Ok(b)=>json!(b),Err(tag)=>json!(tag)};
        observations.push(json!(["packages/client/hmr/src/index.ts","at_3348",code,mode,[outcome,v.trace]]));
    }}
    files.push(json!(["packages/client/hmr/src/index.ts","at_3348",samples.iter().map(ported_runtime::errno_predicates::port_index_a68b2cd06c68::io_at_3348).collect::<Vec<_>>() ]));
    for code in ["ENOENT","X"] { for mode in MODES {
        let mut v=Sample::new(mode,code);let result=ported_runtime::errno_predicates::port_index_a68b2cd06c68::at_3898(&mut v);
        let outcome=match result {Ok(b)=>json!(b),Err(tag)=>json!(tag)};
        observations.push(json!(["packages/client/hmr/src/index.ts","at_3898",code,mode,[outcome,v.trace]]));
    }}
    files.push(json!(["packages/client/hmr/src/index.ts","at_3898",samples.iter().map(ported_runtime::errno_predicates::port_index_a68b2cd06c68::io_at_3898).collect::<Vec<_>>() ]));
    for code in ["ENOENT","X"] { for mode in MODES {
        let mut v=Sample::new(mode,code);let result=ported_runtime::errno_predicates::port_index_3be6c00860e9::at_16300(&mut v);
        let outcome=match result {Ok(b)=>json!(b),Err(tag)=>json!(tag)};
        observations.push(json!(["packages/client/modules/src/index.ts","at_16300",code,mode,[outcome,v.trace]]));
    }}
    files.push(json!(["packages/client/modules/src/index.ts","at_16300",samples.iter().map(ported_runtime::errno_predicates::port_index_3be6c00860e9::io_at_16300).collect::<Vec<_>>() ]));
    for code in ["ENOENT","X"] { for mode in MODES {
        let mut v=Sample::new(mode,code);let result=ported_runtime::errno_predicates::port_index_3be6c00860e9::at_45014(&mut v);
        let outcome=match result {Ok(b)=>json!(b),Err(tag)=>json!(tag)};
        observations.push(json!(["packages/client/modules/src/index.ts","at_45014",code,mode,[outcome,v.trace]]));
    }}
    files.push(json!(["packages/client/modules/src/index.ts","at_45014",samples.iter().map(ported_runtime::errno_predicates::port_index_3be6c00860e9::io_at_45014).collect::<Vec<_>>() ]));
    for code in ["ENOENT","ENOTDIR","X"] { for mode in MODES {
        let mut v=Sample::new(mode,code);let result=ported_runtime::errno_predicates::port_files_4b104e93cafb::at_4995(&mut v);
        let outcome=match result {Ok(b)=>json!(b),Err(tag)=>json!(tag)};
        observations.push(json!(["packages/context/agent-instructions/src/files.ts","at_4995",code,mode,[outcome,v.trace]]));
    }}
    for code in ["ENOENT","X"] { for mode in MODES {
        let mut v=Sample::new(mode,code);let result=ported_runtime::errno_predicates::port_index_1dfe886c2b7f::at_6885(&mut v);
        let outcome=match result {Ok(b)=>json!(b),Err(tag)=>json!(tag)};
        observations.push(json!(["packages/credentials/credentials-local/src/index.ts","at_6885",code,mode,[outcome,v.trace]]));
    }}
    files.push(json!(["packages/credentials/credentials-local/src/index.ts","at_6885",samples.iter().map(ported_runtime::errno_predicates::port_index_1dfe886c2b7f::io_at_6885).collect::<Vec<_>>() ]));
    for code in ["ENOENT","X"] { for mode in MODES {
        let mut v=Sample::new(mode,code);let result=ported_runtime::errno_predicates::port_capture_be415b27c572::at_966(&mut v);
        let outcome=match result {Ok(b)=>json!(b),Err(tag)=>json!(tag)};
        observations.push(json!(["packages/deliverables/workspace-changes/src/capture.ts","at_966",code,mode,[outcome,v.trace]]));
    }}
    files.push(json!(["packages/deliverables/workspace-changes/src/capture.ts","at_966",samples.iter().map(ported_runtime::errno_predicates::port_capture_be415b27c572::io_at_966).collect::<Vec<_>>() ]));
    for code in ["EEXIST","X"] { for mode in MODES {
        let mut v=Sample::new(mode,code);let result=ported_runtime::errno_predicates::port_capture_be415b27c572::at_2966(&mut v);
        let outcome=match result {Ok(b)=>json!(b),Err(tag)=>json!(tag)};
        observations.push(json!(["packages/deliverables/workspace-changes/src/capture.ts","at_2966",code,mode,[outcome,v.trace]]));
    }}
    for code in ["ENOENT","X"] { for mode in MODES {
        let mut v=Sample::new(mode,code);let result=ported_runtime::errno_predicates::port_git_e7074c76645e::at_4594(&mut v);
        let outcome=match result {Ok(b)=>json!(b),Err(tag)=>json!(tag)};
        observations.push(json!(["packages/deliverables/workspace-changes/src/git.ts","at_4594",code,mode,[outcome,v.trace]]));
    }}
    files.push(json!(["packages/deliverables/workspace-changes/src/git.ts","at_4594",samples.iter().map(ported_runtime::errno_predicates::port_git_e7074c76645e::io_at_4594).collect::<Vec<_>>() ]));
    for code in ["ENOENT","X"] { for mode in MODES {
        let mut v=Sample::new(mode,code);let result=ported_runtime::errno_predicates::port_outputs_d459abcbd5d8::at_2080(&mut v);
        let outcome=match result {Ok(b)=>json!(b),Err(tag)=>json!(tag)};
        observations.push(json!(["packages/document/office-kit/src/outputs.ts","at_2080",code,mode,[outcome,v.trace]]));
    }}
    files.push(json!(["packages/document/office-kit/src/outputs.ts","at_2080",samples.iter().map(ported_runtime::errno_predicates::port_outputs_d459abcbd5d8::io_at_2080).collect::<Vec<_>>() ]));
    for code in ["EEXIST","X"] { for mode in MODES {
        let mut v=Sample::new(mode,code);let result=ported_runtime::errno_predicates::port_shared_native_51ae62325e25::at_6262(&mut v);
        let outcome=match result {Ok(b)=>json!(b),Err(tag)=>json!(tag)};
        observations.push(json!(["packages/experimental/cua-macos/src/shared-native.ts","at_6262",code,mode,[outcome,v.trace]]));
    }}
    for code in ["ENOENT","X"] { for mode in MODES {
        let mut v=Sample::new(mode,code);let result=ported_runtime::errno_predicates::port_windows_host_31590c9442e9::at_4761(&mut v);
        let outcome=match result {Ok(b)=>json!(b),Err(tag)=>json!(tag)};
        observations.push(json!(["packages/experimental/cua-windows/src/windows-host.ts","at_4761",code,mode,[outcome,v.trace]]));
    }}
    files.push(json!(["packages/experimental/cua-windows/src/windows-host.ts","at_4761",samples.iter().map(ported_runtime::errno_predicates::port_windows_host_31590c9442e9::io_at_4761).collect::<Vec<_>>() ]));
    for code in ["ENOENT","X"] { for mode in MODES {
        let mut v=Sample::new(mode,code);let result=ported_runtime::errno_predicates::port_native_build_9e273a8d05c8::at_1486(&mut v);
        let outcome=match result {Ok(b)=>json!(b),Err(tag)=>json!(tag)};
        observations.push(json!(["packages/experimental/cua/src/native-build.ts","at_1486",code,mode,[outcome,v.trace]]));
    }}
    files.push(json!(["packages/experimental/cua/src/native-build.ts","at_1486",samples.iter().map(ported_runtime::errno_predicates::port_native_build_9e273a8d05c8::io_at_1486).collect::<Vec<_>>() ]));
    for code in ["ENOENT","X"] { for mode in MODES {
        let mut v=Sample::new(mode,code);let result=ported_runtime::errno_predicates::port_discover_476bbe1b7a9e::at_4965(&mut v);
        let outcome=match result {Ok(b)=>json!(b),Err(tag)=>json!(tag)};
        observations.push(json!(["packages/experimental/environment-ssh-config/src/discover.ts","at_4965",code,mode,[outcome,v.trace]]));
    }}
    files.push(json!(["packages/experimental/environment-ssh-config/src/discover.ts","at_4965",samples.iter().map(ported_runtime::errno_predicates::port_discover_476bbe1b7a9e::io_at_4965).collect::<Vec<_>>() ]));
    for code in ["ESRCH","X"] { for mode in MODES {
        let mut v=Sample::new(mode,code);let result=ported_runtime::errno_predicates::port_daemon_2313b350865c::at_13099(&mut v);
        let outcome=match result {Ok(b)=>json!(b),Err(tag)=>json!(tag)};
        observations.push(json!(["packages/experimental/environment/src/daemon.ts","at_13099",code,mode,[outcome,v.trace]]));
    }}
    for code in ["EADDRINUSE","X"] { for mode in MODES {
        let mut v=Sample::new(mode,code);let result=ported_runtime::errno_predicates::port_endpoint_86fcee84e351::at_11060(&mut v);
        let outcome=match result {Ok(b)=>json!(b),Err(tag)=>json!(tag)};
        observations.push(json!(["packages/experimental/inspector/src/worker/bridge/endpoint.ts","at_11060",code,mode,[outcome,v.trace]]));
    }}
    for code in ["ENOENT","X"] { for mode in MODES {
        let mut v=Sample::new(mode,code);let result=ported_runtime::errno_predicates::port_fork_registry_6c089e878690::at_20210(&mut v);
        let outcome=match result {Ok(b)=>json!(b),Err(tag)=>json!(tag)};
        observations.push(json!(["packages/experimental/liveshare/src/host/fork-registry.ts","at_20210",code,mode,[outcome,v.trace]]));
    }}
    files.push(json!(["packages/experimental/liveshare/src/host/fork-registry.ts","at_20210",samples.iter().map(ported_runtime::errno_predicates::port_fork_registry_6c089e878690::io_at_20210).collect::<Vec<_>>() ]));
    for code in ["EEXIST","X"] { for mode in MODES {
        let mut v=Sample::new(mode,code);let result=ported_runtime::errno_predicates::port_owner_host_claim_4c1b33316ae3::at_6317(&mut v);
        let outcome=match result {Ok(b)=>json!(b),Err(tag)=>json!(tag)};
        observations.push(json!(["packages/experimental/liveshare/src/host/owner-host-claim.ts","at_6317",code,mode,[outcome,v.trace]]));
    }}
    for code in ["EPERM","X"] { for mode in MODES {
        let mut v=Sample::new(mode,code);let result=ported_runtime::errno_predicates::port_owner_host_claim_4c1b33316ae3::at_9672(&mut v);
        let outcome=match result {Ok(b)=>json!(b),Err(tag)=>json!(tag)};
        observations.push(json!(["packages/experimental/liveshare/src/host/owner-host-claim.ts","at_9672",code,mode,[outcome,v.trace]]));
    }}
    for code in ["ENOENT","X"] { for mode in MODES {
        let mut v=Sample::new(mode,code);let result=ported_runtime::errno_predicates::port_runtime_ac58d002cd57::at_1890(&mut v);
        let outcome=match result {Ok(b)=>json!(b),Err(tag)=>json!(tag)};
        observations.push(json!(["packages/experimental/speech-to-text-sensevoice/src/runtime.ts","at_1890",code,mode,[outcome,v.trace]]));
    }}
    files.push(json!(["packages/experimental/speech-to-text-sensevoice/src/runtime.ts","at_1890",samples.iter().map(ported_runtime::errno_predicates::port_runtime_ac58d002cd57::io_at_1890).collect::<Vec<_>>() ]));
    for code in ["ENOENT","X"] { for mode in MODES {
        let mut v=Sample::new(mode,code);let result=ported_runtime::errno_predicates::port_runtime_ac58d002cd57::at_3244(&mut v);
        let outcome=match result {Ok(b)=>json!(b),Err(tag)=>json!(tag)};
        observations.push(json!(["packages/experimental/speech-to-text-sensevoice/src/runtime.ts","at_3244",code,mode,[outcome,v.trace]]));
    }}
    files.push(json!(["packages/experimental/speech-to-text-sensevoice/src/runtime.ts","at_3244",samples.iter().map(ported_runtime::errno_predicates::port_runtime_ac58d002cd57::io_at_3244).collect::<Vec<_>>() ]));
    for code in ["ENOENT","X"] { for mode in MODES {
        let mut v=Sample::new(mode,code);let result=ported_runtime::errno_predicates::port_fs_watch_f39a6d4a6800::at_2159(&mut v);
        let outcome=match result {Ok(b)=>json!(b),Err(tag)=>json!(tag)};
        observations.push(json!(["packages/experimental/webworker-runtime/src/node/builtin_modules/implemented/fs-watch.ts","at_2159",code,mode,[outcome,v.trace]]));
    }}
    files.push(json!(["packages/experimental/webworker-runtime/src/node/builtin_modules/implemented/fs-watch.ts","at_2159",samples.iter().map(ported_runtime::errno_predicates::port_fs_watch_f39a6d4a6800::io_at_2159).collect::<Vec<_>>() ]));
    for code in ["ENOENT","X"] { for mode in MODES {
        let mut v=Sample::new(mode,code);let result=ported_runtime::errno_predicates::port_fsio_54b454e37a77::at_1263(&mut v);
        let outcome=match result {Ok(b)=>json!(b),Err(tag)=>json!(tag)};
        observations.push(json!(["packages/fs/fs-local/src/fsio.ts","at_1263",code,mode,[outcome,v.trace]]));
    }}
    files.push(json!(["packages/fs/fs-local/src/fsio.ts","at_1263",samples.iter().map(ported_runtime::errno_predicates::port_fsio_54b454e37a77::io_at_1263).collect::<Vec<_>>() ]));
    for code in ["EEXIST","X"] { for mode in MODES {
        let mut v=Sample::new(mode,code);let result=ported_runtime::errno_predicates::port_fsio_54b454e37a77::at_1389(&mut v);
        let outcome=match result {Ok(b)=>json!(b),Err(tag)=>json!(tag)};
        observations.push(json!(["packages/fs/fs-local/src/fsio.ts","at_1389",code,mode,[outcome,v.trace]]));
    }}
    for code in ["ENOTDIR","X"] { for mode in MODES {
        let mut v=Sample::new(mode,code);let result=ported_runtime::errno_predicates::port_fsio_54b454e37a77::at_1844(&mut v);
        let outcome=match result {Ok(b)=>json!(b),Err(tag)=>json!(tag)};
        observations.push(json!(["packages/fs/fs-local/src/fsio.ts","at_1844",code,mode,[outcome,v.trace]]));
    }}
    for code in ["EACCES","EPERM","X"] { for mode in MODES {
        let mut v=Sample::new(mode,code);let result=ported_runtime::errno_predicates::port_fsio_54b454e37a77::at_2368(&mut v);
        let outcome=match result {Ok(b)=>json!(b),Err(tag)=>json!(tag)};
        observations.push(json!(["packages/fs/fs-local/src/fsio.ts","at_2368",code,mode,[outcome,v.trace]]));
    }}
    for code in ["EEXIST","X"] { for mode in MODES {
        let mut v=Sample::new(mode,code);let result=ported_runtime::errno_predicates::port_index_ebc448dfdb16::at_14290(&mut v);
        let outcome=match result {Ok(b)=>json!(b),Err(tag)=>json!(tag)};
        observations.push(json!(["packages/host/directory-picker-browse/src/index.ts","at_14290",code,mode,[outcome,v.trace]]));
    }}
    for code in ["ENOENT","X"] { for mode in MODES {
        let mut v=Sample::new(mode,code);let result=ported_runtime::errno_predicates::port_resolver_82b1bc605dac::at_28193(&mut v);
        let outcome=match result {Ok(b)=>json!(b),Err(tag)=>json!(tag)};
        observations.push(json!(["packages/host/open-in-app/src/resolver.ts","at_28193",code,mode,[outcome,v.trace]]));
    }}
    files.push(json!(["packages/host/open-in-app/src/resolver.ts","at_28193",samples.iter().map(ported_runtime::errno_predicates::port_resolver_82b1bc605dac::io_at_28193).collect::<Vec<_>>() ]));
    for code in ["ENOENT","X"] { for mode in MODES {
        let mut v=Sample::new(mode,code);let result=ported_runtime::errno_predicates::port_upload_index_b73d4f8b1fec::at_2091(&mut v);
        let outcome=match result {Ok(b)=>json!(b),Err(tag)=>json!(tag)};
        observations.push(json!(["packages/llm/llm-deepseek/src/upload-index.ts","at_2091",code,mode,[outcome,v.trace]]));
    }}
    files.push(json!(["packages/llm/llm-deepseek/src/upload-index.ts","at_2091",samples.iter().map(ported_runtime::errno_predicates::port_upload_index_b73d4f8b1fec::io_at_2091).collect::<Vec<_>>() ]));
    for code in ["EEXIST","X"] { for mode in MODES {
        let mut v=Sample::new(mode,code);let result=ported_runtime::errno_predicates::port_schema_2e0d759ada2f::at_1175(&mut v);
        let outcome=match result {Ok(b)=>json!(b),Err(tag)=>json!(tag)};
        observations.push(json!(["packages/session-query/session-query-sqlite/src/schema.ts","at_1175",code,mode,[outcome,v.trace]]));
    }}
    for code in ["EEXIST","X"] { for mode in MODES {
        let mut v=Sample::new(mode,code);let result=ported_runtime::errno_predicates::port_generation_bec2463c9538::at_9055(&mut v);
        let outcome=match result {Ok(b)=>json!(b),Err(tag)=>json!(tag)};
        observations.push(json!(["packages/session/session-persistence-jsonl/src/generation.ts","at_9055",code,mode,[outcome,v.trace]]));
    }}
    for code in ["ENOENT","X"] { for mode in MODES {
        let mut v=Sample::new(mode,code);let result=ported_runtime::errno_predicates::port_index_6659ca48354c::at_10061(&mut v);
        let outcome=match result {Ok(b)=>json!(b),Err(tag)=>json!(tag)};
        observations.push(json!(["packages/session/session-persistence-jsonl/src/index.ts","at_10061",code,mode,[outcome,v.trace]]));
    }}
    files.push(json!(["packages/session/session-persistence-jsonl/src/index.ts","at_10061",samples.iter().map(ported_runtime::errno_predicates::port_index_6659ca48354c::io_at_10061).collect::<Vec<_>>() ]));
    for code in ["EBUSY","X"] { for mode in MODES {
        let mut v=Sample::new(mode,code);let result=ported_runtime::errno_predicates::port_lease_45f1e6ae5877::at_4281(&mut v);
        let outcome=match result {Ok(b)=>json!(b),Err(tag)=>json!(tag)};
        observations.push(json!(["packages/session/session-persistence-jsonl/src/lease.ts","at_4281",code,mode,[outcome,v.trace]]));
    }}
    for code in ["ENOENT","X"] { for mode in MODES {
        let mut v=Sample::new(mode,code);let result=ported_runtime::errno_predicates::port_lease_45f1e6ae5877::at_5127(&mut v);
        let outcome=match result {Ok(b)=>json!(b),Err(tag)=>json!(tag)};
        observations.push(json!(["packages/session/session-persistence-jsonl/src/lease.ts","at_5127",code,mode,[outcome,v.trace]]));
    }}
    files.push(json!(["packages/session/session-persistence-jsonl/src/lease.ts","at_5127",samples.iter().map(ported_runtime::errno_predicates::port_lease_45f1e6ae5877::io_at_5127).collect::<Vec<_>>() ]));
    for code in ["ENOENT","X"] { for mode in MODES {
        let mut v=Sample::new(mode,code);let result=ported_runtime::errno_predicates::port_win32_f7e43fe7897f::at_3807(&mut v);
        let outcome=match result {Ok(b)=>json!(b),Err(tag)=>json!(tag)};
        observations.push(json!(["packages/session/session-persistence-jsonl/src/win32.ts","at_3807",code,mode,[outcome,v.trace]]));
    }}
    files.push(json!(["packages/session/session-persistence-jsonl/src/win32.ts","at_3807",samples.iter().map(ported_runtime::errno_predicates::port_win32_f7e43fe7897f::io_at_3807).collect::<Vec<_>>() ]));
    for code in ["EEXIST","X"] { for mode in MODES {
        let mut v=Sample::new(mode,code);let result=ported_runtime::errno_predicates::port_win32_f7e43fe7897f::at_3923(&mut v);
        let outcome=match result {Ok(b)=>json!(b),Err(tag)=>json!(tag)};
        observations.push(json!(["packages/session/session-persistence-jsonl/src/win32.ts","at_3923",code,mode,[outcome,v.trace]]));
    }}
    for code in ["EBUSY","X"] { for mode in MODES {
        let mut v=Sample::new(mode,code);let result=ported_runtime::errno_predicates::port_lease_92163129f675::at_4391(&mut v);
        let outcome=match result {Ok(b)=>json!(b),Err(tag)=>json!(tag)};
        observations.push(json!(["packages/session/session-persistence-sqlite/src/lease.ts","at_4391",code,mode,[outcome,v.trace]]));
    }}
    for code in ["ENOENT","X"] { for mode in MODES {
        let mut v=Sample::new(mode,code);let result=ported_runtime::errno_predicates::port_lease_92163129f675::at_5237(&mut v);
        let outcome=match result {Ok(b)=>json!(b),Err(tag)=>json!(tag)};
        observations.push(json!(["packages/session/session-persistence-sqlite/src/lease.ts","at_5237",code,mode,[outcome,v.trace]]));
    }}
    files.push(json!(["packages/session/session-persistence-sqlite/src/lease.ts","at_5237",samples.iter().map(ported_runtime::errno_predicates::port_lease_92163129f675::io_at_5237).collect::<Vec<_>>() ]));
    for code in ["EEXIST","X"] { for mode in MODES {
        let mut v=Sample::new(mode,code);let result=ported_runtime::errno_predicates::port_persistence_63f85152a0c4::at_8662(&mut v);
        let outcome=match result {Ok(b)=>json!(b),Err(tag)=>json!(tag)};
        observations.push(json!(["packages/session/session-persistence-sqlite/src/persistence.ts","at_8662",code,mode,[outcome,v.trace]]));
    }}
    for code in ["ENOENT","X"] { for mode in MODES {
        let mut v=Sample::new(mode,code);let result=ported_runtime::errno_predicates::port_sqlite_cb06efa847cb::at_7046(&mut v);
        let outcome=match result {Ok(b)=>json!(b),Err(tag)=>json!(tag)};
        observations.push(json!(["packages/session/session-persistence-sqlite/src/sqlite.ts","at_7046",code,mode,[outcome,v.trace]]));
    }}
    files.push(json!(["packages/session/session-persistence-sqlite/src/sqlite.ts","at_7046",samples.iter().map(ported_runtime::errno_predicates::port_sqlite_cb06efa847cb::io_at_7046).collect::<Vec<_>>() ]));
    for code in ["EEXIST","X"] { for mode in MODES {
        let mut v=Sample::new(mode,code);let result=ported_runtime::errno_predicates::port_sqlite_cb06efa847cb::at_22959(&mut v);
        let outcome=match result {Ok(b)=>json!(b),Err(tag)=>json!(tag)};
        observations.push(json!(["packages/session/session-persistence-sqlite/src/sqlite.ts","at_22959",code,mode,[outcome,v.trace]]));
    }}
    for code in ["ENOENT","X"] { for mode in MODES {
        let mut v=Sample::new(mode,code);let result=ported_runtime::errno_predicates::port_win32_77803cfccbf0::at_3928(&mut v);
        let outcome=match result {Ok(b)=>json!(b),Err(tag)=>json!(tag)};
        observations.push(json!(["packages/session/session-persistence-sqlite/src/win32.ts","at_3928",code,mode,[outcome,v.trace]]));
    }}
    files.push(json!(["packages/session/session-persistence-sqlite/src/win32.ts","at_3928",samples.iter().map(ported_runtime::errno_predicates::port_win32_77803cfccbf0::io_at_3928).collect::<Vec<_>>() ]));
    for code in ["EEXIST","X"] { for mode in MODES {
        let mut v=Sample::new(mode,code);let result=ported_runtime::errno_predicates::port_win32_77803cfccbf0::at_4044(&mut v);
        let outcome=match result {Ok(b)=>json!(b),Err(tag)=>json!(tag)};
        observations.push(json!(["packages/session/session-persistence-sqlite/src/win32.ts","at_4044",code,mode,[outcome,v.trace]]));
    }}
    for code in ["ENOENT","X"] { for mode in MODES {
        let mut v=Sample::new(mode,code);let result=ported_runtime::errno_predicates::port_index_2be577f46e6c::at_6791(&mut v);
        let outcome=match result {Ok(b)=>json!(b),Err(tag)=>json!(tag)};
        observations.push(json!(["packages/skill/tool-workspace-dependencies/src/index.ts","at_6791",code,mode,[outcome,v.trace]]));
    }}
    files.push(json!(["packages/skill/tool-workspace-dependencies/src/index.ts","at_6791",samples.iter().map(ported_runtime::errno_predicates::port_index_2be577f46e6c::io_at_6791).collect::<Vec<_>>() ]));
    for code in ["ENOENT","X"] { for mode in MODES {
        let mut v=Sample::new(mode,code);let result=ported_runtime::errno_predicates::port_index_2be577f46e6c::at_8171(&mut v);
        let outcome=match result {Ok(b)=>json!(b),Err(tag)=>json!(tag)};
        observations.push(json!(["packages/skill/tool-workspace-dependencies/src/index.ts","at_8171",code,mode,[outcome,v.trace]]));
    }}
    files.push(json!(["packages/skill/tool-workspace-dependencies/src/index.ts","at_8171",samples.iter().map(ported_runtime::errno_predicates::port_index_2be577f46e6c::io_at_8171).collect::<Vec<_>>() ]));
    for code in ["ENOENT","X"] { for mode in MODES {
        let mut v=Sample::new(mode,code);let result=ported_runtime::errno_predicates::port_index_2be577f46e6c::at_11018(&mut v);
        let outcome=match result {Ok(b)=>json!(b),Err(tag)=>json!(tag)};
        observations.push(json!(["packages/skill/tool-workspace-dependencies/src/index.ts","at_11018",code,mode,[outcome,v.trace]]));
    }}
    files.push(json!(["packages/skill/tool-workspace-dependencies/src/index.ts","at_11018",samples.iter().map(ported_runtime::errno_predicates::port_index_2be577f46e6c::io_at_11018).collect::<Vec<_>>() ]));
    for code in ["ENOENT","X"] { for mode in MODES {
        let mut v=Sample::new(mode,code);let result=ported_runtime::errno_predicates::port_index_2be577f46e6c::at_11565(&mut v);
        let outcome=match result {Ok(b)=>json!(b),Err(tag)=>json!(tag)};
        observations.push(json!(["packages/skill/tool-workspace-dependencies/src/index.ts","at_11565",code,mode,[outcome,v.trace]]));
    }}
    files.push(json!(["packages/skill/tool-workspace-dependencies/src/index.ts","at_11565",samples.iter().map(ported_runtime::errno_predicates::port_index_2be577f46e6c::io_at_11565).collect::<Vec<_>>() ]));
    for code in ["ENOENT","X"] { for mode in MODES {
        let mut v=Sample::new(mode,code);let result=ported_runtime::errno_predicates::port_per_record_unit_c6444bbdaa45::at_4085(&mut v);
        let outcome=match result {Ok(b)=>json!(b),Err(tag)=>json!(tag)};
        observations.push(json!(["packages/storage/storage-json/src/per-record-unit.ts","at_4085",code,mode,[outcome,v.trace]]));
    }}
    files.push(json!(["packages/storage/storage-json/src/per-record-unit.ts","at_4085",samples.iter().map(ported_runtime::errno_predicates::port_per_record_unit_c6444bbdaa45::io_at_4085).collect::<Vec<_>>() ]));
    for code in ["ENOENT","X"] { for mode in MODES {
        let mut v=Sample::new(mode,code);let result=ported_runtime::errno_predicates::port_per_record_unit_c6444bbdaa45::at_6368(&mut v);
        let outcome=match result {Ok(b)=>json!(b),Err(tag)=>json!(tag)};
        observations.push(json!(["packages/storage/storage-json/src/per-record-unit.ts","at_6368",code,mode,[outcome,v.trace]]));
    }}
    files.push(json!(["packages/storage/storage-json/src/per-record-unit.ts","at_6368",samples.iter().map(ported_runtime::errno_predicates::port_per_record_unit_c6444bbdaa45::io_at_6368).collect::<Vec<_>>() ]));
    for code in ["ENOENT","X"] { for mode in MODES {
        let mut v=Sample::new(mode,code);let result=ported_runtime::errno_predicates::port_per_record_unit_c6444bbdaa45::at_12102(&mut v);
        let outcome=match result {Ok(b)=>json!(b),Err(tag)=>json!(tag)};
        observations.push(json!(["packages/storage/storage-json/src/per-record-unit.ts","at_12102",code,mode,[outcome,v.trace]]));
    }}
    files.push(json!(["packages/storage/storage-json/src/per-record-unit.ts","at_12102",samples.iter().map(ported_runtime::errno_predicates::port_per_record_unit_c6444bbdaa45::io_at_12102).collect::<Vec<_>>() ]));
    for code in ["ENOENT","X"] { for mode in MODES {
        let mut v=Sample::new(mode,code);let result=ported_runtime::errno_predicates::port_single_unit_95f16bbf987e::at_1623(&mut v);
        let outcome=match result {Ok(b)=>json!(b),Err(tag)=>json!(tag)};
        observations.push(json!(["packages/storage/storage-json/src/single-unit.ts","at_1623",code,mode,[outcome,v.trace]]));
    }}
    files.push(json!(["packages/storage/storage-json/src/single-unit.ts","at_1623",samples.iter().map(ported_runtime::errno_predicates::port_single_unit_95f16bbf987e::io_at_1623).collect::<Vec<_>>() ]));
    for code in ["EEXIST","X"] { for mode in MODES {
        let mut v=Sample::new(mode,code);let result=ported_runtime::errno_predicates::port_schema_c45e0b99136d::at_2095(&mut v);
        let outcome=match result {Ok(b)=>json!(b),Err(tag)=>json!(tag)};
        observations.push(json!(["packages/storage/storage-sqlite/src/schema.ts","at_2095",code,mode,[outcome,v.trace]]));
    }}
    for code in ["ESRCH","X"] { for mode in MODES {
        let mut v=Sample::new(mode,code);let result=ported_runtime::errno_predicates::port_linux_scope_e37c064a0e15::at_23582(&mut v);
        let outcome=match result {Ok(b)=>json!(b),Err(tag)=>json!(tag)};
        observations.push(json!(["packages/subprocess/subprocess-local/src/linux-scope.ts","at_23582",code,mode,[outcome,v.trace]]));
    }}
    for code in ["ENOENT","X"] { for mode in MODES {
        let mut v=Sample::new(mode,code);let result=ported_runtime::errno_predicates::port_runner_protocol_d7d59f23900d::at_10624(&mut v);
        let outcome=match result {Ok(b)=>json!(b),Err(tag)=>json!(tag)};
        observations.push(json!(["packages/subprocess/subprocess-local/src/runner-protocol.ts","at_10624",code,mode,[outcome,v.trace]]));
    }}
    files.push(json!(["packages/subprocess/subprocess-local/src/runner-protocol.ts","at_10624",samples.iter().map(ported_runtime::errno_predicates::port_runner_protocol_d7d59f23900d::io_at_10624).collect::<Vec<_>>() ]));
    for code in ["ENOEXEC","X"] { for mode in MODES {
        let mut v=Sample::new(mode,code);let result=ported_runtime::errno_predicates::port_spawn_runner_fdc014c80a06::at_3990(&mut v);
        let outcome=match result {Ok(b)=>json!(b),Err(tag)=>json!(tag)};
        observations.push(json!(["packages/subprocess/subprocess-local/src/spawn-runner.ts","at_3990",code,mode,[outcome,v.trace]]));
    }}
    for code in ["ESRCH","X"] { for mode in MODES {
        let mut v=Sample::new(mode,code);let result=ported_runtime::errno_predicates::port_index_36e280f3c02e::at_5617(&mut v);
        let outcome=match result {Ok(b)=>json!(b),Err(tag)=>json!(tag)};
        observations.push(json!(["packages/util/atomic-write/src/index.ts","at_5617",code,mode,[outcome,v.trace]]));
    }}
    for code in ["ENOENT","X"] { for mode in MODES {
        let mut v=Sample::new(mode,code);let result=ported_runtime::errno_predicates::port_index_386eddf65a43::at_2465(&mut v);
        let outcome=match result {Ok(b)=>json!(b),Err(tag)=>json!(tag)};
        observations.push(json!(["packages/util/home-paths/src/index.ts","at_2465",code,mode,[outcome,v.trace]]));
    }}
    files.push(json!(["packages/util/home-paths/src/index.ts","at_2465",samples.iter().map(ported_runtime::errno_predicates::port_index_386eddf65a43::io_at_2465).collect::<Vec<_>>() ]));
    println!("{}",json!({"observations":observations,"filesystem":files}));
}
