mod config;

use config::Config;

fn main() {
    let cfg = Config::load("config.toml").expect("failed to load config.toml");
    println!("loaded config: {:?}", cfg);
}
