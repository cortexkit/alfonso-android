//! The library's own tests for stores.

use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use cortexkit_fed_client::store_rules::StoreFiles;
use phone_store::LibraryStore;

use crate::support::*;

struct Files(Folder);

impl StoreFiles for Files {
    type Store = LibraryStore;

    fn open(&self) -> Arc<LibraryStore> {
        let sent = self.0.open().sent;
        unlock(&sent);
        let clock = || {
            let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
            i64::try_from(now.as_millis()).unwrap()
        };
        Arc::new(LibraryStore::new(Arc::new(sent), Arc::new(clock)))
    }
}

fn files() -> Files {
    Files(Folder::new())
}

cortexkit_fed_client::store_tests!(ClientStore, files());
cortexkit_fed_client::store_tests!(RegistryStore, files());
cortexkit_fed_client::store_tests!(RemotePairingStore, files());
cortexkit_fed_client::store_tests!(CredentialStore, files());
