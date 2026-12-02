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

pub mod archive;
pub mod bookmarks;
pub mod email;
pub mod folder_view_state;
pub mod history;
pub mod loader;
pub mod model;
pub mod network;
pub mod open;
pub mod ops;
mod path_display;
pub mod preferences;
pub mod recent;
pub mod scripts;
pub mod starred;

pub use history::NavigationHistory;
pub use path_display::display_path;
