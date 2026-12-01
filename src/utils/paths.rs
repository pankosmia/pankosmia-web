use std::env;
use std::path::{Components};
use home::home_dir;
use regex::Regex;

pub(crate) fn os_slash_str() -> &'static str {
    match env::consts::OS {
        "windows" => "\\",
        _ => "/",
    }
}

pub(crate) fn maybe_os_quoted_path_str(s: String) -> String {
    match env::consts::OS {
        "windows" => s.replace("\\", "\\\\").replace("/", "\\\\"),
        _ => s,
    }
}

pub(crate) fn forbidden_path_strings() -> Vec<String> {
    Vec::from([
        "..".to_string(),
        "~".to_string(),
        "/".to_string(),
        "\\".to_string(),
        "&".to_string(),
        "*".to_string(),
        "+".to_string(),
        "|".to_string(),
        " ".to_string(),
        "?".to_string(),
        "#".to_string(),
        "%".to_string(),
        "{".to_string(),
        "}".to_string(),
        "<".to_string(),
        ">".to_string(),
        "$".to_string(),
        "!".to_string(),
        "'".to_string(),
        "\"".to_string(),
        ":".to_string(),
        ";".to_string(),
        "`".to_string(),
        "=".to_string(),
    ])
}

pub(crate) fn check_path_components(path_components: &mut Components<'_>) -> bool {
    check_path_components1(path_components, 3)
}

pub(crate) fn check_path_components1(path_components: &mut Components<'_>, min_length: usize) -> bool {
    let mut ret = true;
    if path_components.clone().collect::<Vec<_>>().len() < min_length {
        return false;
    }
    for path_component in path_components {
        let path_string = path_component
            .clone()
            .as_os_str()
            .to_str()
            .unwrap()
            .to_string();
        if path_string.starts_with(".") {
            return false;
        }
        for forbidden_string in forbidden_path_strings() {
            if path_string.contains(&forbidden_string) {
                ret = false;
                break;
            }
        }
    }
    ret
}
pub(crate) fn check_local_path_components(path_components: &mut Components<'_>) -> bool {
    let mut ret = true;
    if path_components.clone().collect::<Vec<_>>().len() < 3 {
        return false;
    }
    let mut path_n = 0;
    for path_component in path_components {
        let path_string = path_component
            .clone()
            .as_os_str()
            .to_str()
            .unwrap()
            .to_string();
        if (path_n < 2) && (path_string != "_local_".to_string()) {
            return false;
        }
        if path_string.starts_with(".") {
            return false;
        }
        for forbidden_string in forbidden_path_strings() {
            if path_string.contains(&forbidden_string) {
                ret = false;
                break;
            }
        }
        path_n += 1;
    }
    ret
}
pub(crate) fn check_path_string_components(path_string: String) -> bool {
    if path_string.len() == 0 {
        return false;
    }
    check_dir_path_string_components(path_string)
}

pub(crate) fn check_dir_path_string_components(path_string: String) -> bool {
    if path_string.len() == 0 {
        return true;
    }
    if path_string.starts_with("/") {
        return false;
    }
    let path_string_parts = path_string.split("/");
    let mut ret = true;
    for path_string_part in path_string_parts {
        if path_string_part.len() < 1 {
            return false;
        }
        if path_string_part.starts_with(".") {
            return false;
        }
        for forbidden_string in forbidden_path_strings() {
            if path_string_part.contains(&forbidden_string) {
                ret = false;
                break;
            }
        }
    }
    ret
}

pub(crate) fn check_sys_path_string_components(path_string: String) -> bool {
    if path_string.len() == 0 {
        return true;
    }
    let re = Regex::new(r"^[A-Z]:[\\]+").unwrap();
    let truncated_path_string = re.replace(&path_string, "");
    let path_string_parts = truncated_path_string.split(os_slash_str());
    let mut ret = true;
    for path_string_part in path_string_parts {
        if path_string_part.len() < 1 {
            return false;
        }
        for forbidden_string in forbidden_path_strings() {
            if path_string_part.contains(&forbidden_string) {
                ret = false;
                break;
            }
        }
    }
    ret
}

pub(crate) fn home_dir_string() -> String {
    home_dir()
        .unwrap()
        .as_os_str()
        .to_str()
        .unwrap()
        .to_string()
}

pub(crate) fn app_setup_path (working_dir: &String) -> String {
    format!("{}{}app_setup.json", working_dir, os_slash_str())
}

pub(crate) fn source_local_setup_path (app_resources_dir: &String) -> String {
    format!("{}{}setup{}local_setup.json", app_resources_dir, os_slash_str(), os_slash_str())
}

pub(crate) fn app_state_path (working_dir: &String) -> String {
    format!("{}{}app_state.json", working_dir, os_slash_str())
}

pub(crate) fn client_settings_dir_path (working_dir: &String) -> String {
    format!("{}{}client_settings", working_dir, os_slash_str())
}

pub(crate) fn user_settings_path (working_dir: &String) -> String {
    format!("{}{}user_settings.json", working_dir, os_slash_str())
}

pub(crate) fn webfonts_path (working_dir: &String) -> String {
    format!("{}{}webfonts", working_dir, os_slash_str())
}

pub(crate) fn source_webfonts_path(app_resources_dir: &String) -> String {
    format!("{}{}webfonts", app_resources_dir, os_slash_str())
}

pub(crate) fn source_app_resources_path(app_resources_dir: &String) -> String {
    format!("{}{}app_resources{}", app_resources_dir, os_slash_str(), os_slash_str())
}

pub(crate) fn i18n_path(working_dir: &str) -> String {
    format!("{}{}i18n.json", working_dir, os_slash_str())
}

pub(crate) fn repo_metadata_path(repo_path: &str) -> String {
    format!("{}{}metadata.json", repo_path, os_slash_str())
}

pub(crate) fn repo_ingredients_dir(repo_path: &str) -> String {
    format!("{}{}ingredients", repo_path, os_slash_str())
}

pub(crate) fn repo_ingredient_path(repo_path: &str, ingredient_path: &str) -> String {
    format!("{}{}{}", repo_ingredients_dir(repo_path), os_slash_str(), ingredient_path)
}

pub(crate) fn repo_plan_path(repo_path: &str) -> String {
    repo_ingredient_path(repo_path, "plan.json")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repo_path_helpers_join_with_os_slash() {
        let s = os_slash_str();
        assert_eq!(repo_metadata_path("r"), format!("r{}metadata.json", s));
        assert_eq!(repo_ingredients_dir("r"), format!("r{}ingredients", s));
        assert_eq!(repo_ingredient_path("r", "a.usfm"), format!("r{}ingredients{}a.usfm", s, s));
        assert_eq!(repo_ingredient_path("r", ""), format!("r{}ingredients{}", s, s));
        assert_eq!(repo_plan_path("r"), format!("r{}ingredients{}plan.json", s, s));
    }
}
