// Copyright 2018 - 2022 The Alephium Authors
// This file is part of the alephium project.
//
// The library is free software: you can redistribute it and/or modify
// it under the terms of the GNU Lesser General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// The library is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Lesser General Public License for more details.
//
// You should have received a copy of the GNU Lesser General Public License
// along with the library. If not, see <http://www.gnu.org/licenses/>.

//! # Alephium Web3 Rust SDK
//!
//! A comprehensive library for interacting with the Alephium blockchain.
//!
//! ## Features
//!
//! - Address management and validation
//! - Cryptographic operations (ECDSA, EdDSA)
//! - Transaction building and signing
//! - Smart contract interactions
//! - HTTP API clients for node and explorer
//! - Binary codec for blockchain data structures
//!
//! ## Example
//!
//! ```rust
//! use alephium_web3::{Address, NodeProvider};
//!
//! #[tokio::main]
//! async fn main() -> Result<(), Box<dyn std::error::Error>> {
//!     let provider = NodeProvider::new("https://node.mainnet.alephium.org")?;
//!     let address = Address::from_base58("1DrDyTr9RpRsQnDnXo2YRiPzPW4ooHX5LLoqXrqfMrpQH")?;
//!     println!("Valid address: {}", address.to_base58());
//!     Ok(())
//! }
//! ```

pub mod address;
pub mod api;
pub mod block;
pub mod codec;
pub mod constants;
pub mod contract;
pub mod error;
pub mod signer;
pub mod token;
pub mod transaction;
pub mod utils;
pub mod wallet;

// Re-export commonly used types
pub use address::{Address, AddressType};
pub use api::{ExplorerProvider, NodeProvider};
pub use block::{Block, BlockHeader, BlockTransaction};
pub use error::{Error, Result};
pub use signer::{KeyType, PrivateKey, PublicKey, Signature};
pub use token::{FungibleTokenMetadata, NFTMetadata, Token, TokenType};
pub use transaction::{Transaction, UnsignedTransaction};
pub use wallet::{DerivationPath, HDWallet, WordCount};

// Version info
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
