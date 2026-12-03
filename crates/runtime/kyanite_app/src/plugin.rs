//! Plugins: the unit of composition of an app.

use crate::App;

/// A piece of functionality added to an [`App`]: engine modules (render, physics, audio...) and
/// games are plugins.
///
/// ```
/// use kyanite_app::prelude::*;
///
/// struct CoinGamePlugin;
///
/// impl Plugin for CoinGamePlugin {
///     fn build(&self, app: &mut App) {
///         app.add_systems(Startup, spawn_coins);
///     }
/// }
///
/// fn spawn_coins(mut commands: Commands) {
///     commands.spawn(Name::new("Coin"));
/// }
///
/// let mut app = App::new();
/// app.add_plugin(CoinGamePlugin);
/// app.update();
/// ```
pub trait Plugin: 'static {
    /// Adds resources, systems and other plugins to the app.
    fn build(&self, app: &mut App);

    /// Unique name used to detect a plugin added twice. Defaults to the Rust type name.
    fn name(&self) -> &'static str {
        std::any::type_name::<Self>()
    }
}
