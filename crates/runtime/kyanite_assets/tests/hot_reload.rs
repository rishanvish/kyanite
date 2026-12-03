//! Hot reload: a changed file replaces its asset in place and sends `AssetEvent::Modified`.

mod common;

use std::time::Duration;

use common::{app_with_assets, load_state, run_until, temp_assets_folder, write_file};
use kyanite_app::prelude::*;
use kyanite_assets::prelude::*;

#[derive(Resource, Default)]
struct ModifiedIds(Vec<u64>);

fn record_modified(mut events: MessageReader<AssetEvent<TextAsset>>, mut seen: ResMut<ModifiedIds>) {
    for event in events.read() {
        if let AssetEvent::Modified { id } = event {
            seen.0.push(id.raw());
        }
    }
}

#[test]
fn modified_file_is_reloaded_in_place() {
    let root = temp_assets_folder("hot_reload");
    write_file(&root, "dialogue/hello.txt", "Hello");
    let mut app = app_with_assets(&root, true);
    assert!(app.world().resource::<AssetServer>().is_watching_for_changes());
    app.init_resource::<ModifiedIds>();
    app.add_systems(Update, record_modified);

    let handle = app.world().resource::<AssetServer>().load::<TextAsset>("dialogue/hello.txt");
    run_until(&mut app, Duration::from_secs(10), |app| load_state(app, &handle) == LoadState::Loaded);
    let id = handle.id().unwrap().raw();

    // Let the watcher settle the events of the initial write, then change the file.
    std::thread::sleep(Duration::from_millis(100));
    write_file(&root, "dialogue/hello.txt", "Hello again");
    run_until(&mut app, Duration::from_secs(15), |app| app.world().resource::<ModifiedIds>().0.contains(&id));

    let texts = app.world().resource::<Assets<TextAsset>>();
    assert_eq!(texts.get(&handle).unwrap().text, "Hello again");
    assert_eq!(texts.len(), 1, "replaced in place, not duplicated");
    assert_eq!(handle.id().unwrap().raw(), id);
}

#[test]
fn watching_a_missing_folder_does_not_crash() {
    let root = temp_assets_folder("hot_reload_missing").join("does_not_exist");
    let mut app = app_with_assets(&root, true);
    assert!(!app.world().resource::<AssetServer>().is_watching_for_changes());
    app.update();
}
