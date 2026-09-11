use std::time::Duration;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Session {
    pub name: String,
    pub is_current: bool,
    /// Whether another client is attached to this session right now. `is_current`
    /// only marks the session this plugin instance is running in, so a session
    /// someone else is actively using would otherwise look identical to one that
    /// is merely alive and unattended.
    pub is_active: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResurrectableSession {
    pub name: String,
    pub duration: Duration,
}
