//! Loading through the asset server: success, errors and their codes.

mod common;

use std::time::Duration;

use common::{app_with_assets, load_state, run_until, temp_assets_folder, write_file};
use kyanite_app::prelude::*;
use kyanite_assets::prelude::*;

fn server(app: &App) -> &AssetServer {
    app.world().resource::<AssetServer>()
}

fn failed_code(state: LoadState) -> String {
    match state {
        LoadState::Failed(report) => report.code.to_string(),
        other => panic!("expected a failure, got {other:?}"),
    }
}

#[test]
fn background_load_completes_within_a_few_frames() {
    let root = temp_assets_folder("background");
    write_file(&root, "ui/title.txt", "Coin Rush");
    let mut app = app_with_assets(&root, false);
    let handle = server(&app).load::<TextAsset>("ui/title.txt");
    assert_eq!(load_state(&app, &handle), LoadState::Loading);
    let frames =
        run_until(&mut app, Duration::from_secs(10), |app| load_state(app, &handle) == LoadState::Loaded);
    assert!(frames < 500, "took {frames} frames");
    assert_eq!(app.world().resource::<Assets<TextAsset>>().get(&handle).unwrap().text, "Coin Rush");
}

#[test]
fn blocking_load_is_available_after_one_update() {
    let root = temp_assets_folder("blocking");
    write_file(&root, "a.txt", "alpha");
    let mut app = app_with_assets(&root, false);
    let handle = server(&app).load_blocking::<TextAsset>("a.txt").unwrap();
    app.update();
    assert_eq!(load_state(&app, &handle), LoadState::Loaded);
    assert_eq!(app.world().resource::<Assets<TextAsset>>().get(&handle).unwrap().text, "alpha");
}

#[test]
fn loading_twice_returns_equal_handles_and_one_asset() {
    let root = temp_assets_folder("dedup");
    write_file(&root, "a.txt", "alpha");
    let mut app = app_with_assets(&root, false);
    let first = server(&app).load::<TextAsset>("a.txt");
    let second = server(&app).load::<TextAsset>("a.txt");
    assert_eq!(first, second);
    assert_eq!(first.id(), second.id());
    run_until(&mut app, Duration::from_secs(10), |app| load_state(app, &first) == LoadState::Loaded);
    assert_eq!(app.world().resource::<Assets<TextAsset>>().len(), 1);
}

#[test]
fn missing_file_is_ky2001_with_suggestion() {
    let root = temp_assets_folder("missing");
    write_file(&root, "sounds/jump.txt", "boing");
    let mut app = app_with_assets(&root, false);
    let error = server(&app).load_blocking::<TextAsset>("sounds/jmup.txt").unwrap_err();
    assert_eq!(error.code().to_string(), "KY2001");
    assert!(error.detail().contains("sounds/jmup.txt"), "{error}");
    assert!(error.fix().contains("`sounds/jump.txt`"), "{error}");

    let handle = server(&app).load::<TextAsset>("sounds/jmup.txt");
    let frames =
        run_until(&mut app, Duration::from_secs(10), |app| load_state(app, &handle) != LoadState::Loading);
    assert!(frames > 0);
    assert_eq!(failed_code(load_state(&app, &handle)), "KY2001");
}

#[test]
fn unknown_extension_is_ky2002_listing_registered_extensions() {
    let root = temp_assets_folder("unknown_ext");
    write_file(&root, "level.xyz", "data");
    let app = app_with_assets(&root, false);
    let error = server(&app).load_blocking::<TextAsset>("level.xyz").unwrap_err();
    assert_eq!(error.code().to_string(), "KY2002");
    assert!(error.fix().contains(".txt"), "{error}");
    let handle = server(&app).load::<TextAsset>("level.xyz");
    assert_eq!(failed_code(load_state(&app, &handle)), "KY2002");
}

#[test]
fn escaping_the_root_is_rejected_with_ky2100() {
    let root = temp_assets_folder("escape");
    write_file(&root, "inside.txt", "ok");
    let app = app_with_assets(&root.join("nested_root"), false);
    for path in
        ["../inside.txt", "a/../../inside.txt", "/etc/passwd", "C:/Windows/win.ini", "a\\b.txt", "a//b.txt"]
    {
        let error = server(&app).load_blocking::<TextAsset>(path).unwrap_err();
        assert_eq!(error.code().to_string(), "KY2100", "{path}: {error}");
        let handle = server(&app).load::<TextAsset>(path);
        assert_eq!(failed_code(load_state(&app, &handle)), "KY2100", "{path}");
    }
}

#[test]
fn wrong_asset_type_is_ky2101() {
    struct Mesh;
    impl Asset for Mesh {}
    struct MeshLoader;
    impl kyanite_assets::AssetLoader for MeshLoader {
        type Asset = Mesh;
        fn extensions(&self) -> &[&str] {
            &["mesh"]
        }
        fn load(
            &self,
            _bytes: &[u8],
            _context: &kyanite_assets::LoadContext,
        ) -> kyanite_core::KyResult<Mesh> {
            Ok(Mesh)
        }
    }
    let root = temp_assets_folder("mismatch");
    write_file(&root, "ship.mesh", "");
    let mut app = app_with_assets(&root, false);
    app.register_asset_loader(MeshLoader);
    let error = server(&app).load_blocking::<TextAsset>("ship.mesh").unwrap_err();
    assert_eq!(error.code().to_string(), "KY2101");
    assert!(server(&app).load_blocking::<Mesh>("ship.mesh").is_ok());
}

#[test]
fn invalid_content_is_ky2102() {
    let root = temp_assets_folder("decode");
    std::fs::write(root.join("bad.txt"), [0xff, 0xfe, 0x00]).unwrap();
    let app = app_with_assets(&root, false);
    let error = server(&app).load_blocking::<TextAsset>("bad.txt").unwrap_err();
    assert_eq!(error.code().to_string(), "KY2102");
}

#[test]
fn pending_handle_from_a_scene_resolves_and_finds_its_asset() {
    let root = temp_assets_folder("pending");
    write_file(&root, "intro.txt", "Once upon a time");
    let mut app = app_with_assets(&root, false);
    let pending: Handle<TextAsset> = serde_json::from_str("\"intro.txt\"").unwrap();
    let clone = pending.clone();
    server(&app).resolve(&pending);
    assert!(clone.is_resolved(), "clones share the resolved id");
    run_until(&mut app, Duration::from_secs(10), |app| load_state(app, &pending) == LoadState::Loaded);
    let never_resolved: Handle<TextAsset> = serde_json::from_str("\"intro.txt\"").unwrap();
    let texts = app.world().resource::<Assets<TextAsset>>();
    assert_eq!(texts.get(&pending).unwrap().text, "Once upon a time");
    assert_eq!(texts.get(&never_resolved).unwrap().text, "Once upon a time");
}

#[test]
fn added_event_is_sent_when_a_load_finishes() {
    #[derive(Resource, Default)]
    struct Seen(Vec<AssetEvent<TextAsset>>);
    fn record(mut events: MessageReader<AssetEvent<TextAsset>>, mut seen: ResMut<Seen>) {
        seen.0.extend(events.read().copied());
    }
    let root = temp_assets_folder("added_event");
    write_file(&root, "a.txt", "alpha");
    let mut app = app_with_assets(&root, false);
    app.init_resource::<Seen>();
    app.add_systems(Update, record);
    let handle = server(&app).load_blocking::<TextAsset>("a.txt").unwrap();
    app.update();
    let seen = &app.world().resource::<Seen>().0;
    assert_eq!(seen.as_slice(), [AssetEvent::Added { id: handle.id().unwrap() }]);
}

#[test]
fn panicking_loader_becomes_ky2102_and_server_keeps_working() {
    struct Cursed;
    impl Asset for Cursed {}
    struct CursedLoader;
    impl kyanite_assets::AssetLoader for CursedLoader {
        type Asset = Cursed;
        fn extensions(&self) -> &[&str] {
            &["cursed"]
        }
        fn load(
            &self,
            _bytes: &[u8],
            _context: &kyanite_assets::LoadContext,
        ) -> kyanite_core::KyResult<Cursed> {
            panic!("loader bug")
        }
    }
    let root = temp_assets_folder("panic");
    write_file(&root, "a.cursed", "");
    write_file(&root, "b.txt", "fine");
    let mut app = app_with_assets(&root, false);
    app.register_asset_loader(CursedLoader);
    let cursed = server(&app).load::<Cursed>("a.cursed");
    let fine = server(&app).load::<TextAsset>("b.txt");
    run_until(&mut app, Duration::from_secs(10), |app| {
        server(app).load_state(&cursed) != LoadState::Loading && load_state(app, &fine) == LoadState::Loaded
    });
    let LoadState::Failed(report) = server(&app).load_state(&cursed) else { panic!("should fail") };
    assert_eq!(report.code.to_string(), "KY2102");
    assert!(report.detail.contains("loader bug"));
}
