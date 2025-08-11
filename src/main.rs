use std::fmt::Debug;
use std::hash::{BuildHasher, Hash, Hasher, RandomState};
use std::borrow::Borrow;

pub struct Map<K, V, S = RandomState> {
    build_hasher: S,
    buckets: Vec<Vec<(K,V)>>,
    len: usize,
}

impl<K, V, S> Debug for Map<K, V, S>
where
    K: Debug,
    V: Debug,
{
    // f: &mut std::fmt::Formatter<'_>: 格式化器，用于控制输出格式
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // 创建调试映射构建器
        // f.debug_map(): 创建一个用于格式化映射（键值对集合）的构建器
        // 产生类似 `{key1: value1, key2: value2, ...}` 的输出格式
        let mut d = f.debug_map();
        // flat_map(|b| b.iter())：对每个桶b,调用 b.iter() 获取桶内元素的迭代器
        // flat_map 将所有桶的迭代器 “拍平” 成一个单一的迭代器，结果为: Iterator<Item = &(K, V)>
        for pair in self.buckets.iter().flat_map(|b| b.iter()) {
            // d.entry 将键值对添加到调试输出中
            d.entry(&pair.0, &pair.1);
        }

        // 完成调试映射的构建
        d.finish()
    }
}

impl<K, V, S> Map<K, V, S> {
    /// Creates a new [`Map`] with the given [`Hasher`] builder.
    pub fn with_hasher(build_hasher: S) -> Self {
        Self {
            build_hasher,
            buckets: Vec::new(),
            len: 0,
        }
    }
}

// Note: This is only implemented for Map<K, V, RandomState>!
impl<K, V> Map<K, V> {
    /// Creates a new [`Map`] with the default [`BuilderHasher`].
    pub fn new() -> Self {
        Self::with_hasher(Default::default())
    }
}

// From now on, assume all method definitions to be within this impl block.
impl<K, V, S> Map<K, V, S>
where
    K: Hash + Eq,   // 可哈希，可比较相等
    S: BuildHasher, // 哈希器构建器的类型，必须实现 BuildHasher trait
{
    // Could be any number but 8 seems like a good compromise.
    const BUCKET_SIZE: usize = 8;

    ///  Given a key, returns the index of the bucket it belongs to.
    fn bucket_for<Q>(&self, key: &Q) -> usize
    where
        // 如果 Map 存储 String 类型的键，可以用 &str 来查找
        // 如果 Map 存储 Vec<u8> 类型的键，可以用 &[u8] 来查找
        K: Borrow<Q>,   // 存储的键类型 K 必须能够借用为查找键类型 Q
        Q: Hash + ?Sized,   // 查找键类型必须可哈希，可以是动态大小类型
    {
        // 获取哈希器构建器，调用构建器的方法创建一个新的哈希实例，创建可变的哈希器变量
        let mut hasher = self.build_hasher.build_hasher();
        // key 为要哈希的键，调用键的 hash 方法，将键的内容喂给哈希器
        key.hash(&mut hasher);

        // 返回最终的哈希值，将结果进行取模运算，确保结果在有效的桶索引范围内
        (hasher.finish() as usize) % self.buckets.len()
    }

    /// Grows the map by doubling it's capacity.
    fn grow(&mut self) {
        let old_bucket_count = self.buckets.len();
        let new_bucket_count = (old_bucket_count * 2).max(4);
        self.buckets.resize_with(new_bucket_count, Vec::new);

        // Rehash and move pairs around.
        for check_bucket in 0..old_bucket_count {
            let mut index = 0;
            while index < self.buckets[check_bucket].len() {
                let correct_bucket = self.bucket_for(&self.buckets[check_bucket][index].0);
                if correct_bucket != check_bucket {
                    let pair = self.buckets[check_bucket].swap_remove(index);
                    self.buckets[correct_bucket].push(pair);
                } else {
                    index += 1;
                }
            }
        }
    }

    /// Inserts a key-value pair into the map, returning the old value if
    /// the key was already present.
    pub fn insert(&mut self, key: K, value: V) -> Option<V> {
        // Special case for when the map is empty (no buckets)
        if self.buckets.is_empty() {
            self.grow();

            let bucket = self.bucket_for(&key);
            self.buckets[bucket].push((key, value));
            self.len += 1;

            return None;
        }

        let bucket = self.bucket_for(&key);
        let pair = self.buckets[bucket].iter_mut().find(|(k, _)| *k == key);
        match pair {
            Some((_, v)) => Some(std::mem::replace(v, value)),
            None => {
                self.buckets[bucket].push((key, value));
                self.len += 1;

                // Check if we have more than BUCKET_SIZE elements per bucket
                // (on average) and then grow if that's the case.
                // 平均每个桶的元素数量 > BUCKET_SIZE
                if Self::BUCKET_SIZE * self.buckets.len() < self.len {
                    self.grow();
                }

                None
            }
        }
    }

    /// Returns the value associated with the given key.
    pub fn get<Q>(&self, key: &Q) -> Option<&V>
    where
        K: Borrow<Q>,
        Q: Hash + Eq + ?Sized,
    {
        let bucket = self.bucket_for(key);
        self.buckets[bucket]
            .iter()
            .find_map(|pair| (key == pair.0.borrow()).then_some((&pair.1)))
    }
}

fn main() {
    demonstrate_bucket_for();

    let mut map = Map::new();
    map.insert("pi", 31415);
    map.insert("answer", 42);
    map.insert("nine", 4);
    dbg!(map);
}

fn demonstrate_bucket_for() {
    // 创建一个 Map 实例
    let mut map: Map<String, u32> = Map::new();

    // 手动初始化一些桶来演示
    map.buckets = vec![
        Vec::new(),     // 桶 0
        Vec::new(),     // 桶 1
        Vec::new(),     // 桶 2
        Vec::new(),     // 桶 3
        Vec::new(),     // 桶 4
    ];

    // 测试不同的键会被分配到哪个桶中
    let keys = ["hello", "world", "rust","programming"];

    println!("演示 bucket_for 方法：");
    for key in keys {
        let bucket_index = map.bucket_for(key);
        println!("键 `{}` 被分配到桶 {}", key, bucket_index);
    }

    // 演示相同的键总是分配相同的桶
    println!("\n 相同键的一致性测试：");
    let test_key = "consistent";
    for i in 1..=3 {
        let bucket_index = map.bucket_for(test_key);
        println!("第 {} 次查询 `{}` -> 桶 {}", i, bucket_index, bucket_index);
    }
}

#[test]
fn map_test() {
    let mut map = Map::new();
    map.insert("pi", 31415);
    map.insert("answer", 42);
    map.insert("nine", 4);

    assert!(matches!(map.get("pi"), Some(31415)));
    assert!(matches!(map.get("answer"), Some(42)));
    assert!(matches!(map.get("nine"), Some(4)));

    assert!(!matches!(map.get("pi"), Some(1)));
    assert!(!matches!(map.get("answer"), None));
    assert!(!matches!(map.get("nine"), Some(31415)));

    assert!(map.get("foo").is_none());
    assert!(map.get("bar").is_none());
    assert!(map.get("baz").is_none());

    dbg!(&map);
}
