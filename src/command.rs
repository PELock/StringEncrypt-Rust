/// Web API `command` parameter.
pub struct Command;

impl Command {
    /// Encrypt a string or raw bytes (`encrypt`).
    pub const ENCRYPT: &'static str = "encrypt";
    /// Activation code limits and demo vs full mode (`is_demo`).
    pub const IS_DEMO: &'static str = "is_demo";
    /// Engine version and supported languages (`info`).
    pub const INFO: &'static str = "info";
}
