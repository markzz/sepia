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

use std::path::PathBuf;

use objc2_foundation::{NSFileManager, NSVolumeEnumerationOptions};

pub struct Volume {
    pub name: String,
    pub path: PathBuf,
}

/// Live-enumerates mounted volumes via `NSFileManager`, using Finder's own
/// display names (e.g. the boot volume's raw path is `/`, but this reports
/// "Macintosh HD" or whatever the user has actually named it).
pub fn list_volumes() -> Vec<Volume> {
    let file_manager = NSFileManager::defaultManager();
    let volumes = file_manager.mountedVolumeURLsIncludingResourceValuesForKeys_options(
        None,
        NSVolumeEnumerationOptions::SkipHiddenVolumes,
    );
    volumes
        .iter()
        .flat_map(|array| array.iter())
        .filter_map(|url| {
            let path_str = url.path()?;
            let path = PathBuf::from(path_str.to_string());
            let name = file_manager.displayNameAtPath(&path_str).to_string();
            Some(Volume { name, path })
        })
        .collect()
}
