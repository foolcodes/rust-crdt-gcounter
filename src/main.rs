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

fn deliver_schedule(schedule: Vec<(Op, Vec<usize>)>, replicas: &mut Vec<Replica>) {
    for (op, replica) in schedule {
        for &replica_idx in &replica {
            let op_code = op.clone();
            replicas[replica_idx].broadcast_receive(&op_code);
        }
    }
}

fn main() {
    let mut replicas = vec![Replica::new("A"),Replica::new("B"),Replica::new("C")];

    // simulating local increment for testing
    let op_a1 = {
        let op = replicas[0].local_increment();
        op
    };
    let op_a2 = {
        let op = replicas[0].local_increment();
        op
    };

    // B: 1 increment
    let op_b1 = {
        let op = replicas[1].local_increment();
        op
    };

    // C: 3 increments
    let op_c1 = {
        let op = replicas[2].local_increment();
        op
    };
    let op_c2 = {
        let op = replicas[2].local_increment();
        op
    };
    let op_c3 = {
        let op = replicas[2].local_increment();
        op
    };

    println!("--- After local ops (before network deliver) ---");
    replicas.iter().for_each(|r| r.debug_print());

     // Indices: 0 -> A, 1 -> B, 2 -> C

    let schedule = vec![
        (op_a1.clone(), vec![1]),
        (op_a1.clone(), vec![1]), // sending duplicate op to test
        (op_a1.clone(), vec![2]),

        (op_c1.clone(), vec![0]),
        (op_c2.clone(), vec![0, 1]),
        (op_c3.clone(), vec![0, 1]),

        (op_b1.clone(), vec![0]),
        (op_b1.clone(), vec![2]),
        (op_b1.clone(), vec![2]), // duplicate at C

        (op_a2.clone(), vec![2]),

        (op_c1.clone(), vec![1]), // late arrival of c1 to B
        (op_a2.clone(), vec![1]), // late arrival to B
    ];

    // Deliver according to schedule
    deliver_schedule(schedule, &mut replicas);

    println!("\n--- After network deliveries ---");
    replicas.iter().for_each(|r| r.debug_print());

    // Check convergence (all values should be equal to 6)
    let vals: Vec<u64> = replicas.iter().map(|r| r.value()).collect();
    assert!(vals.iter().all(|v| *v == vals[0]));
    println!("\nAll replicas converged to {}", vals[0]);
}