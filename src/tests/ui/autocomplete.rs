/*
 * Copyright (c) 2026 Edmundo Carmona Antoranz
 * Released under the terms of GPLv3
 *
 * Released as part of cdmp
 */

#[cfg(test)]
mod autocomplete_tests {
    use crate::modules::Module;
    use crate::modules::root::RootModule;
    use crate::ui::autocomplete::AutocompleteItem;
    use crate::ui::autocomplete::autocomplete;
    use std::rc::Rc;

    #[test]
    fn test_empty_prompt_empty_modules() {
        let res = autocomplete(vec![], String::from(""));
        assert_eq!(res, Ok(vec!()));
    }

    #[test]
    fn test_empty_prompt_root_module() {
        let root_module = RootModule::new();
        let current_modules: Vec<Rc<dyn Module>> = vec![root_module.clone()];
        let res = autocomplete(current_modules, String::from("")).unwrap();
        assert_eq!(
            res.len(),
            root_module.get_commands().len() + root_module.get_children().len()
        ); // all root commands + children
    }

    #[test]
    fn test_fake_empty_prompt_root_module() {
        let root_module = RootModule::new();
        let current_modules: Vec<Rc<dyn Module>> = vec![root_module.clone()];
        let res = autocomplete(current_modules, String::from("   ")).unwrap();
        assert_eq!(
            res.len(),
            root_module.get_commands().len() + root_module.get_children().len()
        ); // all root commands + children
    }

    #[test]
    fn test_pl_prompt_root_module() {
        let current_modules: Vec<Rc<dyn Module>> = vec![RootModule::new()];
        let res = autocomplete(current_modules, String::from("pl")).unwrap();
        assert_eq!(
            res,
            vec!(
                AutocompleteItem::new_command("play".into()),
                AutocompleteItem::new_command("playlist".into())
            )
        );
    }

    #[test]
    fn test_p_prompt_root_module() {
        let current_modules: Vec<Rc<dyn Module>> = vec![RootModule::new()];
        let res = autocomplete(current_modules, String::from("p")).unwrap();
        assert_eq!(
            res,
            vec!(
                AutocompleteItem::new_command("pause".into()),
                AutocompleteItem::new_command("play".into()),
                AutocompleteItem::new_command("playlist".into()),
                AutocompleteItem::new_command("prev".into())
            )
        );
    }

    #[test]
    fn test_play_prompt_root_module() {
        let current_modules: Vec<Rc<dyn Module>> = vec![RootModule::new()];
        let res = autocomplete(current_modules, String::from("play")).unwrap();
        assert_eq!(
            res,
            vec!(
                AutocompleteItem::new_command("play".into()),
                AutocompleteItem::new_command("playlist".into())
            )
        );
    }

    #[test]
    fn test_playl_prompt_root_module() {
        let current_modules: Vec<Rc<dyn Module>> = vec![RootModule::new()];
        let res = autocomplete(current_modules, String::from("playl")).unwrap();
        assert_eq!(res, vec!(AutocompleteItem::new_command("playlist".into())));
    }

    #[test]
    fn test_no_autocomplete_prompt_root_module() {
        let current_modules: Vec<Rc<dyn Module>> = vec![RootModule::new()];
        let res = autocomplete(current_modules, String::from("busted")).unwrap();
        assert!(res.is_empty());
    }

    #[ignore]
    // FIXME now that we are adding paths in autocomplete, this (currently) returns local paths.... maybe if the command does not exist, we should not return any paths?
    #[test]
    fn test_pl_prompt_not_on_command_root_module() {
        let current_modules: Vec<Rc<dyn Module>> = vec![RootModule::new()];
        let res = autocomplete(current_modules, String::from("pl ")).unwrap();
        assert!(res.is_empty());
    }
}
