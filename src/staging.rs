//! Somewhere to write a file whole before it takes the place of whatever is at
//! its path. DESIGN.md §7.
//!
//! The file is written beside the destination under a hidden name and renamed
//! over it.
//
// Author: David M. Anderson
// Built with AI assistance (Claude, Anthropic)

use std::io;
use std::path::{Path, PathBuf};

/// A file being written for `destination`, removed again unless finished.
pub(crate) struct Staging {
    path: PathBuf,
    destination: PathBuf,
    finished: bool,
}

impl Staging {
    pub(crate) fn for_destination(destination: &Path) -> Self {
        let name = destination.file_name().map_or_else(|| "export".into(), |n| n.to_string_lossy().into_owned());
        let path = destination.with_file_name(format!(".{name}.part"));
        Self { path, destination: destination.to_owned(), finished: false }
    }

    /// Where to write.
    pub(crate) fn path(&self) -> &Path {
        &self.path
    }

    /// Put what was written in the destination's place.
    pub(crate) fn finish(mut self) -> io::Result<()> {
        std::fs::rename(&self.path, &self.destination)?;
        self.finished = true;
        Ok(())
    }
}

impl Drop for Staging {
    fn drop(&mut self) {
        if !self.finished {
            let _ = std::fs::remove_file(&self.path);
        }
    }
}
