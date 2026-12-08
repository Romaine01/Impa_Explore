use laravel::config::cache::{Cache, StoreConfig};
use laravel::config::{self, Env};

#[config::section]
fn cache(env: &Env) -> Cache {
    let mut cache = Cache::from_env(env);
    cache.add_store("mongo", StoreConfig::custom("mongo"));
    cache
}
