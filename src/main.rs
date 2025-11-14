use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone)]
struct Op {
    replica: String,
    seq: u64,
}
struct Replica {
    id: String,
    counts: HashMap<String, u64>,          
    seen_ops: HashSet<(String, u64)>,      
    seq: u64,                             
}
fn main() {
    println!("HELLO");
}