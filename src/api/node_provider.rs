// Copyright 2018 - 2022 The Alephium Authors
// This file is part of the alephium project.

use crate::address::Address;
use crate::error::Result;
use crate::transaction::{Transaction, UnsignedTransaction};
use reqwest::Client;
use serde::{Deserialize, Serialize};

/// Node provider for interacting with Alephium node
pub struct NodeProvider {
    pub base_url: String,
    client: Client,
    api_key: Option<String>,
}

impl NodeProvider {
    /// Create a new node provider
    pub fn new(base_url: impl Into<String>) -> Result<Self> {
        Ok(Self {
            base_url: base_url.into(),
            client: Client::new(),
            api_key: None,
        })
    }

    /// Create a new node provider with API key
    pub fn with_api_key(base_url: impl Into<String>, api_key: impl Into<String>) -> Result<Self> {
        Ok(Self {
            base_url: base_url.into(),
            client: Client::new(),
            api_key: Some(api_key.into()),
        })
    }

    /// Build request with optional API key
    fn build_request(&self, url: &str) -> reqwest::RequestBuilder {
        let mut req = self.client.get(url);
        if let Some(api_key) = &self.api_key {
            req = req.header("X-API-KEY", api_key);
        }
        req
    }

    /// Build POST request with optional API key
    fn build_post_request(&self, url: &str) -> reqwest::RequestBuilder {
        let mut req = self.client.post(url);
        if let Some(api_key) = &self.api_key {
            req = req.header("X-API-KEY", api_key);
        }
        req
    }

    /// Get node info
    pub async fn get_node_info(&self) -> Result<NodeInfo> {
        let url = format!("{}/infos/node", self.base_url);
        let response = self.build_request(&url).send().await?;
        let info = response.json().await?;
        Ok(info)
    }

    /// Get blockchain info
    pub async fn get_blockchain_info(&self) -> Result<BlockchainInfo> {
        let url = format!("{}/blockflow", self.base_url);
        let response = self.build_request(&url).send().await?;
        let info = response.json().await?;
        Ok(info)
    }

    /// Get address balance
    pub async fn get_address_balance(&self, address: &Address) -> Result<AddressBalance> {
        let url = format!("{}/addresses/{}/balance", self.base_url, address.to_base58());
        let response = self.build_request(&url).send().await?;
        let balance = response.json().await?;
        Ok(balance)
    }

    /// Get address group
    pub async fn get_address_group(&self, address: &Address) -> Result<AddressGroup> {
        let url = format!("{}/addresses/{}/group", self.base_url, address.to_base58());
        let response = self.build_request(&url).send().await?;
        let group = response.json().await?;
        Ok(group)
    }

    /// Get UTXOs for an address
    pub async fn get_address_utxos(&self, address: &Address) -> Result<AddressUtxos> {
        let url = format!("{}/addresses/{}/utxos", self.base_url, address.to_base58());
        let response = self.build_request(&url).send().await?;
        let utxos = response.json().await?;
        Ok(utxos)
    }

    /// Get transaction status
    pub async fn get_transaction_status(&self, tx_id: &str) -> Result<TransactionStatus> {
        let url = format!("{}/transactions/status", self.base_url);
        let body = serde_json::json!({ "txId": tx_id });
        let response = self.build_post_request(&url).json(&body).send().await?;
        let status = response.json().await?;
        Ok(status)
    }

    /// Submit a signed transaction
    pub async fn submit_transaction(&self, tx: &Transaction) -> Result<SubmitResult> {
        let url = format!("{}/transactions/submit", self.base_url);
        let body = serde_json::json!({
            "unsignedTx": serde_json::to_string(&tx.unsigned)?,
            "signature": tx.input_signatures.first().ok_or_else(|| {
                crate::error::Error::InvalidTransaction("No signatures".to_string())
            })?
        });
        let response = self.build_post_request(&url).json(&body).send().await?;
        let result = response.json().await?;
        Ok(result)
    }

    /// Build transfer transaction
    pub async fn build_transfer_transaction(
        &self,
        params: BuildTransferTxParams,
    ) -> Result<UnsignedTransaction> {
        let url = format!("{}/transactions/build", self.base_url);
        let response = self.build_post_request(&url).json(&params).send().await?;
        let result: BuildTransferTxResponse = response.json().await?;
        Ok(result.unsigned_tx)
    }

    /// Compile contract
    pub async fn compile_contract(&self, code: &str) -> Result<CompileResult> {
        let url = format!("{}/contracts/compile-contract", self.base_url);
        let body = serde_json::json!({ "code": code });
        let response = self.build_post_request(&url).json(&body).send().await?;
        let result = response.json().await?;
        Ok(result)
    }

    /// Compile script
    pub async fn compile_script(&self, code: &str) -> Result<CompileResult> {
        let url = format!("{}/contracts/compile-script", self.base_url);
        let body = serde_json::json!({ "code": code });
        let response = self.build_post_request(&url).json(&body).send().await?;
        let result = response.json().await?;
        Ok(result)
    }

    /// Get contract events
    pub async fn get_contract_events(&self, contract_address: &Address) -> Result<ContractEvents> {
        let url = format!(
            "{}/contracts/{}/events",
            self.base_url,
            contract_address.to_base58()
        );
        let response = self.build_request(&url).send().await?;
        let events = response.json().await?;
        Ok(events)
    }

    /// Call contract method (read-only)
    pub async fn call_contract(&self, params: CallContractParams) -> Result<CallContractResult> {
        let url = format!("{}/contracts/call-contract", self.base_url);
        let response = self.build_post_request(&url).json(&params).send().await?;
        let result = response.json().await?;
        Ok(result)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NodeInfo {
    pub version: String,
    #[serde(rename = "buildInfo")]
    pub build_info: BuildInfo,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BuildInfo {
    #[serde(rename = "releaseVersion")]
    pub release_version: String,
    pub commit: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BlockchainInfo {
    #[serde(rename = "currentHeight")]
    pub current_height: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AddressBalance {
    #[serde(rename = "balance")]
    pub balance: String,
    #[serde(rename = "lockedBalance")]
    pub locked_balance: String,
    #[serde(rename = "utxoNum")]
    pub utxo_num: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AddressGroup {
    pub group: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AddressUtxos {
    pub utxos: Vec<Utxo>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Utxo {
    pub ref_: OutputRef,
    #[serde(rename = "amount")]
    pub amount: String,
    #[serde(rename = "tokens", skip_serializing_if = "Option::is_none")]
    pub tokens: Option<Vec<Token>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OutputRef {
    pub hint: i32,
    pub key: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Token {
    pub id: String,
    pub amount: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransactionStatus {
    #[serde(rename = "type")]
    pub status_type: String,
    #[serde(rename = "blockHash")]
    pub block_hash: Option<String>,
    #[serde(rename = "txIndex")]
    pub tx_index: Option<u32>,
    #[serde(rename = "chainConfirmations")]
    pub chain_confirmations: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SubmitResult {
    #[serde(rename = "txId")]
    pub tx_id: String,
    #[serde(rename = "fromGroup")]
    pub from_group: u8,
    #[serde(rename = "toGroup")]
    pub to_group: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BuildTransferTxParams {
    #[serde(rename = "fromPublicKey")]
    pub from_public_key: String,
    pub destinations: Vec<Destination>,
    #[serde(rename = "gasAmount", skip_serializing_if = "Option::is_none")]
    pub gas_amount: Option<u32>,
    #[serde(rename = "gasPrice", skip_serializing_if = "Option::is_none")]
    pub gas_price: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Destination {
    pub address: String,
    #[serde(rename = "attoAlphAmount")]
    pub atto_alph_amount: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tokens: Option<Vec<Token>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BuildTransferTxResponse {
    #[serde(rename = "unsignedTx")]
    pub unsigned_tx: UnsignedTransaction,
    #[serde(rename = "gasAmount")]
    pub gas_amount: u32,
    #[serde(rename = "gasPrice")]
    pub gas_price: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompileResult {
    pub bytecode: String,
    #[serde(rename = "bytecodeDebugPatch", skip_serializing_if = "Option::is_none")]
    pub bytecode_debug_patch: Option<String>,
    #[serde(rename = "codeHash")]
    pub code_hash: String,
    #[serde(rename = "fields")]
    pub fields: CompileFields,
    #[serde(rename = "functions")]
    pub functions: Vec<CompileFunction>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompileFields {
    pub names: Vec<String>,
    pub types: Vec<String>,
    #[serde(rename = "isMutable")]
    pub is_mutable: Vec<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompileFunction {
    pub name: String,
    #[serde(rename = "usePreapprovedAssets")]
    pub use_preapproved_assets: bool,
    #[serde(rename = "useContractAssets")]
    pub use_contract_assets: bool,
    #[serde(rename = "isPublic")]
    pub is_public: bool,
    #[serde(rename = "paramNames")]
    pub param_names: Vec<String>,
    #[serde(rename = "paramTypes")]
    pub param_types: Vec<String>,
    #[serde(rename = "returnTypes")]
    pub return_types: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContractEvents {
    pub events: Vec<ContractEvent>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContractEvent {
    #[serde(rename = "blockHash")]
    pub block_hash: String,
    #[serde(rename = "txId")]
    pub tx_id: String,
    #[serde(rename = "eventIndex")]
    pub event_index: i32,
    pub fields: Vec<EventField>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EventField {
    #[serde(rename = "type")]
    pub field_type: String,
    pub value: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CallContractParams {
    pub group: u8,
    pub address: String,
    #[serde(rename = "methodIndex")]
    pub method_index: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub args: Option<Vec<serde_json::Value>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CallContractResult {
    pub returns: Vec<ReturnValue>,
    #[serde(rename = "gasUsed")]
    pub gas_used: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReturnValue {
    #[serde(rename = "type")]
    pub value_type: String,
    pub value: serde_json::Value,
}
