//! The data folder of the service.

use std::path::{Path, PathBuf};

use lb_profile_schema::ProfileId;

/// Paths inside the data folder.
#[derive(Debug, Clone)]
pub struct StoreLayout {
    root: PathBuf,
    portable: bool,
}

impl StoreLayout {
    /// The layout of the data folder `root`.
    pub fn new(root: impl Into<PathBuf>) -> StoreLayout {
        StoreLayout {
            root: root.into(),
            portable: false,
        }
    }

    /// The layout of a data folder that is carried from computer to computer (ADR 0028).
    pub fn portable(root: impl Into<PathBuf>) -> StoreLayout {
        StoreLayout {
            portable: true,
            ..StoreLayout::new(root)
        }
    }

    /// Whether the folder has to open on any computer.
    pub fn is_portable(&self) -> bool {
        self.portable
    }

    /// The data folder.
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// Settings of the service.
    pub fn service_settings(&self) -> PathBuf {
        self.root.join("service.json")
    }

    /// Folder of all profiles.
    pub fn profiles(&self) -> PathBuf {
        self.root.join("profiles")
    }

    /// Folder of one profile.
    pub fn profile(&self, id: &ProfileId) -> PathBuf {
        self.profiles().join(id.0.to_string())
    }

    /// `profile.json` of a profile.
    pub fn profile_file(&self, id: &ProfileId) -> PathBuf {
        self.profile(id).join("profile.json")
    }

    /// `state.json` of a profile.
    pub fn state_file(&self, id: &ProfileId) -> PathBuf {
        self.profile(id).join("state.json")
    }

    /// The engine's profile directory of a profile.
    pub fn user_data(&self, id: &ProfileId) -> PathBuf {
        self.profile(id).join("user-data")
    }

    /// The engine host's own user data folder for a profile's runs: the start profile Chrome loads before any
    /// context and its `Local State`. Never part of the profile: the profile itself is `user_data(id)/Default`.
    pub fn host_data(&self, id: &ProfileId) -> PathBuf {
        self.root.join("host-data").join(id.0.to_string())
    }

    /// The folders of the profiles.
    pub fn folders(&self) -> PathBuf {
        self.root.join("folders.json")
    }

    /// The proxy list.
    pub fn proxies(&self) -> PathBuf {
        self.root.join("proxies.json")
    }

    /// The protected secrets.
    pub fn secrets(&self) -> PathBuf {
        self.root.join("secrets.bin")
    }

    /// Installed engines.
    pub fn engines(&self) -> PathBuf {
        self.root.join("engines")
    }

    /// The files of the program's client of the Tor network.
    pub fn tor(&self) -> PathBuf {
        self.root.join("tor")
    }

    /// The library of extension packages.
    pub fn extensions(&self) -> PathBuf {
        self.root.join("extensions")
    }

    /// The device catalogue and the GeoIP database.
    pub fn catalog(&self) -> PathBuf {
        self.root.join("catalog")
    }

    /// Google's Widevine module, one folder per version (never part of a release: the service fetches it).
    pub fn widevine(&self) -> PathBuf {
        self.components().join("WidevineCdm")
    }

    /// The Chrome Web Store's package of the extension every Google Chrome has (fetched by the service too).
    pub fn default_extension(&self) -> PathBuf {
        self.components().join("DefaultExtension")
    }

    /// The folder of everything the service fetches from Google for the engines, one folder per component.
    pub fn components(&self) -> PathBuf {
        self.root.join("components")
    }

    /// Google's TranslateKit library and language packs (never part of a release: the service fetches them).
    pub fn translate_kit(&self) -> PathBuf {
        self.components().join("TranslateKit")
    }

    /// Logs.
    pub fn logs(&self) -> PathBuf {
        self.root.join("logs")
    }
}
