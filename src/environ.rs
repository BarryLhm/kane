use crate::*;

#[derive(Debug, Default)]
pub struct Environ {
    env: HashMap<CString, CString>,
}

impl Environ {
    pub fn join_env(&self) -> Vec<CString> {
        self.env
            .iter()
            .map(|(k, v)| {
                let (k, v) = (k.as_bytes(), v.as_bytes());
                // must be null ended!
                let mut vec = Vec::with_capacity(k.len() + v.len() + 2);
                vec.extend_from_slice(k);
                vec.push(b'=');
                vec.extend_from_slice(v);
                // keep null!
                vec.push(b'\0');
                unsafe { CString::from_vec_with_nul_unchecked(vec) }
            })
            .collect()
    }
    fn check_key(key: &CString) -> MainResult {
        if key.as_bytes().contains(&b'=') {
            Err("env key contains '='".into())
        } else if (key.is_empty()) {
            Err("env key is null".into())
        } else {
            Ok(())
        }
    }
    pub fn get(&mut self, key: &CString) -> StdResult<Option<&CString>> {
        Self::check_key(key)?;
        Ok(self.env.get(key))
    }
    pub fn unset(&mut self, key: &CString) -> StdResult<&mut Self> {
        Self::check_key(key)?;
        self.env.remove(key);
        Ok(self)
    }
    pub fn insert(&mut self, key: CString, value: CString) -> StdResult<&mut Self> {
        Self::check_key(&key)?;
        self.env.insert(key, value);
        Ok(self)
    }
    pub fn set(&mut self, key: &CString, value: CString) -> StdResult<&mut Self> {
        Self::check_key(key)?;
        if let Some(existing) = self.env.get_mut(key) {
            *existing = value;
        } else {
            self.env.insert(key.to_owned(), value);
        }
        Ok(self)
    }
}
