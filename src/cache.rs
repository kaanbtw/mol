//! Cache of compiled test mains.
//!
//! The key covers source bytes, compiler identity, flags and platform. A sidecar
//! stores the key and a hash of the object bytes. A truncated or swapped file
//! fails that check and is compiled again. Writes use a lock file plus rename.

use std::fs::{self, File, OpenOptions};
use std::io::{Read, Write};
use std::os::unix::io::AsRawFd;
use std::path::{Path, PathBuf};

use crate::util::{hex_encode, is_object_file, sha256};

extern "C" {
    fn flock(fd: i32, op: i32) -> i32;
}
const LOCK_EX: i32 = 2;
const LOCK_UN: i32 = 8;

pub struct Cache {
    dir: PathBuf,
}

impl Cache {
    pub fn new(data_dir: &Path) -> Self {
        let dir = data_dir.join("cache");
        let _ = fs::create_dir_all(&dir);
        Self { dir }
    }

    pub fn clear(data_dir: &Path) -> std::io::Result<()> {
        let dir = data_dir.join("cache");
        if dir.exists() {
            fs::remove_dir_all(&dir)?;
        }
        fs::create_dir_all(&dir)?;
        Ok(())
    }

    pub fn key(parts: &[&[u8]]) -> String {
        let mut buf = Vec::new();
        for (i, p) in parts.iter().enumerate() {
            if i > 0 {
                buf.push(0);
            }
            buf.extend_from_slice(p);
        }
        hex_encode(&sha256(&buf))
    }

    /// Return a valid object path, or `None` when the entry is missing or corrupt.
    pub fn lookup(&self, key: &str) -> Option<PathBuf> {
        let obj = self.dir.join(format!("{key}.o"));
        let side = self.dir.join(format!("{key}.meta"));
        let bytes = fs::read(&obj).ok()?;
        let meta = fs::read_to_string(&side).ok()?;
        if !valid_meta(&meta, key, &bytes) {
            let _ = fs::remove_file(&obj);
            let _ = fs::remove_file(&side);
            return None;
        }
        Some(obj)
    }

    pub fn store(&self, key: &str, bytes: &[u8]) -> std::io::Result<PathBuf> {
        fs::create_dir_all(&self.dir)?;
        let lock_path = self.dir.join(format!("{key}.lock"));
        let lock = OpenOptions::new()
            .create(true)
            .truncate(true)
            .read(true)
            .write(true)
            .open(&lock_path)?;
        unsafe {
            flock(lock.as_raw_fd(), LOCK_EX);
        }
        let result = (|| {
            if let Some(p) = self.lookup(key) {
                return Ok(p);
            }
            let obj = self.dir.join(format!("{key}.o"));
            let side = self.dir.join(format!("{key}.meta"));
            let tmp_obj = self.dir.join(format!("{key}.o.partial"));
            let tmp_side = self.dir.join(format!("{key}.meta.partial"));
            {
                let mut f = File::create(&tmp_obj)?;
                f.write_all(bytes)?;
                f.sync_all()?;
            }
            let hash = hex_encode(&sha256(bytes));
            fs::write(&tmp_side, format!("v1\n{key}\n{hash}\n"))?;
            fs::rename(&tmp_obj, &obj)?;
            fs::rename(&tmp_side, &side)?;
            Ok(obj)
        })();
        unsafe {
            flock(lock.as_raw_fd(), LOCK_UN);
        }
        result
    }

    pub fn invalidate(&self, key: &str) {
        let _ = fs::remove_file(self.dir.join(format!("{key}.o")));
        let _ = fs::remove_file(self.dir.join(format!("{key}.meta")));
    }
}

fn valid_meta(meta: &str, key: &str, bytes: &[u8]) -> bool {
    let mut lines = meta.lines();
    if lines.next() != Some("v1") {
        return false;
    }
    if lines.next() != Some(key) {
        return false;
    }
    let Some(hash) = lines.next() else {
        return false;
    };
    if hash != hex_encode(&sha256(bytes)) {
        return false;
    }
    is_object_file(bytes)
}

/// Read whatever was stored and report whether it should be trusted.
pub fn debug_valid(meta: &str, key: &str, bytes: &[u8]) -> bool {
    valid_meta(meta, key, bytes)
}

pub fn read_cached_bytes(path: &Path) -> Option<Vec<u8>> {
    let mut f = File::open(path).ok()?;
    let mut b = Vec::new();
    f.read_to_end(&mut b).ok()?;
    Some(b)
}
