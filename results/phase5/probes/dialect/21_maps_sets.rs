use std::collections::{BTreeMap, HashMap, HashSet};
fn main() {
    let mut hash = HashMap::new();
    hash.insert("a", 2u32);
    hash.insert("b", 3u32);
    let mut tree = BTreeMap::new();
    tree.insert(2u32, "b");
    tree.insert(1u32, "a");
    let mut set = HashSet::new();
    set.insert(4u32);
    set.insert(4u32);
    let tree_keys: Vec<u32> = tree.keys().copied().collect();
    println!("{} {} {} {:?}", hash["a"] + hash["b"], set.len(), tree_keys[0], tree_keys);
}
