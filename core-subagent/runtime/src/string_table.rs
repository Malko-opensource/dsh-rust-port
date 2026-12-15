//! Fixed, privately owned TypeScript string tables after module initialization.
type Entry = (&'static [u16], Option<&'static [u16]>);

pub struct StringTable(pub &'static [Entry]);

impl StringTable {
    pub fn contains(&self, key: Option<&[u16]>) -> bool {
        key.is_some_and(|key| self.0.iter().any(|(k, _)| *k == key))
    }

    pub fn get(&self, key: Option<&[u16]>) -> Option<&'static [u16]> {
        let key = key?;
        self.0.iter().find(|(k, _)| *k == key).and_then(|(_, v)| *v)
    }
}
