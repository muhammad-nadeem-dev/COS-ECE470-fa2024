use crate::types::block::{Block, Header, Content};
use crate::types::hash::{H256, Hashable};
use crate::types::merkle::MerkleTree;
use crate::types::transaction::SignedTransaction;
use std::collections::HashMap;

pub struct Blockchain {
    blocks: HashMap<H256, Block>,
    heights: HashMap<H256, u64>,
    tip: H256,
}

impl Blockchain {
        /// Tip block ki difficulty
    pub fn tip_difficulty(&self) -> H256 {
        self.blocks[&self.tip].get_difficulty()
    }
    /// Create a new blockchain, only containing the genesis block
    pub fn new() -> Self {
        let data: Vec<SignedTransaction> = Vec::new();
        let genesis = Block {
            header: Header {
                parent: [0u8; 32].into(),
                nonce: 0,
                difficulty: [0xffu8; 32].into(),
                timestamp: 0,
                merkle_root: MerkleTree::new(&data).root(),
            },
            content: Content { data },
        };
        let genesis_hash = genesis.hash();
        let mut blocks = HashMap::new();
        let mut heights = HashMap::new();
        blocks.insert(genesis_hash, genesis);
        heights.insert(genesis_hash, 0u64);
        Self { blocks, heights, tip: genesis_hash }
    }

    /// Insert a block into blockchain
    pub fn insert(&mut self, block: &Block) {
        let parent = block.get_parent();
        let parent_height = match self.heights.get(&parent) {
            Some(h) => *h,
            None => return,
        };
        let hash = block.hash();
        let height = parent_height + 1;
        self.blocks.insert(hash, block.clone());
        self.heights.insert(hash, height);
        // tip tabhi badlo jab nayi chain strictly lambi ho
        if height > self.heights[&self.tip] {
            self.tip = hash;
        }
    }

    /// Get the last block's hash of the longest chain
    pub fn tip(&self) -> H256 {
        self.tip
    }

    /// Get all blocks' hashes of the longest chain, ordered from genesis to the tip
    pub fn all_blocks_in_longest_chain(&self) -> Vec<H256> {
        let mut chain = Vec::new();
        let mut current = self.tip;
        loop {
            chain.push(current);
            if self.heights[&current] == 0 {
                break;
            }
            current = self.blocks[&current].get_parent();
        }
        chain.reverse();
        chain
    }
    
    pub fn contains(&self, h: &H256) -> bool {
        self.blocks.contains_key(h)
    }

    pub fn get_block(&self, h: &H256) -> Option<Block> {
        self.blocks.get(h).cloned()
    }
}
// DO NOT CHANGE THIS COMMENT, IT IS FOR AUTOGRADER. BEFORE TEST

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::block::generate_random_block;
    use crate::types::hash::Hashable;

    #[test]
    fn insert_one() {
        let mut blockchain = Blockchain::new();
        let genesis_hash = blockchain.tip();
        let block = generate_random_block(&genesis_hash);
        blockchain.insert(&block);
        assert_eq!(blockchain.tip(), block.hash());

    }
}
// DO NOT CHANGE THIS COMMENT, IT IS FOR AUTOGRADER. AFTER TEST