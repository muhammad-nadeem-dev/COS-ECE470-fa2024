use serde::{Serialize, Deserialize};
use crate::types::hash::{H256, Hashable};
use crate::types::merkle::MerkleTree;
use crate::types::transaction::SignedTransaction;
use rand::Rng;
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Header {
    pub parent: H256,
    pub nonce: u32,
    pub difficulty: H256,
    pub timestamp: u128,
    pub merkle_root: H256,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Content {
    pub data: Vec<SignedTransaction>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Block {
    pub header: Header,
    pub content: Content,
}

// SignedTransaction ka hash: bytes mein badlo, phir SHA256
impl Hashable for SignedTransaction {
    fn hash(&self) -> H256 {
        let bytes = bincode::serialize(self).unwrap();
        ring::digest::digest(&ring::digest::SHA256, &bytes).into()
    }
}

// Header ka hash
impl Hashable for Header {
    fn hash(&self) -> H256 {
        let bytes = bincode::serialize(self).unwrap();
        ring::digest::digest(&ring::digest::SHA256, &bytes).into()
    }
}

// Block ka hash = sirf Header ka hash
impl Hashable for Block {
    fn hash(&self) -> H256 {
        self.header.hash()
    }
}

impl Block {
    pub fn get_parent(&self) -> H256 {
        self.header.parent
    }

    pub fn get_difficulty(&self) -> H256 {
        self.header.difficulty
    }
}

#[cfg(any(test, test_utilities))]
pub fn generate_random_block(parent: &H256) -> Block {
    let mut rng = rand::thread_rng();
    let data: Vec<SignedTransaction> = Vec::new();
    let merkle_root = MerkleTree::new(&data).root();
    let difficulty: H256 = [0xffu8; 32].into();
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_millis();
    Block {
        header: Header {
            parent: *parent,
            nonce: rng.gen(),
            difficulty,
            timestamp,
            merkle_root,
        },
        content: Content { data },
    }
}