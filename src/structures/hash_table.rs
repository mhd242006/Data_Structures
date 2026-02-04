use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

#[derive(Debug, Clone)]
pub struct HashTable<K: Clone, V: Clone> {
    buckets: Vec<Vec<(K, V)>>,
    size: usize,
    length: usize,
}

const MAX_LOAD_FACTOR: f64 = 1.0;

impl<K: Eq + Hash + Clone, V: Clone> HashTable<K, V> {
    pub fn new(size: usize) -> Self {
        if size == 0 {
            println!("Warning: Initial size of hash table is 0. Setting to 1.");
            println!("Consider using a larger initial size for better performance.");
            return HashTable {
                buckets: vec![Vec::new(); 1],
                size: 1,
                length: 0,
            };
        }

        HashTable {
            buckets: vec![Vec::new(); size],
            size,
            length: 0,
        }
    }

    fn hash_index(&self, key: &K) -> usize {
        let mut hasher = DefaultHasher::new();
        key.hash(&mut hasher);
        (hasher.finish() as usize) % self.size
    }

    pub fn insert(&mut self, key: K, value: V) -> Option<V> {
        let index = self.hash_index(&key);

        for (existing_key, existing_value) in &mut self.buckets[index] {
            if existing_key == &key {
                // بدون clone: مقدار قبلی رو جایگزین می‌کنیم و قبلی رو برمی‌گردونیم
                let old_value = std::mem::replace(existing_value, value);
                return Some(old_value);
            }
        }

        self.buckets[index].push((key, value));
        self.length += 1;
        self.maybe_resize();
        None
    }

    pub fn get(&self, key: &K) -> Option<&V> {
        let index = self.hash_index(key);
        self.buckets[index]
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v)
    }

    pub fn remove(&mut self, key: &K) -> Option<V> {
        let index = self.hash_index(key);
        let bucket = &mut self.buckets[index];

        if let Some(pos) = bucket.iter().position(|(k, _)| k == key) {
            let (_, v) = bucket.remove(pos);
            self.length -= 1;
            return Some(v);
        }
        None
    }

    pub fn len(&self) -> usize {
        self.length
    }

    pub fn is_empty(&self) -> bool {
        self.length == 0
    }

    pub fn load_factor(&self) -> f64 {
        self.length as f64 / self.size as f64
    }

    pub fn maybe_resize(&mut self) {
        if self.load_factor() <= MAX_LOAD_FACTOR {
            return;
        }

        let new_size = self.size * 2;
        let mut new_buckets: Vec<Vec<(K, V)>> = vec![Vec::new(); new_size];

        // buckets رو move می‌کنیم تا clone نخواهیم
        let old_buckets = std::mem::take(&mut self.buckets);

        for bucket in old_buckets {
            for (k, v) in bucket {
                let mut hasher = DefaultHasher::new();
                k.hash(&mut hasher);
                let new_index = (hasher.finish() as usize) % new_size;
                new_buckets[new_index].push((k, v));
            }
        }

        self.buckets = new_buckets;
        self.size = new_size;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_hash_table_normal() {
        let ht: HashTable<String, String> = HashTable::new(10);
        assert_eq!(ht.size, 10);
        assert_eq!(ht.len(), 0);
        assert!(ht.is_empty());
    }

    #[test]
    fn test_new_hash_table_zero_size() {
        let ht: HashTable<String, String> = HashTable::new(0);
        assert_eq!(ht.size, 1);
        assert_eq!(ht.len(), 0);
        assert!(ht.is_empty());
    }

    #[test]
    fn test_insert_and_overwrite() {
        let mut ht: HashTable<String, String> = HashTable::new(2);
        assert_eq!(ht.insert("key1".to_string(), "value1".to_string()), None);
        assert_eq!(ht.insert("key2".to_string(), "value2".to_string()), None);
        assert_eq!(ht.len(), 2);

        assert_eq!(
            ht.insert("key1".to_string(), "value3".to_string()),
            Some("value1".to_string())
        );
        assert_eq!(ht.len(), 2);

        let k = "key1".to_string();
        assert_eq!(ht.get(&k).map(|s| s.as_str()), Some("value3"));
    }

    #[test]
    fn test_get_and_remove() {
        let mut ht: HashTable<String, String> = HashTable::new(2);
        ht.insert("key1".to_string(), "value1".to_string());
        ht.insert("key2".to_string(), "value2".to_string());

        let k1 = "key1".to_string();
        let k2 = "key2".to_string();
        let k3 = "key3".to_string();

        assert_eq!(ht.get(&k1).map(|s| s.as_str()), Some("value1"));
        assert_eq!(ht.get(&k2).map(|s| s.as_str()), Some("value2"));
        assert_eq!(ht.get(&k3), None);

        assert_eq!(ht.remove(&k1), Some("value1".to_string()));
        assert_eq!(ht.len(), 1);
        assert_eq!(ht.remove(&k3), None);
    }

    #[test]
    fn test_maybe_resize() {
        let mut ht: HashTable<String, String> = HashTable::new(2);
        ht.insert("key1".to_string(), "value1".to_string());
        ht.insert("key2".to_string(), "value2".to_string());
        ht.insert("key3".to_string(), "value3".to_string());

        assert_eq!(ht.size, 4);
        assert_eq!(ht.len(), 3);

        let k1 = "key1".to_string();
        let k2 = "key2".to_string();
        let k3 = "key3".to_string();

        assert_eq!(ht.get(&k1).map(|s| s.as_str()), Some("value1"));
        assert_eq!(ht.get(&k2).map(|s| s.as_str()), Some("value2"));
        assert_eq!(ht.get(&k3).map(|s| s.as_str()), Some("value3"));
    }

    #[test]
    fn test_load_factor() {
        let mut ht: HashTable<String, String> = HashTable::new(4);
        ht.insert("key1".to_string(), "value1".to_string());
        ht.insert("key2".to_string(), "value2".to_string());
        assert_eq!(ht.load_factor(), 0.5);
    }
}
