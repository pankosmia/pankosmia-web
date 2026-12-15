use crate::static_vars::NET_IS_ENABLED;
use crate::structs::AppSettings;
use crate::utils::git::git_repo_path;
use crate::utils::paths::check_path_components;
use crate::utils::response::{
    not_ok_repo_dir_not_git_json_response, not_ok_repo_open_error_json_response,
    not_ok_bad_repo_json_response, not_ok_offline_json_response,
    not_ok_git_operation_error_json_response, not_ok_i18n_json_response, ok_json_response,
};
use git2::{AutotagOption, FetchOptions, RemoteUpdateFlags, Repository};
use regex::Regex;
use rocket::http::{ContentType, Status};
use rocket::response::status;
use rocket::{post, State};
use serde_json::json;
use std::path::{Components, PathBuf};
use std::sync::atomic::Ordering;

fn fast_forward(
    repo: &Repository,
    lb: &mut git2::Reference,
    rc: &git2::AnnotatedCommit,
) -> Result<(), git2::Error> {
    let name = match lb.name() {
        Ok(s) => s.to_string(),
        Err(_) => String::from_utf8_lossy(lb.name_bytes()).to_string(),
    };
    let msg = format!("Fast-Forward: Setting {} to id: {}", name, rc.id());
    // println!("{}", msg);
    lb.set_target(rc.id(), &msg)?;
    repo.set_head(&name)?;
    repo.checkout_head(Some(git2::build::CheckoutBuilder::default().force()))?;
    Ok(())
}

fn normal_merge(
    repo: &Repository,
    local: &git2::AnnotatedCommit,
    remote: &git2::AnnotatedCommit,
) -> Result<bool, git2::Error> {
    let local_tree = repo.find_commit(local.id())?.tree()?;
    let remote_tree = repo.find_commit(remote.id())?.tree()?;
    let ancestor = repo
        .find_commit(repo.merge_base(local.id(), remote.id())?)?
        .tree()?;
    let mut idx = repo.merge_trees(&ancestor, &local_tree, &remote_tree, None)?;
    if idx.has_conflicts() {
        repo.checkout_index(Some(&mut idx), None)?;
        return Ok(true);
    }
    let result_tree = repo.find_tree(idx.write_tree_to(repo)?)?;
    // now create the merge commit
    // Update index and working tree while HEAD is still the pre-merge commit (safe: keeps local edits)
    repo.checkout_tree(
        result_tree.as_object(),
        Some(git2::build::CheckoutBuilder::new().safe()),
    )?;
    let msg = format!("Merge: {} into {}", remote.id(), local.id());
    let sig = repo.signature()?;
    let local_commit = repo.find_commit(local.id())?;
    let remote_commit = repo.find_commit(remote.id())?;
    // Do our merge commit and set current branch head to that commit.
    let _merge_commit = repo.commit(
        Some("HEAD"),
        &sig,
        &sig,
        &msg,
        &result_tree,
        &[&local_commit, &remote_commit],
    )?;
    Ok(false)
}

enum MergeError {
    BranchRefNotFound(String, git2::Error),
    Git(&'static str, git2::Error),
}

/// Merges FETCH_HEAD into the current branch after a fetch
/// Returns the merge type and whether there are conflicts
fn merge_fetched(
    repo: &Repository,
    remote: &mut git2::Remote,
) -> Result<(&'static str, bool), MergeError> {
    remote
        .disconnect()
        .map_err(|e| MergeError::Git("Could not disconnect remote", e))?;
    remote
        .update_tips(
            None,
            RemoteUpdateFlags::UPDATE_FETCHHEAD,
            AutotagOption::Unspecified,
            None,
        )
        .map_err(|e| MergeError::Git("Could not update tips", e))?;
    let fetch_head_ref = repo
        .find_reference("FETCH_HEAD")
        .map_err(|e| MergeError::Git("Could not find reference FETCH_HEAD", e))?;
    let fetch_commit = repo
        .reference_to_annotated_commit(&fetch_head_ref)
        .map_err(|e| MergeError::Git("Could not find fetch commit", e))?;
    let analysis = repo
        .merge_analysis(&[&fetch_commit])
        .map_err(|e| MergeError::Git("Could not do merge analysis", e))?;
    if analysis.0.is_fast_forward() {
        let head = repo
            .head()
            .map_err(|e| MergeError::Git("Could not locate head", e))?;
        let head_branch_name = head
            .name()
            .map_err(|e| {
                MergeError::Git(
                    "Could not get branch name from head",
                    git2::Error::from_str(&e.to_string()),
                )
            })?
            .to_string();
        let mut branch_ref = repo
            .find_reference(&head_branch_name)
            .map_err(|e| MergeError::BranchRefNotFound(head_branch_name.clone(), e))?;
        fast_forward(repo, &mut branch_ref, &fetch_commit)
            .map_err(|e| MergeError::Git("Could not fast forward", e))?;
        Ok(("fast-forward", false))
    } else if analysis.0.is_normal() {
        let head = repo
            .head()
            .map_err(|e| MergeError::Git("Could not get repo head", e))?;
        let head_commit = repo
            .reference_to_annotated_commit(&head)
            .map_err(|e| MergeError::Git("Could not get reference to head", e))?;
        let has_conflicts = normal_merge(repo, &head_commit, &fetch_commit)
            .map_err(|e| MergeError::Git("Could not do normal merge", e))?;
        Ok(("normal", has_conflicts))
    } else {
        Ok(("up-to-date", false))
    }
}

/// *`POST /pull-repo/<remote_name>/<repo_path>`*
///
/// Typically mounted as **`/api/git/pull-repo/<remote_name>/<repo_path>`**
///
/// Pulls (fetches and merges) for a repo.
#[post("/pull-repo/<remote_name>/<repo_path..>")]
pub async fn pull_repo(
    state: &State<AppSettings>,
    remote_name: &str,
    repo_path: PathBuf,
) -> status::Custom<(ContentType, String)> {
    let path_components: Components<'_> = repo_path.components();
    if check_path_components(&mut path_components.clone()) {
        let repo_dir_string = state.repo_dir.lock().unwrap().clone();
        let repo_url_string = repo_path.display().to_string();
        let repo_path_string = match git_repo_path(repo_dir_string.clone(), repo_url_string.clone())
        {
            Some(s) => s,
            None => {
                return not_ok_repo_dir_not_git_json_response(
                    state,
                    Status::BadRequest,
                    vec![repo_url_string.to_string()],
                );
            }
        };
        let remote_transport_regex = match Regex::new(r"^(https?|ssh)://|git@") {
            Ok(re) => re,
            Err(e) => {
                return not_ok_git_operation_error_json_response(
                    state,
                    Status::InternalServerError,
                    vec![e.to_string()],
                )
            }
        };
        if remote_transport_regex.is_match(&remote_name) && !NET_IS_ENABLED.load(Ordering::Relaxed)
        {
            return not_ok_offline_json_response(state);
        }
        match Repository::open(&repo_path_string) {
            Ok(repo) => {
                let mut remote = match repo
                    .find_remote(remote_name)
                    .or_else(|_| repo.remote_anonymous(remote_name))
                {
                    Ok(r) => r,
                    Err(e) => {
                        return not_ok_git_operation_error_json_response(
                            state,
                            Status::BadRequest,
                            vec![format!("Could not find remote: {}", e)],
                        )
                    }
                };
                let mut fo = FetchOptions::new();
                match remote.download(&[] as &[&str], Some(&mut fo)) {
                    Ok(_) => {}
                    Err(e) => {
                        return not_ok_i18n_json_response(
                            state,
                            Status::InternalServerError,
                            "git",
                            "repo_fetch_error",
                            vec![e.to_string()],
                        )
                    }
                };
                let (merge_type, has_conflicts) = match merge_fetched(&repo, &mut remote) {
                    Ok(r) => r,
                    Err(MergeError::BranchRefNotFound(branch_name, e)) => {
                        return not_ok_i18n_json_response(
                            state,
                            Status::InternalServerError,
                            "git",
                            "branch_ref_not_found",
                            vec![branch_name, e.to_string()],
                        )
                    }
                    Err(MergeError::Git(context, e)) => {
                        return not_ok_git_operation_error_json_response(
                            state,
                            Status::InternalServerError,
                            vec![format!("{}: {}", context, e)],
                        )
                    }
                };
                /*let metadata_path =
                    format!("{}{}metadata.json", &repo_path_string, OS_SLASH,);
                std::fs::File::open(&metadata_path)
                    .expect("Could not open metadata file")
                    .set_modified(SystemTime::now())
                    .expect("Could not set timestamp of metadata file"); */
                let response_json = json!({"is_good":true, "reason":"ok", "merge_type": merge_type, "has_conflicts": has_conflicts});
                ok_json_response(response_json.to_string())
            }
            Err(e) => not_ok_repo_open_error_json_response(
                state,
                Status::InternalServerError,
                vec![e.to_string()],
            ),
        }
    } else {
        not_ok_bad_repo_json_response(state)
    }
}
