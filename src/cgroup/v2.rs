use super::*;

#[derive(Debug)]
pub enum Controller {
    //
}

impl Controller {
    pub fn apply(&self, limits: &Limits) -> MainResult {
        FIXME!("implement cgroup v2");
        Ok(())
    }
}
