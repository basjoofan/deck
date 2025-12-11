use std::sync::Arc;
use strum::IntoStaticStr;

#[derive(Debug, PartialEq, Eq, Copy, Clone, IntoStaticStr)]
#[strum(serialize_all = "snake_case")]
pub enum Icon {
    Close,
    Github,
    Info,
    Maximize,
    Menu,
    Minimize,
    Moon,
    New,
    Restore,
    Send,
    Settings,
    Sun,
}

impl Icon {
    pub fn path(&self) -> Arc<str> {
        let name: &'static str = self.into();
        format!("icons/{name}.svg").into()
    }
}

#[test]
fn test_icon_path() {
    let icon = Icon::Close;
    assert_eq!(icon.path(), "icons/close.svg".into());
}
