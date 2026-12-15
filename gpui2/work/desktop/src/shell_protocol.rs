//! Windows delivers URI activations to a new process. The single-instance
//! plugin forwards its arguments to the current desktop owner.
#[path = "shell_protocol_contract.rs"]
mod contract;

pub(crate) fn activates_from_launch(args: &[String]) -> bool {
    let mut links = args.iter().skip(1).filter(|arg| {
        arg.split_once(':')
            .is_some_and(|(scheme, _)| scheme.eq_ignore_ascii_case(contract::SCHEME))
    });
    match (links.next(), links.next()) {
        (None, _) => true,
        (Some(link), None) => args.len() == 2 && contract::activates(link),
        (Some(_), Some(_)) => false,
    }
}

#[cfg(windows)]
pub(crate) fn register(app: &tauri::AppHandle) {
    use tauri_plugin_deep_link::DeepLinkExt;

    let opted_in = std::env::var(contract::DEVELOPMENT_FLAG)
        .is_ok_and(|value| value == contract::DEVELOPMENT_VALUE);
    if (!cfg!(debug_assertions) && !tauri::is_dev()) || opted_in {
        if let Err(error) = app.deep_link().register(contract::SCHEME) {
            eprintln!("Unable to register desktop protocol: {error}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_original_uri_spellings_activate_the_running_desktop() {
        let accepts = |arg: &str| activates_from_launch(&["app".into(), arg.into()]);
        assert!(accepts("dsh://open"));
        assert!(accepts("dsh://open/"));
        assert!(!accepts("dsh://open?tab=1"));
        assert!(!accepts("dsh://other"));
        assert!(!accepts("DSH://open"));
        assert!(!activates_from_launch(&[
            "app".into(),
            "dsh://open".into(),
            "dsh://other".into(),
        ]));
        assert!(activates_from_launch(&["app".into()]));
    }
}
