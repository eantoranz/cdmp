/*
 * Copyright (c) 2026 Edmundo Carmona Antoranz
 * Released under the terms of GPLv3
 *
 * Released as part of cdmp
 */

// tests for autocomplete
#[cfg(test)]
mod autocomplete_tests {
    use crate::CDMP;
    use crate::modules::Module;
    use crate::modules::root::RootModule;
    use std::rc::Rc;

    #[test]
    fn test_empty_prompt_empty_modules() {
        let res = CDMP::autocomplete(vec![], String::from(""));
        assert_eq!(res, Ok(vec!()));
    }

    #[test]
    fn test_empty_prompt_root_module() {
        let current_modules: Vec<Rc<dyn Module>> = vec![RootModule::new()];
        let res = CDMP::autocomplete(current_modules, String::from("")).unwrap();
        assert_eq!(res.len(), 10); // all root commands + playlist are available
    }

    #[test]
    fn test_fake_empty_prompt_root_module() {
        let current_modules: Vec<Rc<dyn Module>> = vec![RootModule::new()];
        let res = CDMP::autocomplete(current_modules, String::from("   ")).unwrap();
        assert_eq!(res.len(), 10); // all root commands + playlist are available
    }

    #[test]
    fn test_pl_prompt_root_module() {
        let current_modules: Vec<Rc<dyn Module>> = vec![RootModule::new()];
        let res = CDMP::autocomplete(current_modules, String::from("pl")).unwrap();
        assert_eq!(res, vec!("play", "playlist"));
    }

    #[test]
    fn test_p_prompt_root_module() {
        let current_modules: Vec<Rc<dyn Module>> = vec![RootModule::new()];
        let res = CDMP::autocomplete(current_modules, String::from("p")).unwrap();
        assert_eq!(res, vec!("pause", "play", "playlist", "prev"));
    }

    #[test]
    fn test_play_prompt_root_module() {
        let current_modules: Vec<Rc<dyn Module>> = vec![RootModule::new()];
        let res = CDMP::autocomplete(current_modules, String::from("play")).unwrap();
        assert_eq!(res, vec!("play", "playlist"));
    }

    #[test]
    fn test_playl_prompt_root_module() {
        let current_modules: Vec<Rc<dyn Module>> = vec![RootModule::new()];
        let res = CDMP::autocomplete(current_modules, String::from("playl")).unwrap();
        assert_eq!(res, vec!("playlist"));
    }

    #[test]
    fn test_no_autocomplete_prompt_root_module() {
        let current_modules: Vec<Rc<dyn Module>> = vec![RootModule::new()];
        let res = CDMP::autocomplete(current_modules, String::from("busted")).unwrap();
        assert!(res.is_empty());
    }

    #[test]
    fn test_pl_prompt_not_on_command_root_module() {
        let current_modules: Vec<Rc<dyn Module>> = vec![RootModule::new()];
        let res = CDMP::autocomplete(current_modules, String::from("pl ")).unwrap();
        assert!(res.is_empty());
    }
}
