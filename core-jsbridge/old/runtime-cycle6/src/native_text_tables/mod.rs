pub mod support;
pub mod port_locales_c172a6331729;
pub mod port_locales_27eb2230124d;
pub mod port_locales_05573c86fc16;
/// One cache per source-module realm. Separate realms receive separate table objects.
#[derive(Default)]
pub struct Modules {
    port_locales_c172a6331729: std::cell::OnceCell<port_locales_c172a6331729::Module>,
    port_locales_27eb2230124d: std::cell::OnceCell<port_locales_27eb2230124d::Module>,
    port_locales_05573c86fc16: std::cell::OnceCell<port_locales_05573c86fc16::Module>,
}
impl Modules {
    pub fn port_locales_c172a6331729(&self) -> &port_locales_c172a6331729::Module { self.port_locales_c172a6331729.get_or_init(Default::default) }
    pub fn port_locales_27eb2230124d(&self) -> &port_locales_27eb2230124d::Module { self.port_locales_27eb2230124d.get_or_init(Default::default) }
    pub fn port_locales_05573c86fc16(&self) -> &port_locales_05573c86fc16::Module { self.port_locales_05573c86fc16.get_or_init(Default::default) }
}
