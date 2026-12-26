//! What the features keep, on the thread of the storage. That each stays within its limits, [`Features`](super::Features) sees to
//! before a job is made.

use phone_feature::Key;
use phone_store::{Cache, Error, KeptOfFeature, Sent};

/// Something for the storage.
pub(crate) enum FeatureJob {
    /// Keep something in `cache.db`, where the feature has room for so many bytes.
    KeepPassing(KeptOfFeature, usize),
    DropPassing(&'static str, String),
    /// Answered with [`FeatureStored::Found`].
    FindPassing(&'static str, String),
    /// Keep something in `sent.db`.
    KeepLasting(KeptOfFeature),
    DropLasting(&'static str, String),
    /// Keep something there that only this phone can read.
    KeepSealed(KeptOfFeature),
    DropSealed(&'static str, String),
}

impl FeatureJob {
    /// Whether something is lost for good when it can't be written.
    pub fn lasts(&self) -> bool {
        matches!(self, Self::KeepLasting(_) | Self::KeepSealed(_))
    }
}

/// What became of a job, if there's anything to say.
pub(crate) enum FeatureStored {
    /// `None` when nothing is kept under the key, or when it couldn't be read.
    Found(&'static str, Key, Option<Vec<u8>>),
    /// Something that lasts couldn't be written.
    NotKept(Error),
}

pub(crate) fn work(
    job: FeatureJob,
    sent: Result<&Sent, Error>,
    cache: Result<&Cache, Error>,
) -> Option<FeatureStored> {
    let done = match job {
        // What only saves a moment may be missing. A full storage shows itself at the next write of something that counts.
        FeatureJob::KeepPassing(kept, most) => {
            let _ = cache.and_then(|cache| cache.keep_for_a_feature(&kept, most));
            return None;
        }
        FeatureJob::DropPassing(feature, key) => {
            let _ = cache.and_then(|cache| cache.drop_for_a_feature(feature, &key));
            return None;
        }
        FeatureJob::FindPassing(feature, key) => {
            let value = cache.and_then(|cache| cache.kept_for_a_feature(feature, &key));
            let key = Key::passing(key);
            return Some(FeatureStored::Found(feature, key, value.unwrap_or(None)));
        }
        FeatureJob::KeepLasting(kept) => sent.and_then(|sent| sent.keep_for_a_feature(&kept)),
        FeatureJob::DropLasting(feature, key) => {
            sent.and_then(|sent| sent.drop_for_a_feature(feature, &key))
        }
        FeatureJob::KeepSealed(kept) => sent.and_then(|sent| sent.seal_for_a_feature(&kept)),
        FeatureJob::DropSealed(feature, key) => {
            sent.and_then(|sent| sent.drop_sealed_for_a_feature(feature, &key))
        }
    };
    done.err().map(FeatureStored::NotKept)
}
