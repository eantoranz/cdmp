/*
 * Copyright (c) 2026 Edmundo Carmona Antoranz
 * Released under the terms of GPLv3
 *
 * Released as part of cdmp
 */
use crate::modules::Module;
use glob::glob;
use std::fs;
use std::rc::Rc;

#[derive(Debug, PartialEq)]
pub struct AutocompleteItem {
    pub name: String,
    pub is_from_fs: bool,
    pub is_directory: bool,
}

impl AutocompleteItem {
    pub fn new_command(name: String) -> Self {
        AutocompleteItem {
            name,
            is_from_fs: false,
            is_directory: false,
        }
    }

    pub fn new_fs_item(path: String, is_directory: bool) -> Self {
        AutocompleteItem {
            name: path,
            is_from_fs: true,
            is_directory,
        }
    }
}

pub fn autocomplete(
    current_modules: Vec<Rc<dyn Module>>,
    prompt: String,
) -> Result<Vec<AutocompleteItem>, String> {
    // first catches to avoid easy problems
    if current_modules.is_empty() {
        // this should not happen but just in case
        return Ok(vec![]);
    }
    let trimmed_prompt = prompt.trim();
    // do we have a command already
    let pieces = shellwords::split(&trimmed_prompt).or_else(|err| Err(err.to_string()))?;
    // do we have at least a command?
    let mut res: Vec<AutocompleteItem> = vec![];
    if pieces.is_empty() || pieces.len() == 1 && prompt.chars().last().unwrap() != ' ' {
        // writing the command
        let command_piece = match pieces.is_empty() {
            true => "",
            false => pieces[0].as_str(),
        };
        // we are on the command.... let's see what are the current options
        for module in current_modules.iter().rev() {
            // commands going backwards
            for command in module.get_commands() {
                if command.get_keyword().starts_with(command_piece) {
                    // this is a possibility
                    res.push(AutocompleteItem::new_command(
                        command.get_keyword().to_string(),
                    ));
                }
            }
        }
        // let's also add the children modules of the current module
        for child_module in current_modules.iter().last().unwrap().get_children() {
            if child_module.get_name().starts_with(command_piece) {
                res.push(AutocompleteItem::new_command(
                    child_module.get_name().to_string(),
                ));
            }
        }
    } else {
        /*
         * if the user has not written anything
         *   list items in "." (current directory)
         *   if there is a single item
         *     we use it to autocomplete
         *   else
         *     list them all as-is (might have a common root, base is "")
         * else if what the user wrote ends in /
         *   list items in the path
         *   if there is a single item
         *     we use it to autocomplete
         *   else
         *     list them all as-is (might have a common root)
         * else
         *   list items that match the pattern 'last-argument*'
         *   if there is a single item matching
         *     use it to autocomplete
         *   else
         *     list them all as-is (might have a common root)
         */

        if prompt.chars().last().unwrap() == ' ' {
            // user has not written anything
            if let Ok(read_dir) = fs::read_dir(".") {
                for item in read_dir {
                    if let Ok(item) = item {
                        let path = item
                            .path()
                            .display()
                            .to_string()
                            .strip_prefix("./")
                            .unwrap()
                            .to_string();
                        let metadata = fs::metadata(path.clone()).unwrap();
                        res.push(AutocompleteItem::new_fs_item(path, metadata.is_dir()));
                    }
                }
            }
        } else {
            let last_piece = pieces.last().unwrap();
            if last_piece.ends_with('/') {
                if let Ok(read_dir) = fs::read_dir(last_piece) {
                    for item in read_dir {
                        if let Ok(item) = item {
                            let metadata = fs::metadata(item.path()).unwrap();
                            res.push(AutocompleteItem::new_fs_item(
                                item.path().display().to_string(),
                                metadata.is_dir(),
                            ));
                        }
                    }
                }
            } else {
                // let's do some globbing
                if let Ok(glob_result) = glob(format!("{}*", last_piece).as_str()) {
                    for entry in glob_result {
                        if let Ok(path) = entry {
                            let path = path.display().to_string();
                            let metadata = fs::metadata(path.clone()).unwrap();
                            res.push(AutocompleteItem::new_fs_item(path, metadata.is_dir()));
                        }
                    }
                }
            }
        }
    }
    res.sort_by_key(|item| item.name.clone());
    Ok(res)
}
