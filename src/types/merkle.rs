use super::hash::{Hashable, H256};
use ring::digest::{Context, SHA256};

/// Do hashes ko jod kar unka naya hash banata hai (left pehle, right baad mein)
fn hash_pair(left: &H256, right: &H256) -> H256 {
    let mut ctx = Context::new(&SHA256);
    ctx.update(left.as_ref());
    ctx.update(right.as_ref());
    let d = ctx.finish();
    let mut buf = [0u8; 32];
    buf.copy_from_slice(d.as_ref());
    buf.into()
}

/// A Merkle tree.
#[derive(Debug, Default)]
pub struct MerkleTree {
    levels: Vec<Vec<H256>>,
    leaf_count: usize,
}

impl MerkleTree {
    pub fn new<T>(data: &[T]) -> Self where T: Hashable, {
        if data.is_empty() {
            return MerkleTree { levels: vec![], leaf_count: 0 };
        }
        let mut level: Vec<H256> = data.iter().map(|d| d.hash()).collect();
        let mut levels: Vec<Vec<H256>> = Vec::new();
        loop {
            // taaq taadad ho to aakhri node dobara jod do
            if level.len() > 1 && level.len() % 2 == 1 {
                let last = level.last().unwrap().clone();
                level.push(last);
            }
            levels.push(level.clone());
            if level.len() == 1 {
                break;
            }
            level = level
                .chunks(2)
                .map(|pair| hash_pair(&pair[0], &pair[1]))
                .collect();
        }
        MerkleTree { levels, leaf_count: data.len() }
    }

    pub fn root(&self) -> H256 {
        match self.levels.last() {
            Some(l) => l[0].clone(),
            None => H256::default(),
        }
    }

    /// Returns the Merkle Proof of data at index i
    pub fn proof(&self, index: usize) -> Vec<H256> {
        if index >= self.leaf_count {
            return vec![];
        }
        let mut proof = Vec::new();
        let mut idx = index;
        for level in &self.levels[..self.levels.len() - 1] {
            proof.push(level[idx ^ 1].clone());
            idx /= 2;
        }
        proof
    }
}

/// Verify that the datum hash with a vector of proofs will produce the Merkle root. Also need the
/// index of datum and `leaf_size`, the total number of leaves.
pub fn verify(root: &H256, datum: &H256, proof: &[H256], index: usize, leaf_size: usize) -> bool {
    if leaf_size == 0 || index >= leaf_size {
        return false;
    }
    // tree kitne levels ka banta hai
    let mut n = leaf_size;
    let mut depth = 0;
    while n > 1 {
        n = (n + 1) / 2;
        depth += 1;
    }
    if proof.len() != depth {
        return false;
    }
    let mut h = datum.clone();
    let mut idx = index;
    for sibling in proof {
        h = if idx % 2 == 0 {
            hash_pair(&h, sibling)
        } else {
            hash_pair(sibling, &h)
        };
        idx /= 2;
    }
    h == *root
}
// DO NOT CHANGE THIS COMMENT, IT IS FOR AUTOGRADER. BEFORE TEST

#[cfg(test)]
mod tests {
    use crate::types::hash::H256;
    use super::*;

    macro_rules! gen_merkle_tree_data {
        () => {{
            vec![
                (hex!("0a0b0c0d0e0f0e0d0a0b0c0d0e0f0e0d0a0b0c0d0e0f0e0d0a0b0c0d0e0f0e0d")).into(),
                (hex!("0101010101010101010101010101010101010101010101010101010101010202")).into(),
            ]
        }};
    }

    #[test]
    fn merkle_root() {
        let input_data: Vec<H256> = gen_merkle_tree_data!();
        let merkle_tree = MerkleTree::new(&input_data);
        let root = merkle_tree.root();
        assert_eq!(
            root,
            (hex!("6b787718210e0b3b608814e04e61fde06d0df794319a12162f287412df3ec920")).into()
        );
        // "b69566be6e1720872f73651d1851a0eae0060a132cf0f64a0ffaea248de6cba0" is the hash of
        // "0a0b0c0d0e0f0e0d0a0b0c0d0e0f0e0d0a0b0c0d0e0f0e0d0a0b0c0d0e0f0e0d"
        // "965b093a75a75895a351786dd7a188515173f6928a8af8c9baa4dcff268a4f0f" is the hash of
        // "0101010101010101010101010101010101010101010101010101010101010202"
        // "6b787718210e0b3b608814e04e61fde06d0df794319a12162f287412df3ec920" is the hash of
        // the concatenation of these two hashes "b69..." and "965..."
        // notice that the order of these two matters
    }

    #[test]
    fn merkle_proof() {
        let input_data: Vec<H256> = gen_merkle_tree_data!();
        let merkle_tree = MerkleTree::new(&input_data);
        let proof = merkle_tree.proof(0);
        assert_eq!(proof,
                   vec![hex!("965b093a75a75895a351786dd7a188515173f6928a8af8c9baa4dcff268a4f0f").into()]
        );
        // "965b093a75a75895a351786dd7a188515173f6928a8af8c9baa4dcff268a4f0f" is the hash of
        // "0101010101010101010101010101010101010101010101010101010101010202"
    }

    #[test]
    fn merkle_verifying() {
        let input_data: Vec<H256> = gen_merkle_tree_data!();
        let merkle_tree = MerkleTree::new(&input_data);
        let proof = merkle_tree.proof(0);
        assert!(verify(&merkle_tree.root(), &input_data[0].hash(), &proof, 0, input_data.len()));
    }
}

// DO NOT CHANGE THIS COMMENT, IT IS FOR AUTOGRADER. AFTER TEST