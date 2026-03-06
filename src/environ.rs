use crate::*;

#[derive(Debug, Default)]
pub struct Environ {
    env: HashMap<CString, CString>,
}

impl Environ {
    pub fn to_exec_array(&self) -> Vec<Vec<u8>> {
        self.env
            .iter()
            .map(|(k, v)| {
                k.clone()
                    .into_bytes()
                    .into_iter()
                    .chain(std::iter::once(b'='))
                    .chain(v.clone().into_bytes())
                    .collect()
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
    pub fn set(&mut self, key: CString, value: CString) -> StdResult<&mut Self> {
        Self::check_key(&key)?;
        self.env.insert(key, value);
        Ok(self)
    }
    pub fn unset(&mut self, key: &CString) -> StdResult<&mut Self> {
        Self::check_key(key)?;
        self.env.remove(key);
        Ok(self)
    }
    //pub fn xset(&mut self, key: CString) -> StdResult<Self>
    //self.
}
