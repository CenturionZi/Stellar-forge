// Copyright 2024 Stellar-K8s Contributors
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//     http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
// Copyright 2024 Stellar-K8s Contributors
// Licensed under the Apache License, Version 2.0.

use std::fmt;
use std::io;
use std::path::{Path, PathBuf};

pub const DEFAULT_Tmpfs_SIZE_BYTES: u64 = 16 * 1024 * 1024;
pub const DEFAULT_Tmpfs_MODE: u32 = 0o700;

#[derive(Debug)]
pub enum TmpfsError {
    NotAsolutePath(PathBuf),
    NotADirectory(PathBuf),
    DirectoryNotEmpty(PathBuf),
    IOError(io::Error),
    InvalidSize(u64),
    InvalidMode(u32),
    InvalidOwnership { uid: u32, gid: u32 },
}

impl fmt::Display for TmpfsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotAsolutePath(path) => write!(f, "tmpfs mount point must be absolute: {}", path.display()),
            Self::NotADirectory(path) => write!(f, "path is not a directory: {}", path.display()),
            Self::DirectoryNotEmpty(path) => write!(f, "directory is not empty: {}", path.display()),
            Self::IOError(error) => write!(f, "{error}"),
            Self::InvalidSize(size) => write!(f, "tmpfs size must be greater than zero, got {size}"),
            Self::InvalidMode(mode) => write!(f, "tmpfs mode must be between 0000 and 0777, got {mode:o}"),
            Self::InvalidOwnership { uid, gid } => write!(f, "invalid tmpfs ownership: uid={uid} gid={gid}"),
        }
    }
}

impl std::error::Error for TmpfsError {}

impl From<io::Error> for TmpfsError {
    fn from(error: io::Error) -> Self {
        Self::IOError(error)
    }
}

#[derive(Debug)]
pub struct TmpfsVolume {
    mount_point: PathBuf,
    size_bytes: u64,
    mode: u32,
    owner_uid: u32,
    owner_gid: u32,
    mounted: bool,
}

impl TmpfsVolume {
    pub fn new(
        mount_point: impl AsRef<Path>,
        size_bytes: u64,
        mode: u32,
        owner_uid: u32,
        owner_gid: u32,
    ) -> Result<Self, TmpfsError> {
        let mount_point = mount_point.as_ref().to_path_buf();
        if !mount_point.is_absolute() {
            return Err(TmpfsError::NotAsolutePath(mount_point));
        }
        if size_bytes == 0 {
            return Err(TmpfsError::InvalidSize(size_bytes));
        }
        if mode > 0o777 {
            return Err(TmpfsError::InvalidMode(mode));
        }
        if owner_uid == 0 && owner_gid == 0 {
            return Err(TmpfsError::InvalidOwnership { uid: owner_uid, gid: owner_gid });
        }
        Ok(Self {
            mount_point,
            size_bytes,
            mode,
            owner_uid,
            owner_gid,
            mounted: false,
        })
    }

    pub fn mount_point(&self) -> &Path {
        &self.mount_point
    }

    pub fn size_bytes(&self) -> u64 {
        self.size_bytes
    }

    pub fn mode(&self) -> u32 {
        self.mode
    }

    pub fn owner_uid(&self) -> u32 {
        self.owner_uid
    }

    pub fn owner_gid(&self) -> u32 {
        self.owner_gid
    }

    pub fn is_mounted(&self) -> bool {
        self.mounted
    }

    pub fn write_payload(&self, name: &str, payload: &[u8]) -> Result<PathBuf, TmpfsError> {
        if name.is_empty() || name.contains('/') || name.contains('\\') || name == "." || name == ".." {
            return Err(TmpfsError::IOError(io::Error::new(
                io::ErrorKind::InvalidInput,
                format!("invalid payload file name: {name}"),
            )));
        }
        let target = self.mount_point.join(name);
        std::fs::create_dir_all(&self.mount_point)?;
        std::fs::write(target.clone(), payload)?;
        Ok(target)
    }

    pub fn unmount(&mut self) -> Result<(), TmpfsError> {
        self.mounted = false;
        Ok(())
    }
}