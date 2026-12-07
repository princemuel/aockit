//! The panic hook and guard (spec §12.3). This file holds a single test
//! because the panic hook is process-global state.

use std::sync::{Arc, Mutex};

#[test]
fn a_panic_becomes_exit_code_one_with_a_calm_report() {
    let reports: Arc<Mutex<Vec<String>>> = Arc::default();
    let sink = Arc::clone(&reports);
    aoc::panic::install_hook_with(move |text| sink.lock().unwrap().push(text.to_owned()));

    // 1. Default verbosity: calm report, no panic detail.
    aoc::panic::set_verbose(false);
    assert_eq!(aoc::panic::guard(|| panic!("kaboom-secret-detail")), 1);

    // 2. Verbose: the detail appears as a cause line.
    aoc::panic::set_verbose(true);
    assert_eq!(aoc::panic::guard(|| panic!("kaboom-verbose-detail")), 1);

    // 3. A formatted (String) payload is described too.
    let detail = "formatted";
    assert_eq!(aoc::panic::guard(|| panic!("{detail}-payload")), 1);

    // 4. A body that does not panic keeps its exit code and prints nothing.
    assert_eq!(aoc::panic::guard(|| 130), 130);
    aoc::panic::set_verbose(false);

    // All panics are done, so the lock is free to take now.
    let reports = reports.lock().unwrap();
    assert_eq!(reports.len(), 3, "one report per panic: {reports:?}");

    assert!(reports[0].starts_with("error: internal error\n"));
    assert!(reports[0].contains("please report it"));
    assert!(!reports[0].contains("kaboom-secret-detail"));

    assert!(reports[1].starts_with("error: internal error\n"));
    assert!(reports[1].contains("caused by: panic: kaboom-verbose-detail at "));
    assert!(reports[1].contains("panic_hook.rs"), "location is included: {}", reports[1]);

    assert!(reports[2].contains("caused by: panic: formatted-payload at "));
}
