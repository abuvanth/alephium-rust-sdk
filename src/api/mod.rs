// Copyright 2018 - 2022 The Alephium Authors
// This file is part of the alephium project.

use serde::{Deserialize, Serialize};

pub mod node_provider;
pub mod explorer_provider;
pub mod types;

pub use node_provider::NodeProvider;
pub use explorer_provider::ExplorerProvider;
pub use types::*;

/// API response wrapper
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiResponse<T> {
    pub data: T,
}
