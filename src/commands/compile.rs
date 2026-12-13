#![allow(dead_code)]

pub struct Package {
    pub text: String,
}

impl Package {
    pub fn new(text: String) -> Self {
        Self { text }
    }
    pub fn get(&self) -> Vec<String> {
        let res: Vec<String> = self.text.lines().map(|v| v.to_string()).collect();
        res
    }
}
