//! Invariants of the error-code catalog.

use std::collections::HashSet;

use kyanite_core::{ErrorDomain, codes};

#[test]
fn codes_are_unique() {
    let mut seen = HashSet::new();
    for info in codes::all() {
        assert!(seen.insert(info.code), "duplicate error code {}", info.code);
    }
}

#[test]
fn codes_live_in_their_domain_file() {
    let tables: [(ErrorDomain, &[&kyanite_core::ErrorInfo]); 10] = [
        (ErrorDomain::Core, codes::core::ALL),
        (ErrorDomain::Project, codes::project::ALL),
        (ErrorDomain::Assets, codes::assets::ALL),
        (ErrorDomain::Gameplay, codes::gameplay::ALL),
        (ErrorDomain::Render, codes::render::ALL),
        (ErrorDomain::Xr, codes::xr::ALL),
        (ErrorDomain::Audio, codes::audio::ALL),
        (ErrorDomain::Network, codes::network::ALL),
        (ErrorDomain::Build, codes::build::ALL),
        (ErrorDomain::Editor, codes::editor::ALL),
    ];
    for (domain, table) in tables {
        for info in table {
            assert_eq!(info.code.domain(), domain, "{} is not in the {domain:?} range", info.code);
        }
    }
}

#[test]
fn every_entry_has_title_and_fix() {
    for info in codes::all() {
        assert!(!info.title.is_empty() && !info.title.ends_with('.'), "{}: bad title", info.code);
        assert!(info.fix.len() > 10, "{}: fix too short", info.code);
    }
}
