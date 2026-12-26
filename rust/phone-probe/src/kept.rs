//! What the program keeps in its folder beside the core's own files: what Android would keep for the app, and what a script has
//! to know about a phone after its end.

use std::collections::BTreeMap;
use std::fs::{self, DirBuilder, File, OpenOptions};
use std::io::{self, Read as _, Write as _};
use std::os::unix::fs::{DirBuilderExt as _, OpenOptionsExt as _};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use zeroize::Zeroizing;

/// The account's service for everybody who says nothing else.
const CONTROL_URL: &str = "https://rdv.cortexkit.io";

#[derive(Serialize, Deserialize)]
pub struct Kept {
    #[serde(skip)]
    folder: PathBuf,
    pub control_url: String,
    pub device_name: String,
    /// The account may have this phone on its list. From the first try to join until it's certain that it isn't there any more.
    pub maybe_listed: bool,
    /// The phone's public key, once it has joined. The core forgets it when it has to begin anew.
    pub public_key: Option<String>,
    /// The addresses that the script has named for its computers. The app itself looks for a computer only where its own list
    /// and the phone's networks lead, and that never is the computer on which this program runs.
    #[serde(default)]
    pub addresses: Vec<String>,
    /// The keys for the store, each under the name that the store got for it.
    keys: BTreeMap<String, String>,
}

impl Kept {
    /// Reads what is in the folder, or begins with nothing.
    pub fn open(folder: &Path) -> io::Result<Self> {
        DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(folder)?;
        let mut kept = match fs::read(file(folder)) {
            Ok(bytes) => serde_json::from_slice(&Zeroizing::new(bytes))
                .map_err(|_| io::Error::other("phone.json can't be read"))?,
            Err(error) if error.kind() == io::ErrorKind::NotFound => Self {
                folder: PathBuf::new(),
                control_url: CONTROL_URL.to_owned(),
                device_name: "phone-probe".to_owned(),
                maybe_listed: false,
                public_key: None,
                addresses: Vec::new(),
                keys: BTreeMap::new(),
            },
            Err(error) => return Err(error),
        };
        kept.folder = folder.to_owned();
        Ok(kept)
    }

    /// The folder for the core's own files. Nothing else may be in it.
    pub fn store(&self) -> PathBuf {
        self.folder.join("store")
    }

    /// The folder for what the app can make anew at any time, as Android gives every app one.
    pub fn cache(&self) -> PathBuf {
        self.folder.join("cache")
    }

    /// The folder for the files of messages and the photos of answers, until a computer has them.
    pub fn outgoing(&self) -> PathBuf {
        self.folder.join("outgoing")
    }

    /// The folder for the recordings of voice messages, until their words are sent.
    pub fn recordings(&self) -> PathBuf {
        self.folder.join("voice")
    }

    /// The folder for what an alert needs. None ever comes here, and the core wants one all the same.
    pub fn alerts(&self) -> PathBuf {
        self.folder.join("alerts")
    }

    /// Writes all of it, in one step: whoever is killed meanwhile has the old one.
    pub fn save(&self) -> io::Result<()> {
        let new = self.folder.join("phone.json.new");
        let text = Zeroizing::new(serde_json::to_vec(self)?);
        let mut options = OpenOptions::new();
        let mut written = (options.write(true).create(true).truncate(true))
            .mode(0o600)
            .open(&new)?;
        written.write_all(&text)?;
        written.sync_all()?;
        fs::rename(&new, file(&self.folder))?;
        File::open(&self.folder)?.sync_all()
    }

    /// What Android does with a new key of the store. Android gives it back in a form that only its own key opens. Here the name
    /// is given back under which the key lies in the file.
    pub fn wrap(&mut self, key: &[u8]) -> io::Result<Vec<u8>> {
        let name = format!("{:016x}", random()?);
        let hex = key.iter().map(|byte| format!("{byte:02x}")).collect();
        self.keys.insert(name.clone(), hex);
        self.save()?;
        Ok(name.into_bytes())
    }

    /// `None` when there's no such key any more.
    pub fn unwrap(&self, name: &[u8]) -> Option<Zeroizing<Vec<u8>>> {
        let hex = self.keys.get(std::str::from_utf8(name).ok()?)?;
        let byte = |at: usize| u8::from_str_radix(hex.get(at..at + 2)?, 16).ok();
        let bytes: Option<Vec<u8>> = (0..hex.len()).step_by(2).map(byte).collect();
        bytes.map(Zeroizing::new)
    }
}

fn file(folder: &Path) -> PathBuf {
    folder.join("phone.json")
}

/// A number that no other run gives out.
pub fn random() -> io::Result<u64> {
    let mut bytes = [0; 8];
    File::open("/dev/urandom")?.read_exact(&mut bytes)?;
    Ok(u64::from_ne_bytes(bytes))
}
