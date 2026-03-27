use super::gz::Gz;

extern "C" {
    fn cmdVerbosity(verbosity: u8);
}

pub struct GzBridge;

impl Gz for GzBridge {
    fn cmd_verbosity(verbosity: u8) {
        unsafe { cmdVerbosity(verbosity) }
    }
}