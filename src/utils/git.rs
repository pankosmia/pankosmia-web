use crate::structs::PankosmiaError;
use git2::{Repository, RepositoryInitOptions};
use std::path::Path;
use crate::utils::paths::OS_SLASH;

/// Checks that
/// - directory exists
/// - that directory contains a .git directory
/// and returns the path as a String within an Option
pub(crate) fn git_repo_path(repo_dir: String, repo_url: String) -> Option<String> {
    let repo_path = format!("{}{}{}", &repo_dir, OS_SLASH, &repo_url);
    if !Path::new(&repo_path).is_dir() {
        return None;
    }
    let repo_git_path = format!("{}{}{}", &repo_path, OS_SLASH, ".git");
    if !Path::new(&repo_git_path).is_dir() {
        return None;
    }
    Some(repo_path)
}

/// Converts an error into a PankosmiaError that says what was being attempted
pub(crate) fn with_context<T, E: std::fmt::Display>(
    result: Result<T, E>,
    context: &str,
) -> Result<T, PankosmiaError> {
    result.map_err(|e| PankosmiaError(format!("{}: {}", context, e)))
}

pub(crate) fn init_repo(
    repo_dir: &String,
    branch_name: Option<String>
) -> Result<Repository, PankosmiaError> {
        // Init repo
    let final_new_branch_name = branch_name.clone().unwrap_or("main".to_string());
    let mut repo_options = RepositoryInitOptions::new();
    let repo_options2 = repo_options.initial_head(final_new_branch_name.as_str());
    let new_repo = match Repository::init_opts(&repo_dir, &repo_options2) {
        Ok(repo) => repo,
        Err(e) => {
            return Err(PankosmiaError(format!("Could not create repo: {}", e)));
        }
    };
    set_local_user(&new_repo)?;
    Ok(new_repo)
}

/// Sets user.name and user.email in the local config of a repo
pub(crate) fn set_local_user(repo: &Repository) -> Result<(), PankosmiaError> {
    let user_name = whoami::username()
        .map_err(|e| PankosmiaError(format!("Could not get user name: {}", e)))?;
    let mut config = repo
        .config()
        .map_err(|e| PankosmiaError(format!("Could not open repo config: {}", e)))?;
    config
        .set_str("user.name", user_name.as_str())
        .map_err(|e| PankosmiaError(format!("Could not set user.name: {}", e)))?;
    config
        .set_str("user.email", format!("{}@localhost", user_name).as_str())
        .map_err(|e| PankosmiaError(format!("Could not set user.email: {}", e)))?;
    Ok(())
}

pub(crate) fn add_and_commit_repo(repo: Repository, message: &String) -> Result<(), PankosmiaError> {
    let git_err = |context: &str| {
        let context = context.to_string();
        move |e: git2::Error| PankosmiaError(format!("Could not {}: {}", context, e))
    };
    let mut index = repo.index().map_err(git_err("open repo index"))?;
    index
        .add_all(&["."], git2::IndexAddOption::DEFAULT, None)
        .map_err(git_err("add files to index"))?;
    index.write().map_err(git_err("write index"))?;
    let tree_id = index.write_tree().map_err(git_err("write tree"))?;
    let tree = repo.find_tree(tree_id).map_err(git_err("find tree"))?;
    let sig = repo.signature().map_err(git_err("get signature"))?;
    // No HEAD commit yet (unborn branch) means this is the initial commit
    let parent = repo.head().ok().and_then(|head| head.peel_to_commit().ok());
    if let Some(parent_commit) = &parent {
        if parent_commit.tree_id() == tree_id {
            return Ok(());
        }
    }
    let parents: Vec<&git2::Commit> = parent.iter().collect();
    repo.commit(Some("HEAD"), &sig, &sig, message.as_str(), &tree, &parents)
        .map_err(git_err("commit"))?;
    Ok(())
}
