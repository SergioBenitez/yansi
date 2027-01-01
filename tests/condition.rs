#![cfg(feature = "detect-env")]

use std::ffi::{OsStr, OsString};
use std::sync::Mutex;

use yansi::{Condition, Paint};

static LOCK: Mutex<()> = Mutex::new(());

struct EnvGuard {
    key: &'static str,
    prev: Option<OsString>,
}

impl EnvGuard {
    fn set(key: &'static str, value: impl AsRef<OsStr>) -> Self {
        let prev = std::env::var_os(key);
        std::env::set_var(key, value);
        Self { key, prev }
    }

    fn remove(key: &'static str) -> Self {
        let prev = std::env::var_os(key);
        std::env::remove_var(key);
        Self { key, prev }
    }
}

impl Drop for EnvGuard {
    fn drop(&mut self) {
        match &self.prev {
            Some(v) => std::env::set_var(self.key, v),
            None => std::env::remove_var(self.key),
        }
    }
}

#[test]
fn no_color_spec_compliance() {
    let _lock = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    yansi::enable();

    // Unset: color enabled.
    {
        let _guard = EnvGuard::remove("NO_COLOR");
        assert!(Condition::no_color_live());
        assert!((Condition::YES_COLOR_LIVE)());
        assert_eq!(
            Paint::red("hi").whenever(Condition::YES_COLOR_LIVE).to_string(),
            "\x1B[31mhi\x1B[0m"
        );
    }

    // Present and empty string: color still enabled per https://no-color.org/.
    {
        let _guard = EnvGuard::set("NO_COLOR", "");
        assert!(Condition::no_color_live());
        assert!((Condition::YES_COLOR_LIVE)());
        assert_eq!(
            Paint::red("hi").whenever(Condition::YES_COLOR_LIVE).to_string(),
            "\x1B[31mhi\x1B[0m"
        );
    }

    // Any present, non-empty value (including "0"): color disabled.
    for val in ["0", "1", "false", "true", " "] {
        let _guard = EnvGuard::set("NO_COLOR", val);
        assert!(
            !Condition::no_color_live(),
            "expected NO_COLOR={:?} to disable color",
            val
        );
        assert!(!(Condition::YES_COLOR_LIVE)());
        assert_eq!(
            Paint::red("hi").whenever(Condition::YES_COLOR_LIVE).to_string(),
            "hi"
        );
    }

    // Non-UTF-8 non-empty value on Unix: color disabled.
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStrExt;

        let _guard = EnvGuard::set("NO_COLOR", OsStr::from_bytes(&[0xff]));
        assert!(!Condition::no_color_live());
        assert!(!(Condition::YES_COLOR_LIVE)());
    }

    yansi::whenever(Condition::DEFAULT);
}

#[test]
fn clicolor_behavior_unchanged() {
    let _lock = LOCK.lock().unwrap_or_else(|e| e.into_inner());

    {
        let _f = EnvGuard::remove("CLICOLOR_FORCE");
        let _c = EnvGuard::remove("CLICOLOR");
        assert!(Condition::clicolor_live());
    }

    {
        let _f = EnvGuard::remove("CLICOLOR_FORCE");
        let _c = EnvGuard::set("CLICOLOR", "0");
        assert!(!Condition::clicolor_live());
    }

    {
        let _f = EnvGuard::remove("CLICOLOR_FORCE");
        let _c = EnvGuard::set("CLICOLOR", "1");
        assert!(Condition::clicolor_live());
    }

    {
        let _f = EnvGuard::set("CLICOLOR_FORCE", "1");
        let _c = EnvGuard::set("CLICOLOR", "0");
        assert!(Condition::clicolor_live());
    }

    {
        let _f = EnvGuard::set("CLICOLOR_FORCE", "0");
        let _c = EnvGuard::set("CLICOLOR", "0");
        assert!(!Condition::clicolor_live());
    }
}
