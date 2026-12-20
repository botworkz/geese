use std::{collections::BTreeMap, ffi::OsString, sync::Arc};

/// Where environment variables are read from: the process's environment, or a
/// fixed set of them.
///
/// Changing the process's environment is `unsafe` while other threads may be
/// reading it, so tests hand the code under test a fixed set instead.
#[derive(Clone, Debug, Default)]
pub struct Env(Option<Arc<BTreeMap<String, OsString>>>);

impl Env {
    /// Only these variables are set: they replace the process's environment, they
    /// are not laid over it. What is found by other means, such as the home
    /// directory, is not affected.
    pub fn fixed<K, V>(vars: impl IntoIterator<Item = (K, V)>) -> Self
    where
        K: Into<String>,
        V: Into<OsString>,
    {
        Self(Some(Arc::new(
            vars.into_iter()
                .map(|(key, value)| (key.into(), value.into()))
                .collect(),
        )))
    }

    pub fn var_os(&self, key: &str) -> Option<OsString> {
        match &self.0 {
            Some(vars) => vars.get(key).cloned(),
            None => std::env::var_os(key),
        }
    }
}
