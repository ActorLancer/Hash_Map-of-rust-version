// RandomState 的主要目的是为哈希表提供安全性，防止恶意攻击者通过构造
// 特定的键来出发大量哈希碰撞，从而导致性能下降（成为哈希碰撞工具或者
// HashDoS 攻击）。
//
// 1. 随机化种子
// 每次创建 RandomState 实例时，它都会使用随机种子，这意味着相同的数
// 据在不同的程序运行中会产生不同的哈希之。
//
// 2. HashMap 的默认哈希器
// HashMap 和 HashSet 默认使用 RandomState 作为它们的哈希状态构建
// 器。

use std::collections::HashMap;
use std::hash::{BuildHasher, Hash, Hasher, RandomState};

fn main() {
    println!("=== RandomState 示例 ===\n");

    // 1. 基本用法：创建带有 RandomState 的 HashMap
    demonstrate_basic_usage();

    // 2. 展示随机化特性
    demonstrate_randomization();

    // 3. 手动使用 RandomState 创建 Hasher
    demonstrate_manual_hashing();

    // 4. 比较不同 RandomState 实例
    compare_random_states();
}

fn demonstrate_basic_usage() {
    println!("1. 基本用法：");

    // HashMap 默认使用 RandomState
    let mut map1: HashMap<String, i32> = HashMap::new();
    map1.insert("hello".into(), 1);
    map1.insert("world".into(), 2);

    // 显式指定 RandomState
    let random_state = RandomState::new();
    let mut map2: HashMap<String, i32, RandomState> = HashMap::with_hasher(random_state);
    map2.insert("rust".into(), 3);
    map2.insert("programming".into(), 4);

    println!("  Map1: {:?}", map1);
    println!("  Map2: {:?}", map2);
    println!();
}

fn demonstrate_randomization() {
    println!("2. 随机化特性：");

    let key = "test_key";

    // 创建多个 RandomState 实例并计算相同键的哈希值
    for i in 1..=3 {
        let random_state = RandomState::new();
        let hash_value = calculate_hash(&random_state, &key);
        println!("  RandomState {} 对 `{}` 的哈希值：{}", i, key, hash_value);
        println!();
    }
}

fn demonstrate_manual_hashing() {
    println!("3. 手动使用 RadomState 创建 Hasher：");

    let random_state = RandomState::new();
    let mut hasher = random_state.build_hasher();

    // 手动哈希一些数据
    "Hello, Rust".hash(&mut hasher);
    let hash_result = hasher.finish();

    println!("  ‘Hello,Rust!' 的哈希值是: {}", hash_result);
    println!();
}

fn compare_random_states() {
    println!("4. 比较不同 RadomState 实例：");

    let data = ["apple", "banana", "cherry", "date"];

    let state1 = RandomState::new();
    let state2 = RandomState::new();

    println!("  使用 RandomState 1:");
    for item in &data {
        let hash = calculate_hash(&state1, item);
        println!("      '{}' -> {}", item, hash);
    }

    println!("  使用 RandomState 2:");
    for item in &data {
        let hash = calculate_hash(&state2, item);
        println!("      '{}' -> {}", item, hash);
    }
}



// 辅助函数：计算字符串的哈希值
// Hash: trait，可哈希类型。实现 Hash 的类型可以使用 Hasher 实例进行哈希运算。
// 如果所有字段都实现了 Hash 接口，则可以使用 #[derive(Hash)] 派生 Hash 接口；
// 生成的哈希值将是每个字段调用 [hash] 接口的组合。
fn calculate_hash<T: Hash>(build_hasher: &impl BuildHasher, t: &T) -> u64 {
    // 生成一个新的哈希器；在同一个实例上每次调用build_hasher 都应该生成相同的哈希器
    let mut hasher = build_hasher.build_hasher();
    t.hash(&mut hasher);
    // 返回迄今为止已写入的哈希值；后续的写入操作将从当前值继续进行
    hasher.finish()
}
