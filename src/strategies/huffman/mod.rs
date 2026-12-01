pub mod compression;
pub mod decompression;

const MAGIC_NUMBER_SIZE: usize = 3;
const MAGIC_NUMBER: [u8; MAGIC_NUMBER_SIZE + 1] = *b"MANU";
const VERSION: u8 = 0x01;
const HEADER_LENGTH: usize = 29;
const HEADER_LENGTH_U64: u64 = 29;

const TREE_START_OFFSET: usize = 5;
const VALID_BITS_START_OFFSET: usize = 13;
const ORIGINAL_SIZE_START_OFFSET: usize = 21;
enum NodeKind {
    Leaf(char),
    Internal(Box<Node>, Box<Node>),
}

struct Node {
    kind: NodeKind,
    frequency: usize,
}

impl PartialEq for Node {
    fn eq(&self, other: &Self) -> bool {
        self.frequency == other.frequency
    }
}
impl Eq for Node { }

impl PartialOrd for Node {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}
impl Ord for Node { 
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.frequency.cmp(&other.frequency).reverse()
    }
}
