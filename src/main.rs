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

impl Replica {
    fn new(id: &str) -> Self {
        let mut map = HashMap::new();
        let set = HashSet::new();
        map.insert(id.to_string(), 0);
        Self {id: id.to_string(), counts: map, seen_ops: set, seq: 0}
    }

    fn local_increment(&mut self) -> Op {
        self.seq += 1;
        let op = Op {
            replica : self.id.clone(),
            seq: self.seq
        };

        let entry = self.counts.entry(self.id.clone()).or_insert(0);
        *entry += 1;
        self.seen_ops.insert((op.replica.clone(), op.seq));
        op
    }

    fn broadcast_receive(&mut self, op: &Op) {
        let key = (op.replica.clone(), op.seq);
        if self.seen_ops.contains(&key) {
            return;
        }
        self.seen_ops.insert(key);
        
        let entry = self.counts.entry(op.replica.clone()).or_insert(0);
        *entry += 1;
        return;
    }
     fn value(&self) -> u64 {
        self.counts.values().copied().sum()
    }

     fn debug_print(&self) {
        println!("Replica {} -> counts={:?} total={}", self.id, self.counts, self.value());
    }
}
fn main() {
    println!("HELLO");
}