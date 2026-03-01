use std::ffi::CString;

pub struct PosixEnvIter<'a> {
    vec: &'a [(CString, CString)],
    index: usize,
    is_key: bool,
}

impl<'a> PosixEnvIter<'a> {
    pub fn new(vec: &'a [(CString, CString)]) -> Self {
        Self {
            vec,
            index: 0,
            is_key: true,
        }
    }
    pub fn len(&self) -> usize {
        self.vec.len() * 2
    }
}

impl<'a> Iterator for PosixEnvIter<'a> {
    type Item = &'a CString;
    fn next(&mut self) -> Option<Self::Item> {
        if self.index >= self.vec.len() {
            return None;
        }
        Some(if self.is_key {
            self.is_key = false;
            &self.vec[self.index].0
        } else {
            self.index += 1;
            self.is_key = true;
            &self.vec[self.index].1
        })
    }
}
