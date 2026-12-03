//! Engine areas, each owning a range of 1000 error codes.

/// The engine area an error code belongs to. The thousands digit of a code selects its domain.
///
/// | Range       | Domain                      |
/// |-------------|-----------------------------|
/// | `KY0xxx`    | [`ErrorDomain::Core`]       |
/// | `KY1xxx`    | [`ErrorDomain::Project`]    |
/// | `KY2xxx`    | [`ErrorDomain::Assets`]     |
/// | `KY3xxx`    | [`ErrorDomain::Gameplay`]   |
/// | `KY4xxx`    | [`ErrorDomain::Render`]     |
/// | `KY5xxx`    | [`ErrorDomain::Xr`]         |
/// | `KY6xxx`    | [`ErrorDomain::Audio`]      |
/// | `KY7xxx`    | [`ErrorDomain::Network`]    |
/// | `KY8xxx`    | [`ErrorDomain::Build`]      |
/// | `KY9xxx`    | [`ErrorDomain::Editor`]     |
///
/// ```
/// use kyanite_core::ErrorDomain;
/// assert_eq!(ErrorDomain::Render.first_code_number(), 4000);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ErrorDomain {
    /// Engine internals, configuration, I/O shared by every area.
    Core,
    /// Game project layout, `kyanite.toml`, CLI usage.
    Project,
    /// Asset loading, scene and prefab files.
    Assets,
    /// ECS, app loop, plugins, gameplay API.
    Gameplay,
    /// GPU, renderer, meshes, materials.
    Render,
    /// OpenXR, headsets, controllers.
    Xr,
    /// Audio playback, microphone capture, voice chat.
    Audio,
    /// Transport, connections, dedicated server.
    Network,
    /// Packaging for desktop and Android VR.
    Build,
    /// Desktop editor.
    Editor,
}

impl ErrorDomain {
    /// Every domain, in code order.
    pub const ALL: [ErrorDomain; 10] = [
        ErrorDomain::Core,
        ErrorDomain::Project,
        ErrorDomain::Assets,
        ErrorDomain::Gameplay,
        ErrorDomain::Render,
        ErrorDomain::Xr,
        ErrorDomain::Audio,
        ErrorDomain::Network,
        ErrorDomain::Build,
        ErrorDomain::Editor,
    ];

    pub(crate) const fn from_thousands(thousands: u16) -> Self {
        match thousands {
            0 => ErrorDomain::Core,
            1 => ErrorDomain::Project,
            2 => ErrorDomain::Assets,
            3 => ErrorDomain::Gameplay,
            4 => ErrorDomain::Render,
            5 => ErrorDomain::Xr,
            6 => ErrorDomain::Audio,
            7 => ErrorDomain::Network,
            8 => ErrorDomain::Build,
            _ => ErrorDomain::Editor,
        }
    }

    /// Returns the first code number of the domain's range (`4000` for render).
    ///
    /// ```
    /// assert_eq!(kyanite_core::ErrorDomain::Core.first_code_number(), 0);
    /// ```
    pub const fn first_code_number(self) -> u16 {
        match self {
            ErrorDomain::Core => 0,
            ErrorDomain::Project => 1000,
            ErrorDomain::Assets => 2000,
            ErrorDomain::Gameplay => 3000,
            ErrorDomain::Render => 4000,
            ErrorDomain::Xr => 5000,
            ErrorDomain::Audio => 6000,
            ErrorDomain::Network => 7000,
            ErrorDomain::Build => 8000,
            ErrorDomain::Editor => 9000,
        }
    }
}
