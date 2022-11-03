use std::collections::HashMap;
use std::hash::Hash;

#[derive(Debug, Clone, Default)]
pub struct BiHashMap<K, V> {
    map: HashMap<K, V>,
    rev: HashMap<V, K>,
}

impl<K, V> BiHashMap<K, V>
where
    K: Eq + Hash + Clone,
    V: Eq + Hash + Clone,
{
    pub fn new() -> Self {
        BiHashMap {
            map: HashMap::new(),
            rev: HashMap::new(),
        }
    }

    pub fn insert(&mut self, key: K, value: V) {
        self.map.insert(key.clone(), value.clone());
        self.rev.insert(value, key);
    }

    pub fn get(&self, key: &K) -> Option<&V> {
        self.map.get(key)
    }

    pub fn get_rev(&self, key: &V) -> Option<&K> {
        self.rev.get(key)
    }

    pub fn contains_key(&self, key: &K) -> bool {
        self.map.contains_key(key)
    }

    pub fn contains_key_rev(&self, key: &V) -> bool {
        self.rev.contains_key(key)
    }

    pub fn len(&self) -> usize {
        self.map.len()
    }

    pub fn is_empty(&self) -> bool {
        self.map.is_empty()
    }

    pub fn reverse(&self) -> BiHashMap<V, K> {
        let mut rev = BiHashMap::new();
        for (k, v) in self.map.iter() {
            rev.insert(v.clone(), k.clone());
        }
        rev
    }
}
