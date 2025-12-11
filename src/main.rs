/// A Fenwick Tree (Binary Indexed Tree) for efficient prefix sums and updates.
///
/// Time Complexity:
/// - Update: O(log n)
/// - Prefix Sum: O(log n)
/// - Range Sum: O(log n)
///
/// Space Complexity: O(n)
#[derive(Debug)]
pub struct FenwickTree {
    tree: Vec<i64>,
}

impl FenwickTree {
    /// Creates a new Fenwick Tree of size `n` with all zeros.
    pub fn new(size: usize) -> Self {
        // We use size + 1 because Fenwick Trees rely on 1-based indexing internally.
        // Index 0 is a dummy node.
        Self {
            tree: vec![0; size + 1],
        }
    }

    /// Adds `delta` to the element at `index`.
    /// Note: `index` is 0-based.
    pub fn add(&mut self, index: usize, delta: i64) {
        let mut i = index + 1; // Convert to internal 1-based index
        
        while i < self.tree.len() {
            self.tree[i] += delta;
            
            // Move to the next node that covers this range.
            // Logic: Add the Least Significant Bit (LSB) to the index.
            // Example: i = 0101 (5) -> LSB is 1 -> i becomes 0110 (6)
            let lsb = i & (!i + 1); // Extract LSB
            i += lsb;
        }
    }

    /// Computes the prefix sum from index 0 up to `index` (inclusive).
    /// Note: `index` is 0-based.
    pub fn prefix_sum(&self, index: usize) -> i64 {
        let mut sum = 0;
        let mut i = index + 1; // Convert to internal 1-based index

        while i > 0 {
            sum += self.tree[i];
            
            // Move to the parent node.
            // Logic: Subtract the Least Significant Bit (LSB) from the index.
            // Example: i = 0110 (6) -> LSB is 2 -> i becomes 0100 (4)
            let lsb = i & (!i + 1);
            i -= lsb;
        }
        sum
    }

    /// Computes the sum of the range [start, end] (inclusive).
    pub fn range_sum(&self, start: usize, end: usize) -> i64 {
        if start == 0 {
            return self.prefix_sum(end);
        }
        self.prefix_sum(end) - self.prefix_sum(start - 1)
    }
}

// --- Usage Example ---
fn main() {
    let data = vec![3, 2, -1, 6, 5, 4, -3, 3];
    let n = data.len();
    
    // 1. Initialise the tree
    let mut ft = FenwickTree::new(n);

    // 2. Build the tree by adding elements one by one
    for (i, &val) in data.iter().enumerate() {
        ft.add(i, val);
    }

    println!("Original array: {:?}", data);

    // 3. Query Prefix Sums
    // Sum of first 3 elements (indices 0, 1, 2): 3 + 2 + -1 = 4
    println!("Prefix sum up to index 2: {}", ft.prefix_sum(2)); 

    // 4. Query Range Sums
    // Sum from index 3 to 5: 6 + 5 + 4 = 15
    println!("Range sum [3, 5]: {}", ft.range_sum(3, 5));

    // 5. Update Point
    println!("Adding 10 to index 3...");
    ft.add(3, 10); // index 3 changes from 6 to 16

    // New Range Sum [3, 5]: 16 + 5 + 4 = 25
    println!("New Range sum [3, 5]: {}", ft.range_sum(3, 5));
}