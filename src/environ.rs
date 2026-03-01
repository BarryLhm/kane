use crate::*;

#[derive(Default)]
pub struct Environ {
    env: Vec<CString>,
}

impl Environ {
    pub fn add(&mut self, key: CString, value: CString) -> &mut Self {
        self.env.push(key);
        self.env.push(value);
        self
    }
}

impl std::fmt::Debug for Environ {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        let mut list = f.debug_list();
        let mut prev: Option<&CStr> = None;
        for s in self.env.iter() {
            match prev {
                None => prev = Some(s),
                Some(x) => {
                    list.entry(&format_args!("{:?}, {:?}", &x, &s));
                    //                    list.entry(&x, &s);
                    prev = None;
                }
            }
        }
        list.finish();
        Ok(())
    }
}
