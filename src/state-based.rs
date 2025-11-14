use std::collections::HashMap;

#[derive(Debug, Clone)]
struct GCounter {
    counts: HashMap<String, u64>,
}


impl GCounter {
    fn new(replica_id: &str) -> Self {
        let mut map = HashMap::new();
        map.insert(replica_id.to_string(), 0);
        Self {counts: map}
    }
    fn increment(&mut self, replica: &str) {
        let counter = self.counts.entry(replica.to_string()).or_insert(0);
        *counter += 1;
    }

    fn merge(&mut self, other_replica: &GCounter) {
        for (replica, &v) in other_replica.counts.iter() {
            let entry = self.counts.entry(replica.clone()).or_insert(0);
            *entry = (*entry).max(v);
        }
    }

     fn debug_print(&self, name: &str) {
        println!("{}: {:?}  total={}", name, self.counts, self.value());
    }

    fn value(&self) -> u64 {
        self.counts.values().sum()
    }
}
fn main() {
    let mut a = GCounter::new("A");
    let mut b = GCounter::new("B");
    let mut c = GCounter::new("C");

    a.increment("A"); 
    a.increment("A");

    b.increment("B"); 

    c.increment("C");
    c.increment("C");
    c.increment("C");

    println!("--- Before any merges ---");
    a.debug_print("Replica A");
    b.debug_print("Replica B");
    c.debug_print("Replica C");

    b.merge(&a);

    b.merge(&c);

    a.merge(&b);

    a.merge(&c);

    c.merge(&b);

    println!("\n--- After merges ---");
    a.debug_print("Replica A");
    b.debug_print("Replica B");
    c.debug_print("Replica C");

    assert_eq!(a.value(), b.value());
    assert_eq!(b.value(), c.value());
    println!("\nAll replicas converged to {}", a.value());

}
