use crate::engine::Move;
use std::sync::RwLock;
use std::sync::atomic::{AtomicU32, Ordering};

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
    pub quiesearch: bool,
    pub flag: Flag,
    pub generation: u32,
}

impl Entry {
    pub fn new(hash: u64, d: u8, v: f32, bm: Option<Move>, quiesearch: bool, flg: Flag) -> Self {
        Self {
            hash,
            depth: d,
            score: v,
            bestmove: bm,
            quiesearch,
            flag: flg,
            generation: 0,
        }
    }
}

#[derive(Debug)]
pub struct TranspositionTable {
    pub tt_pow: usize,
    entry: Vec<RwLock<Vec<Entry>>>,
    generation: AtomicU32,
}

impl TranspositionTable {
    pub fn new(tt_pow: usize) -> Self {
        let size: u64 = (2 as u64).pow(tt_pow as u32);
        Self {
            entry: (0..size).map(|_| RwLock::new(Vec::new())).collect(),
            tt_pow,
            generation: AtomicU32::new(0),
        }
    }

    pub fn get(&self, hash: u64, quiesearch: bool) -> Option<Entry> {
        let index = hash as usize & ((1 << self.tt_pow) - 1);

        let bucket = self.entry[index].read().ok()?;

        bucket
            .iter()
            .find(|e| e.hash == hash && e.quiesearch == quiesearch)
            .copied()
    }

    pub fn put(&self, mut entry: Entry) {
        entry.generation = self.generation.load(Ordering::Relaxed);
        let index = entry.hash as usize & (self.entry.len() - 1);

        if let Ok(mut bucket) = self.entry[index].write() {
            match bucket
                .iter_mut()
                .find(|e| e.hash == entry.hash && e.quiesearch == entry.quiesearch)
            {
                Some(old) => {
                    if entry.depth >= old.depth {
                        *old = entry;
                    } else {
                        old.generation = entry.generation;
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
                //                *b = Vec::new();
            }
        });
    }

    pub fn next_generation(&self) {
        let generation = self
            .generation
            .fetch_add(1, Ordering::Relaxed)
            .wrapping_add(1);

        for lock in &self.entry {
            if let Ok(mut bucket) = lock.write() {
                bucket.retain(|e| generation.wrapping_sub(e.generation) < 3);
            }
        }
    }

    pub fn generation(&self) -> u32 {
        self.generation.load(Ordering::Relaxed)
    }

    pub fn memory_usage(&self) -> usize {
        use std::mem::size_of;

        let mut bytes = size_of::<Self>();

        bytes += self.entry.capacity() * size_of::<RwLock<Vec<Entry>>>();

        for lock in &self.entry {
            if let Ok(bucket) = lock.read() {
                bytes += bucket.capacity() * size_of::<Entry>();
            }
        }

        bytes
    }

    pub fn len(&self) -> usize {
        self.entry
            .iter()
            .filter_map(|lock| lock.read().ok())
            .map(|bucket| bucket.len())
            .sum()
    }
}
