use serde::{Deserialize, Serialize};

use crate::robot::TypeSearch;

#[derive(Deserialize, Serialize, Debug, Clone, uniffi::Record)]
pub struct Config {
    pub search: TypeSearch,
    pub threads: u64,
    pub depth: u64,
    pub evaluation_function: u64,
    pub depth_of_quiesearch: u64,
    pub transposition_table_size_by_pow_2: u64,
    pub bucket_size: u64,
}
