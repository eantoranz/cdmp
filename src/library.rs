/*
 * Copyright (c) 2026 Edmundo Carmona Antoranz
 * Released under the terms of GPLv3
 *
 * Released as part of cdmp
 */
use crate::player::CdmpTrack;
use log::error;
use std::fs;
use std::fs::metadata;

struct LibraryDirectory {
    directory: String,
    files: Vec<CdmpTrack>,
}

impl LibraryDirectory {
    fn new(directory: String) -> Result<LibraryDirectory, String> {
        let exists = fs::exists(directory.clone()).or_else(|e| Err(e.to_string()))?;
        if !exists {
            return Err(format!("CDMP directory does not exist: {}", directory));
        };
        let metadata = metadata(directory.clone()).or_else(|e| Err(e.to_string()))?;
        if !metadata.is_dir() {
            return Err(format!("{} is not a directory", directory));
        };

        let mut library_directory = LibraryDirectory {
            directory,
            files: vec![],
        };

        library_directory.load_files().unwrap_or_default();

        // load files from the directory
        Ok(library_directory)
    }

    fn load_files(&mut self) -> Result<(), String> {
        self.load_files_from_dir(self.directory.clone())
    }

    fn load_files_from_dir(&mut self, directory: String) -> Result<(), String> {
        let dir_entries = fs::read_dir(directory.clone()).or_else(|e| Err(e.to_string()))?;
        for dir_entry in dir_entries {
            match dir_entry {
                Ok(dir_entry) => {
                    let path = dir_entry.path().display().to_string();
                    if let Ok(metadata) = dir_entry.metadata() {
                        if metadata.is_dir() {
                            // need to go recursively
                            self.load_files_from_dir(path).unwrap_or_default()
                        } else {
                            // if it is a music file, we load it, otherwise, it does not matter
                            if let Ok(cdmp_file) = CdmpTrack::new(path) {
                                self.files.push(cdmp_file);
                            };
                        }
                    }
                }
                Err(e) => {
                    error!("Error reading path from directory {}: {}", directory, e);
                }
            }
        }

        Ok(())
    }

    // params are already lowercased
    fn search(&self, params: Vec<String>) -> Vec<CdmpTrack> {
        self.files
            .iter()
            .filter(|track| {
                let values = vec![
                    track.artist.clone(),
                    track.title.clone(),
                    track.album.clone(),
                ];
                values.iter().any(|value| {
                    value
                        .clone()
                        .filter(|value| {
                            params
                                .iter()
                                .any(|param| value.to_lowercase().contains(param))
                        })
                        .is_some()
                })
            })
            .map(|it| it.clone())
            .collect::<Vec<CdmpTrack>>()
    }
}

pub struct Library {
    directories: Vec<LibraryDirectory>,
}

impl Library {
    pub fn new() -> Library {
        Library {
            directories: vec![],
        }
    }

    pub fn add_directory(&mut self, directory: String) -> Result<(), String> {
        LibraryDirectory::new(directory).and_then(|dir| Ok(self.directories.push(dir)))
    }

    pub fn remove_directory(&mut self, directory: String) {
        if let Some(position) = self
            .directories
            .iter()
            .position(|dir| dir.directory == directory)
        {
            self.directories.remove(position);
        }
    }

    pub fn len(&self) -> usize {
        self.directories.iter().map(|d| d.files.len()).sum()
    }

    pub fn search(&self, params: Vec<String>) -> Vec<CdmpTrack> {
        let params = params.iter().map(|p| p.to_lowercase()).collect::<Vec<_>>();
        let mut res: Vec<CdmpTrack> = self
            .directories
            .iter()
            .map(|dir| dir.search(params.clone()))
            .flatten()
            .collect();
        res.sort_by_key(|it| it.filename.clone());
        res
    }
}
