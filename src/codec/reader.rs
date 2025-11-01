// Copyright 2018 - 2022 The Alephium Authors
// This file is part of the alephium project.

use crate::error::{Error, Result};

/// Binary reader for decoding data
pub struct Reader<'a> {
    data: &'a [u8],
    position: usize,
}

impl<'a> Reader<'a> {
    /// Create a new reader from a byte slice
    pub fn new(data: &'a [u8]) -> Self {
        Self { data, position: 0 }
    }

    /// Get the current position
    pub fn position(&self) -> usize {
        self.position
    }

    /// Get the remaining bytes count
    pub fn remaining(&self) -> usize {
        self.data.len().saturating_sub(self.position)
    }

    /// Check if there are more bytes to read
    pub fn has_remaining(&self) -> bool {
        self.position < self.data.len()
    }

    /// Consume a single byte
    pub fn consume_byte(&mut self) -> Result<u8> {
        if self.position >= self.data.len() {
            return Err(Error::CodecError("Unexpected end of data".to_string()));
        }
        let byte = self.data[self.position];
        self.position += 1;
        Ok(byte)
    }

    /// Consume n bytes
    pub fn consume_bytes(&mut self, n: usize) -> Result<Vec<u8>> {
        if self.position + n > self.data.len() {
            return Err(Error::CodecError(format!(
                "Not enough data: need {}, have {}",
                n,
                self.remaining()
            )));
        }
        let bytes = self.data[self.position..self.position + n].to_vec();
        self.position += n;
        Ok(bytes)
    }

    /// Peek at the next byte without consuming it
    pub fn peek_byte(&self) -> Result<u8> {
        if self.position >= self.data.len() {
            return Err(Error::CodecError("Unexpected end of data".to_string()));
        }
        Ok(self.data[self.position])
    }

    /// Skip n bytes
    pub fn skip(&mut self, n: usize) -> Result<()> {
        if self.position + n > self.data.len() {
            return Err(Error::CodecError(format!(
                "Cannot skip {} bytes, only {} remaining",
                n,
                self.remaining()
            )));
        }
        self.position += n;
        Ok(())
    }

    /// Get a slice of the remaining data
    pub fn remaining_slice(&self) -> &[u8] {
        &self.data[self.position..]
    }

    /// Consume all remaining bytes
    pub fn consume_remaining(&mut self) -> Vec<u8> {
        let bytes = self.data[self.position..].to_vec();
        self.position = self.data.len();
        bytes
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_reader_basic() {
        let data = vec![1, 2, 3, 4, 5];
        let mut reader = Reader::new(&data);

        assert_eq!(reader.remaining(), 5);
        assert!(reader.has_remaining());
        
        assert_eq!(reader.consume_byte().unwrap(), 1);
        assert_eq!(reader.position(), 1);
        assert_eq!(reader.remaining(), 4);
        
        let bytes = reader.consume_bytes(3).unwrap();
        assert_eq!(bytes, vec![2, 3, 4]);
        assert_eq!(reader.remaining(), 1);
    }

    #[test]
    fn test_reader_peek() {
        let data = vec![1, 2, 3];
        let mut reader = Reader::new(&data);
        
        assert_eq!(reader.peek_byte().unwrap(), 1);
        assert_eq!(reader.position(), 0);
        
        reader.consume_byte().unwrap();
        assert_eq!(reader.peek_byte().unwrap(), 2);
    }

    #[test]
    fn test_reader_skip() {
        let data = vec![1, 2, 3, 4, 5];
        let mut reader = Reader::new(&data);
        
        reader.skip(2).unwrap();
        assert_eq!(reader.position(), 2);
        assert_eq!(reader.consume_byte().unwrap(), 3);
    }

    #[test]
    fn test_reader_consume_remaining() {
        let data = vec![1, 2, 3, 4, 5];
        let mut reader = Reader::new(&data);
        
        reader.skip(2).unwrap();
        let remaining = reader.consume_remaining();
        assert_eq!(remaining, vec![3, 4, 5]);
        assert_eq!(reader.remaining(), 0);
    }

    #[test]
    fn test_reader_errors() {
        let data = vec![1, 2];
        let mut reader = Reader::new(&data);
        
        reader.consume_bytes(2).unwrap();
        assert!(reader.consume_byte().is_err());
        
        let mut reader2 = Reader::new(&data);
        assert!(reader2.consume_bytes(3).is_err());
    }
}
