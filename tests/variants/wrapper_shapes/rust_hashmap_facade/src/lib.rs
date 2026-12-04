use std::collections::HashMap;

pub struct Registry {
    inner: HashMap<String, u32>,
}

impl Registry {
    pub fn get(&self, key: &str) -> Option<&u32> { self.inner.get(key) }
    pub fn insert(&mut self, key: String, value: u32) -> Option<u32> { self.inner.insert(key, value) }
    pub fn len(&self) -> usize { self.inner.len() }
    pub fn is_empty(&self) -> bool { self.inner.is_empty() }
}
