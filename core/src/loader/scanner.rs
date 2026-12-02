// SPDX-License-Identifier: GPL-2.0-only
//
// Sepia - A macOS file browser that sucks less
// Copyright (C) 2026 Mark King
//
// This program is free software; you can redistribute it and/or modify
// it under the terms of the GNU General Public License version 2 as
// published by the Free Software Foundation.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
// GNU General Public License for more details.
//
// You should have received a copy of the GNU General Public License along
// with this program; if not, see <https://www.gnu.org/licenses/>.

use std::io;
use std::fs;
use std::path::Path;

use crate::model::FileEntry;

/// Lists `dir`'s contents. Distinguishes "genuinely empty" from "couldn't
/// even be read" (e.g. macOS denying access to `~/.Trash` without Full
/// Disk Access granted) — the latter would otherwise look identical to an
/// empty folder.
pub fn list_dir(dir: &Path) -> io::Result<Vec<FileEntry>> {
    let mut entries: Vec<FileEntry> = fs::read_dir(dir)?
        .filter_map(|entry| entry.ok())
        .map(|entry| {
            // `DirEntry::metadata` doesn't follow symlinks (same as
            // `file_type`), so this doesn't change `is_dir`'s meaning —
            // just gets size/modified from the same stat for free.
            let metadata = entry.metadata().ok();
            let is_dir = metadata.as_ref().map(|m| m.is_dir()).unwrap_or(false);
            FileEntry {
                name: entry.file_name().to_string_lossy().into_owned(),
                is_dir,
                size: metadata.as_ref().map(|m| m.len()).unwrap_or(0),
                modified: metadata.as_ref().and_then(|m| m.modified().ok()),
            }
        })
        .collect();
    entries.sort_by(|a, b| {
        b.is_dir
            .cmp(&a.is_dir)
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });
    Ok(entries)
}
