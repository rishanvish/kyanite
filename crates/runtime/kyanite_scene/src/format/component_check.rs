//! Checks that need the component registry: component names and values.

use kyanite_core::{KyError, KyResult, codes};
use kyanite_ecs::prelude::Name;

use super::SceneFile;
use super::structure_check::check_structure;
use crate::registry::{ComponentRegistry, PreparedInsert};

impl SceneFile {
    /// Checks everything [`SceneFile::from_json_str`] checks, plus every component: its name must be
    /// registered (`KY2004`, listing the registered names) and its value must match the
    /// component's schema (`KY2003`, with the JSON path). Spawning runs the same checks.
    ///
    /// ```
    /// use kyanite_scene::{ComponentRegistry, prelude::*};
    /// let mut registry = ComponentRegistry::default();
    /// registry.register::<Transform>();
    /// let text = r#"{"format_version": 1, "entities": [{"id": "a", "components": {"Transfrom": {}}}]}"#;
    /// let scene = SceneFile::from_json_str(text, "a.scene.json").unwrap();
    /// let error = scene.validate(&registry).unwrap_err();
    /// assert_eq!(error.code().to_string(), "KY2004");
    /// assert!(error.fix().contains("Transform"));
    /// ```
    pub fn validate(&self, registry: &ComponentRegistry) -> KyResult<()> {
        check_structure(self)?;
        prepare_components(self, registry).map(drop)
    }
}

/// Decodes every component of every entity, in file order. Nothing is inserted anywhere.
pub(crate) fn prepare_components(
    scene: &SceneFile,
    registry: &ComponentRegistry,
) -> KyResult<Vec<Vec<PreparedInsert>>> {
    let source = scene.display_source();
    let name_key = registry.name_of::<Name>();
    let mut prepared = Vec::with_capacity(scene.entities.len());
    for (index, entity) in scene.entities.iter().enumerate() {
        let label = entity.label(index);
        let mut inserts = Vec::with_capacity(entity.components.len());
        for (component_name, value) in &entity.components {
            let Some(registration) = registry.get(component_name) else {
                return Err(unknown_component(registry, source, &label, component_name));
            };
            if entity.name.is_some() && name_key == Some(component_name.as_str()) {
                return Err(KyError::new(
                    &codes::assets::SCENE_INVALID,
                    format!(
                        "{source}: at `{label}.components.{component_name}`: the entity also has a `name`"
                    ),
                )
                .with_fix("Keep only the entity's `name` field and remove the `Name` component."));
            }
            let insert = registration.prepare(value.clone()).map_err(|message| {
                KyError::new(
                    &codes::assets::SCENE_INVALID,
                    format!("{source}: at `{label}.components.{component_name}`: {message}"),
                )
                .with_fix(format!(
                    "Fix the `{component_name}` value; its JSON Schema is in the exported scene schema \
                     (see docs/scene-format.md)."
                ))
            })?;
            inserts.push(insert);
        }
        prepared.push(inserts);
    }
    Ok(prepared)
}

fn unknown_component(registry: &ComponentRegistry, source: &str, label: &str, name: &str) -> KyError {
    let suggestion =
        closest_name(registry, name).map(|close| format!("Did you mean `{close}`? ")).unwrap_or_default();
    let registered = if registry.is_empty() {
        "none (is `ScenePlugin` added?)".to_owned()
    } else {
        registry.sorted_names_list()
    };
    KyError::new(
        &codes::assets::UNKNOWN_COMPONENT,
        format!("{source}: at `{label}.components`: no component is registered as `{name}`"),
    )
    .with_fix(format!(
        "{suggestion}Registered components: {registered}. A game component must be registered with \
         `app.register_component::<{name}>()` in a plugin."
    ))
}

/// The registered name closest to `name` (edit distance ≤ 3), for "did you mean" hints.
fn closest_name<'a>(registry: &'a ComponentRegistry, name: &str) -> Option<&'a str> {
    registry
        .names()
        .map(|candidate| (edit_distance(&candidate.to_lowercase(), &name.to_lowercase()), candidate))
        .filter(|(distance, _)| *distance <= 3)
        .min_by_key(|(distance, _)| *distance)
        .map(|(_, candidate)| candidate)
}

fn edit_distance(left: &str, right: &str) -> usize {
    let right: Vec<char> = right.chars().collect();
    let mut previous: Vec<usize> = (0..=right.len()).collect();
    let mut current = vec![0; right.len() + 1];
    for (i, left_char) in left.chars().enumerate() {
        current[0] = i + 1;
        for (j, right_char) in right.iter().enumerate() {
            let substitution = previous[j] + usize::from(left_char != *right_char);
            current[j + 1] = substitution.min(previous[j + 1] + 1).min(current[j] + 1);
        }
        std::mem::swap(&mut previous, &mut current);
    }
    previous[right.len()]
}

#[cfg(test)]
mod tests {
    use super::edit_distance;

    #[test]
    fn distances() {
        assert_eq!(edit_distance("transform", "transfrom"), 2);
        assert_eq!(edit_distance("health", "health"), 0);
        assert_eq!(edit_distance("", "abc"), 3);
    }
}
