//! `peach` — core library crate for the `Belvedere` workspace.

/// Returns a greeting addressed to `name`.
pub fn greet(name: &str) -> String {
    format!("Hello from peach, {}!", name)
}

pub fn run_verbosity(level: u8) {
    use wrapper::cmd::gz::Gz;
    wrapper::cmd::gz_bridge::GzBridge::cmd_verbosity(level);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn greet_formats_correctly() {
        assert_eq!(greet("world"), "Hello from peach, world!");
    }
}