use crate::engine::Move;
use std::sync::RwLock;

#[derive(Clone, Copy, Debug)]
pub enum Flag {
    Exact,
    Lower,
    Upper,
}

#[derive(Clone, Copy, Debug)]
pub struct Entry {
    pub hash: u64,
    pub depth: u8,
    pub score: f32,
    pub bestmove: Option<Move>,
    pub flag: Flag,
}

impl Entry {
    pub fn new(hash: u64, d: u8, v: f32, bm: Option<Move>, flg: Flag) -> Self {
        Self {
            hash,
            depth: d,
            score: v,
            bestmove: bm,
            flag: flg,
        }
    }
}

#[derive(Debug)]
pub struct TranspositionTable {
    pub tt_pow: usize,
    entry: Vec<RwLock<Vec<Entry>>>,
}

impl TranspositionTable {
    pub fn new(tt_pow: usize) -> Self {
        let size: u64 = (2 as u64).pow(tt_pow as u32);
        Self {
            entry: (0..size).map(|_| RwLock::new(Vec::new())).collect(),
            tt_pow,
        }
    }

    pub fn get(&self, hash: u64) -> Option<Entry> {
        let index = hash as usize & ((1 << self.tt_pow) - 1);

        let bucket = self.entry[index].read().ok()?;

        bucket.iter().find(|e| e.hash == hash).copied()
    }

    pub fn put(&self, entry: Entry) {
        let index = entry.hash as usize & (self.entry.len() - 1);

        if let Ok(mut bucket) = self.entry[index].write() {
            match bucket.iter_mut().find(|e| e.hash == entry.hash) {
                Some(old) => {
                    if entry.depth >= old.depth {
                        *old = entry;
                    }
                }
                None => bucket.push(entry),
            }
        }
    }

    pub fn clear(&self) {
        self.entry.iter().for_each(|lock| {
            if let Ok(mut b) = lock.write() {
                b.clear();
            }
        });
    }
}
