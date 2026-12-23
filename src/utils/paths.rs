use std::collections::HashSet;
use std::env;
use std::path::{Components, Path};
use std::sync::LazyLock;
use home::home_dir;
use regex::Regex;

pub(crate) const OS_SLASH: &str = if cfg!(windows) { "\\" } else { "/" };

pub(crate) fn maybe_os_quoted_path_str(s: String) -> String {
    match env::consts::OS {
        "windows" => s.replace("\\", "\\\\").replace("/", "\\\\"),
        _ => s,
    }
}

static FORBIDDEN_PATH_CHARS: LazyLock<HashSet<char>> =
    LazyLock::new(|| "~/\\&*+| ?#%{}<>$!'\":;`=".chars().collect());

pub(crate) fn contains_forbidden_path_string(s: &str) -> bool {
    s.contains("..") || s.chars().any(|c| FORBIDDEN_PATH_CHARS.contains(&c))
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
        let path_string = match path_component.as_os_str().to_str() {
            Some(s) => s.to_string(),
            None => return false,
        };
        if path_string.starts_with(".") {
            return false;
        }
        if contains_forbidden_path_string(&path_string) {
            ret = false;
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
        let path_string = match path_component.as_os_str().to_str() {
            Some(s) => s.to_string(),
            None => return false,
        };
        if (path_n < 2) && (path_string != "_local_".to_string()) {
            return false;
        }
        if path_string.starts_with(".") {
            return false;
        }
        if contains_forbidden_path_string(&path_string) {
            ret = false;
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
        if contains_forbidden_path_string(&path_string_part) {
            ret = false;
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
    let path_string_parts = truncated_path_string.split(OS_SLASH);
    let mut ret = true;
    for path_string_part in path_string_parts {
        if path_string_part.len() < 1 {
            return false;
        }
        if contains_forbidden_path_string(&path_string_part) {
            ret = false;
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
    format!("{}{}app_setup.json", working_dir, OS_SLASH)
}

pub(crate) fn source_local_setup_path (app_resources_dir: &String) -> String {
    format!("{}{}setup{}local_setup.json", app_resources_dir, OS_SLASH, OS_SLASH)
}

pub(crate) fn app_state_path (working_dir: &String) -> String {
    format!("{}{}app_state.json", working_dir, OS_SLASH)
}

pub(crate) fn client_settings_dir_path (working_dir: &String) -> String {
    format!("{}{}client_settings", working_dir, OS_SLASH)
}

pub(crate) fn user_settings_path (working_dir: &String) -> String {
    format!("{}{}user_settings.json", working_dir, OS_SLASH)
}

pub(crate) fn webfonts_path (working_dir: &String) -> String {
    format!("{}{}webfonts", working_dir, OS_SLASH)
}

pub(crate) fn source_webfonts_path(app_resources_dir: &String) -> String {
    format!("{}{}webfonts", app_resources_dir, OS_SLASH)
}

pub(crate) fn source_app_resources_path(app_resources_dir: &String) -> String {
    format!("{}{}app_resources{}", app_resources_dir, OS_SLASH, OS_SLASH)
}

pub(crate) fn metadata_schema_path(app_resources_dir: &String) -> String {
    format!(
        "{}schema{}scripture_burrito_metadata_schema{}source_metadata.schema.json",
        source_app_resources_path(app_resources_dir),
        OS_SLASH,
        OS_SLASH
    )
}

pub(crate) fn i18n_path(working_dir: &str) -> String {
    format!("{}{}i18n.json", working_dir, OS_SLASH)
}

pub(crate) fn repo_metadata_path(repo_path: &str) -> String {
    format!("{}{}metadata.json", repo_path, OS_SLASH)
}

pub(crate) fn repo_ingredients_dir(repo_path: &str) -> String {
    format!("{}{}ingredients", repo_path, OS_SLASH)
}

pub(crate) fn repo_ingredient_path(repo_path: &str, ingredient_path: &str) -> String {
    format!("{}{}{}", repo_ingredients_dir(repo_path), OS_SLASH, ingredient_path)
}

pub(crate) fn repo_plan_path(repo_path: &str) -> String {
    repo_ingredient_path(repo_path, "plan.json")
}

pub(crate) fn repo_spec_path(repo_path: &str) -> String {
    repo_ingredient_path(repo_path, "spec.json")
}

pub(crate) fn join_path(parts: &[&str]) -> String {
    parts.join(OS_SLASH)
}

pub(crate) fn repo_full_path(repo_dir: &str, repo_path: &Path) -> String {
    join_path(&[repo_dir, &repo_path.display().to_string()])
}

pub(crate) fn client_build_path(client_path: &str) -> String {
    join_path(&[client_path, "build"])
}

pub(crate) fn versification_template_path(app_resources_dir: &str, versification_name: &str) -> String {
    join_path(&[
        app_resources_dir,
        "templates",
        "content_templates",
        "vrs",
        &format!("{}.json", versification_name),
    ])
}

pub(crate) fn obs_template_metadata_path(app_resources_dir: &str) -> String {
    join_path(&[
        app_resources_dir,
        "templates",
        "content_templates",
        "text_stories",
        "metadata.json",
    ])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repo_path_helpers_join_with_os_slash() {
        let s = OS_SLASH;
        assert_eq!(repo_metadata_path("r"), format!("r{}metadata.json", s));
        assert_eq!(repo_ingredients_dir("r"), format!("r{}ingredients", s));
        assert_eq!(repo_ingredient_path("r", "a.usfm"), format!("r{}ingredients{}a.usfm", s, s));
        assert_eq!(repo_ingredient_path("r", ""), format!("r{}ingredients{}", s, s));
        assert_eq!(repo_plan_path("r"), format!("r{}ingredients{}plan.json", s, s));
        assert_eq!(repo_spec_path("r"), format!("r{}ingredients{}spec.json", s, s));
        assert_eq!(join_path(&["a", "b", "c"]), format!("a{}b{}c", s, s));
        assert_eq!(repo_full_path("d", Path::new("x/y/z")), format!("d{}x/y/z", s));
        assert_eq!(client_build_path("c"), format!("c{}build", s));
        assert_eq!(
            versification_template_path("a", "eng"),
            format!("a{}templates{}content_templates{}vrs{}eng.json", s, s, s, s)
        );
    }
}
