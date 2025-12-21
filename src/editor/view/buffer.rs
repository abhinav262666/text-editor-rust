use std::io::Error;
use std::fs;

pub struct Buffer {
    pub lines: Vec<String>,
}

// 1. Block for the Trait implementation
impl Default for Buffer {
    fn default() -> Self {
        Buffer {
            lines: Vec::new(),
        }
    }
}

// 2. Block for your custom methods
impl Buffer {
    pub fn is_empty(&self) -> bool {
        // Note: Make sure there is NO semicolon here to return the boolean
        self.lines.is_empty() 
    }
    pub fn from_file(&mut self, file_name: &str) -> Result<(), Error> {
        // If read_to_string fails, '?' returns the error immediately.
        // If it succeeds, 'contents' gets the string.
        let contents = fs::read_to_string(file_name)?; 
        
        self.lines = contents.lines().map(String::from).collect();
        Ok(())
    }
}