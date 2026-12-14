use isideload::sideload::application::Application;
use plist::{Dictionary, Value};
use std::path::Path;

fn bundle(path: &Path, id: &str, kind: &str) {
    std::fs::create_dir_all(path).unwrap();
    let mut info = Dictionary::new();
    info.insert("CFBundleIdentifier".into(), Value::String(id.into()));
    info.insert("CFBundlePackageType".into(), Value::String(kind.into()));
    plist::to_file_binary(path.join("Info.plist"), &info).unwrap();
}

#[test]
fn runner_preserves_test_bundle_and_updates_real_extensions() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().join("Runner.app");
    bundle(&root, "dev.example.xctrunner", "APPL");
    bundle(&root.join("PlugIns/Runner.xctest"), "dev.example", "BNDL");
    bundle(
        &root.join("PlugIns/Widget.appex"),
        "dev.example.xctrunner.widget",
        "XPC!",
    );
    let mut app = Application::new(root).unwrap();
    app.update_bundle_id("dev.example.xctrunner", "dev.example.xctrunner.TEAM")
        .unwrap();
    let extensions = app.bundle.app_extensions();
    assert_eq!(extensions.len(), 1);
    assert_eq!(
        extensions[0].bundle_identifier(),
        Some("dev.example.xctrunner.TEAM.widget")
    );
    assert!(
        app.bundle
            .collect_nested_bundles()
            .iter()
            .any(|b| b.bundle_identifier() == Some("dev.example"))
    );
}

#[test]
fn unrelated_extension_identifiers_still_fail() {
    for (path, kind) in [
        ("PlugIns/Widget.appex", "XPC!"),
        ("PlugIns/Widget.xctest", "XPC!"),
        ("Extensions/Widget.xctest", "BNDL"),
    ] {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().join("Runner.app");
        bundle(&root, "dev.example.xctrunner", "APPL");
        bundle(&root.join(path), "unrelated.widget", kind);
        let mut app = Application::new(root).unwrap();
        assert!(
            app.update_bundle_id("dev.example.xctrunner", "dev.example.xctrunner.TEAM")
                .is_err(),
            "{path}"
        );
    }
}
