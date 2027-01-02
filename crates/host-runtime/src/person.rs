//! A host under a user of its own, which has no key.

use crate::connection_file::KEY_LEN;

/// What a host without a key publishes in its place. It proves nothing, and no client goes by it.
pub(crate) const NO_KEY: [u8; KEY_LEN] = [0; KEY_LEN];
