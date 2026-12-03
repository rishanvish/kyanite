//! Checks that need no component registry: version, ids, parents, cycles.

use std::collections::HashMap;

use kyanite_core::{KyError, KyResult, codes};

use super::{SCENE_FORMAT_VERSION, SceneFile};

/// Checks the format version, that ids are non-empty and unique, that every parent exists, and
/// that parents form no cycle.
pub(crate) fn check_structure(scene: &SceneFile) -> KyResult<()> {
    let source = scene.display_source();
    if scene.format_version != SCENE_FORMAT_VERSION {
        return Err(KyError::new(
            &codes::assets::SCENE_INVALID,
            format!(
                "{source}: at `format_version`: version {} is not supported (expected {SCENE_FORMAT_VERSION})",
                scene.format_version
            ),
        )
        .with_fix(format!("Set `\"format_version\": {SCENE_FORMAT_VERSION}`.")));
    }
    let index_by_id = index_ids(scene)?;
    let parents = resolve_parents(scene, &index_by_id)?;
    check_cycles(scene, &parents)
}

fn index_ids(scene: &SceneFile) -> KyResult<HashMap<&str, usize>> {
    let source = scene.display_source();
    let mut index_by_id: HashMap<&str, usize> = HashMap::with_capacity(scene.entities.len());
    for (index, entity) in scene.entities.iter().enumerate() {
        if entity.id.trim().is_empty() {
            return Err(KyError::new(
                &codes::assets::SCENE_INVALID,
                format!("{source}: at `entities[{index}].id`: the id is empty"),
            )
            .with_fix("Give the entity a short unique id such as `\"player\"` or `\"coin_1\"`."));
        }
        if let Some(first) = index_by_id.insert(&entity.id, index) {
            return Err(KyError::new(
                &codes::assets::DUPLICATE_ENTITY_NAME,
                format!(
                    "{source}: at `entities[{index}].id`: id \"{}\" is already used by entities[{first}]",
                    entity.id
                ),
            )
            .with_fix(format!(
                "Ids must be unique in the file; rename one of them (e.g. \"{}_2\") and update `parent` references.",
                entity.id
            )));
        }
    }
    Ok(index_by_id)
}

fn resolve_parents(scene: &SceneFile, index_by_id: &HashMap<&str, usize>) -> KyResult<Vec<Option<usize>>> {
    let source = scene.display_source();
    let mut parents = Vec::with_capacity(scene.entities.len());
    for (index, entity) in scene.entities.iter().enumerate() {
        let Some(parent_id) = &entity.parent else {
            parents.push(None);
            continue;
        };
        let Some(&parent_index) = index_by_id.get(parent_id.as_str()) else {
            return Err(KyError::new(
                &codes::assets::UNKNOWN_ENTITY_REFERENCE,
                format!("{source}: at `{}.parent`: no entity has id \"{parent_id}\"", entity.label(index)),
            )
            .with_fix(format!(
                "Set `parent` to the id of an entity declared in this file ({}), or remove it for a root entity.",
                known_ids(scene)
            )));
        };
        parents.push(Some(parent_index));
    }
    Ok(parents)
}

fn check_cycles(scene: &SceneFile, parents: &[Option<usize>]) -> KyResult<()> {
    const UNVISITED: u8 = 0;
    const IN_PROGRESS: u8 = 1;
    const DONE: u8 = 2;
    let mut state = vec![UNVISITED; parents.len()];
    let mut chain = Vec::new();
    for start in 0..parents.len() {
        let mut current = Some(start);
        while let Some(index) = current {
            match state[index] {
                DONE => break,
                IN_PROGRESS => return Err(cycle_error(scene, &chain, index)),
                _ => {
                    state[index] = IN_PROGRESS;
                    chain.push(index);
                    current = parents[index];
                }
            }
        }
        for index in chain.drain(..) {
            state[index] = DONE;
        }
    }
    Ok(())
}

fn cycle_error(scene: &SceneFile, chain: &[usize], repeated: usize) -> KyError {
    let start = chain.iter().position(|&index| index == repeated).unwrap_or(0);
    let mut ids: Vec<&str> = chain[start..].iter().map(|&index| scene.entities[index].id.as_str()).collect();
    ids.push(&scene.entities[repeated].id);
    KyError::new(
        &codes::assets::UNKNOWN_ENTITY_REFERENCE,
        format!(
            "{}: at `{}.parent`: parent cycle {}",
            scene.display_source(),
            scene.entities[repeated].label(repeated),
            ids.join(" -> ")
        ),
    )
    .with_fix("An entity cannot be its own ancestor; remove or change one `parent` in the cycle.")
}

fn known_ids(scene: &SceneFile) -> String {
    const SHOWN: usize = 20;
    let mut ids: Vec<String> = scene.entities.iter().take(SHOWN).map(|e| format!("\"{}\"", e.id)).collect();
    if scene.entities.len() > SHOWN {
        ids.push(format!("... {} more", scene.entities.len() - SHOWN));
    }
    ids.join(", ")
}
