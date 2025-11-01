// Copyright 2018 - 2022 The Alephium Authors
// This file is part of the alephium project.

pub mod reader;

use crate::error::{Error, Result};

pub use reader::Reader;

/// Trait for encoding and decoding types to/from binary format
pub trait Codec: Sized {
    /// Encode the value to bytes
    fn encode(&self) -> Result<Vec<u8>>;
    
    /// Decode the value from bytes
    fn decode(bytes: &[u8]) -> Result<Self> {
        let mut reader = Reader::new(bytes);
        Self::decode_reader(&mut reader)
    }
    
    /// Decode the value from a reader
    fn decode_reader(reader: &mut Reader) -> Result<Self>;
}

/// Fixed size codec for byte arrays
pub struct FixedSizeCodec {
    size: usize,
}

impl FixedSizeCodec {
    pub fn new(size: usize) -> Self {
        Self { size }
    }
    
    pub fn encode(&self, input: &[u8]) -> Result<Vec<u8>> {
        if input.len() != self.size {
            return Err(Error::CodecError(format!(
                "Invalid length, expected {}, got {}",
                self.size,
                input.len()
            )));
        }
        Ok(input.to_vec())
    }
    
    pub fn decode(&self, reader: &mut Reader) -> Result<Vec<u8>> {
        reader.consume_bytes(self.size)
    }
}

/// Encode a byte value
pub fn encode_byte(value: u8) -> Result<Vec<u8>> {
    Ok(vec![value])
}

/// Decode a byte value
pub fn decode_byte(reader: &mut Reader) -> Result<u8> {
    reader.consume_byte()
}

/// Encode an i32 value
pub fn encode_i32(value: i32) -> Result<Vec<u8>> {
    Ok(value.to_be_bytes().to_vec())
}

/// Decode an i32 value
pub fn decode_i32(reader: &mut Reader) -> Result<i32> {
    let bytes = reader.consume_bytes(4)?;
    Ok(i32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
}

/// Encode a u32 value
pub fn encode_u32(value: u32) -> Result<Vec<u8>> {
    Ok(value.to_be_bytes().to_vec())
}

/// Decode a u32 value
pub fn decode_u32(reader: &mut Reader) -> Result<u32> {
    let bytes = reader.consume_bytes(4)?;
    Ok(u32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
}

/// Encode a compact integer (variable length encoding)
pub fn encode_compact_int(value: u32) -> Result<Vec<u8>> {
    if value < 0xFD {
        Ok(vec![value as u8])
    } else if value <= 0xFFFF {
        let mut result = vec![0xFD];
        result.extend_from_slice(&(value as u16).to_le_bytes());
        Ok(result)
    } else {
        let mut result = vec![0xFE];
        result.extend_from_slice(&value.to_le_bytes());
        Ok(result)
    }
}

/// Decode a compact integer
pub fn decode_compact_int(reader: &mut Reader) -> Result<u32> {
    let first = reader.consume_byte()?;
    match first {
        0..=0xFC => Ok(first as u32),
        0xFD => {
            let bytes = reader.consume_bytes(2)?;
            Ok(u16::from_le_bytes([bytes[0], bytes[1]]) as u32)
        }
        0xFE => {
            let bytes = reader.consume_bytes(4)?;
            Ok(u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
        }
        0xFF => Err(Error::CodecError("Compact int 0xFF not supported".to_string())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_fixed_size_codec() {
        let codec = FixedSizeCodec::new(4);
        let data = vec![1, 2, 3, 4];
        let encoded = codec.encode(&data).unwrap();
        assert_eq!(encoded, data);
        
        let mut reader = Reader::new(&encoded);
        let decoded = codec.decode(&mut reader).unwrap();
        assert_eq!(decoded, data);
    }

    #[test]
    fn test_fixed_size_codec_invalid_length() {
        let codec = FixedSizeCodec::new(4);
        let data = vec![1, 2, 3];
        let result = codec.encode(&data);
        assert!(result.is_err());
    }

    #[test]
    fn test_i32_codec() {
        let value = -12345;
        let encoded = encode_i32(value).unwrap();
        let mut reader = Reader::new(&encoded);
        let decoded = decode_i32(&mut reader).unwrap();
        assert_eq!(decoded, value);
    }

    #[test]
    fn test_compact_int() {
        // Small value
        let value1 = 100u32;
        let encoded1 = encode_compact_int(value1).unwrap();
        assert_eq!(encoded1.len(), 1);
        let mut reader1 = Reader::new(&encoded1);
        assert_eq!(decode_compact_int(&mut reader1).unwrap(), value1);

        // Medium value
        let value2 = 1000u32;
        let encoded2 = encode_compact_int(value2).unwrap();
        assert_eq!(encoded2.len(), 3);
        let mut reader2 = Reader::new(&encoded2);
        assert_eq!(decode_compact_int(&mut reader2).unwrap(), value2);

        // Large value
        let value3 = 100000u32;
        let encoded3 = encode_compact_int(value3).unwrap();
        assert_eq!(encoded3.len(), 5);
        let mut reader3 = Reader::new(&encoded3);
        assert_eq!(decode_compact_int(&mut reader3).unwrap(), value3);
    }
}
