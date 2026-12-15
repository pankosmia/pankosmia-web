use crate::structs::AppSettings;
use crate::structs::PankosmiaError;
use crate::utils::git::{git_repo_path, with_context};
use crate::utils::paths::check_path_components;
use crate::utils::response::{
    not_ok_bad_repo_json_response, not_ok_git_operation_error_json_response, not_ok_repo_dir_not_git_json_response,
    not_ok_repo_open_error_json_response, ok_json_response,
};
use git2::{ObjectType, Repository, Time};
use rocket::http::{ContentType, Status};
use rocket::response::status;
use rocket::serde::Serialize;
use rocket::{get, State};
use std::path::{Components, PathBuf};

fn print_time(time: &Time) -> Result<String, PankosmiaError> {
    let offset = time.offset_minutes();
    let (hours, minutes) = (offset / 60, offset % 60);
    let dt = with_context(
        time::OffsetDateTime::from_unix_timestamp(time.seconds()),
        "Invalid commit timestamp",
    )?;
    let utc_offset = with_context(
        time::UtcOffset::from_hms(hours as i8, minutes as i8, 0),
        "Invalid commit time offset",
    )?;
    let dto = dt.to_offset(utc_offset);
    let format = with_context(
        time::format_description::parse_borrowed::<1>("[weekday repr:short] [month repr:short] [day padding:space] [hour]:[minute]:[second] [year] [offset_hour sign:mandatory][offset_minute]"),
        "Invalid time format",
    )?;
    with_context(dto.format(&format), "Could not format commit time")
}

#[derive(Serialize)]
struct CommitJson {
    id: String,
    author: String,
    date: String,
    epoch: i64,
    message: String,
}

fn collect_log(repo: &Repository) -> Result<Vec<CommitJson>, PankosmiaError> {
    let mut revwalk = with_context(repo.revwalk(), "Could not revwalk repository")?;
    with_context(revwalk.set_sorting(git2::Sort::TIME), "Could not set sorting")?;
    let head = match repo.head() {
        Ok(h) => h,
        // A repo with no commits has no log
        Err(e) if e.code() == git2::ErrorCode::UnbornBranch => return Ok(vec![]),
        Err(e) => return Err(PankosmiaError(format!("Could not locate head: {}", e))),
    };
    let head_branch_name = with_context(head.name(), "Could not get branch name from head")?;
    let rev_spec = with_context(repo.revparse(head_branch_name), "Could not rev_parse")?;
    let from = rev_spec
        .from()
        .ok_or_else(|| PankosmiaError("Revision has no start".to_string()))?
        .id();
    if rev_spec.mode().contains(git2::RevparseMode::SINGLE) {
        with_context(revwalk.push(from), "Could not push")?;
    } else {
        let to = rev_spec
            .to()
            .ok_or_else(|| PankosmiaError("Revision range has no end".to_string()))?
            .id();
        with_context(revwalk.push(to), "Could not push")?;
        if rev_spec.mode().contains(git2::RevparseMode::MERGE_BASE) {
            let base = with_context(repo.merge_base(from, to), "Could not find merge base")?;
            let o = with_context(
                repo.find_object(base, Some(ObjectType::Commit)),
                "Could not find merge base object",
            )?;
            with_context(revwalk.push(o.id()), "Could not push")?;
        }
        with_context(revwalk.hide(from), "Could not hide")?;
    }
    with_context(revwalk.push_head(), "Could not push head")?;
    let mut return_json = vec![];
    for rev_step in revwalk {
        let commit_id = with_context(rev_step, "Could not read revision")?;
        let commit = with_context(repo.find_commit(commit_id), "Could not find commit")?;
        return_json.push(CommitJson {
            id: commit.id().to_string(),
            author: commit.author().to_string(),
            date: print_time(&commit.time())?,
            epoch: commit.time().seconds(),
            message: commit.message().unwrap_or("No Message").to_string(),
        });
    }
    Ok(return_json)
}

/// *`GET /log/<repo_path>`*
///
/// Typically mounted as **`/api/git/log/<repo_path>`**
///
/// Returns the log of the repo, newest commit first. The log is empty for a repo with no commits.
#[get("/log/<repo_path..>")]
pub async fn log_repo(
    state: &State<AppSettings>,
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
        match Repository::open(repo_path_string) {
            Ok(repo) => {
                match collect_log(&repo) {
                    Ok(return_json) => match serde_json::to_string(&return_json) {
                        Ok(json_string) => ok_json_response(json_string),
                        Err(e) => not_ok_git_operation_error_json_response(
                            state,
                            Status::InternalServerError,
                            vec![e.to_string()],
                        ),
                    },
                    Err(e) => not_ok_git_operation_error_json_response(
                        state,
                        Status::InternalServerError,
                        vec![e.to_string()],
                    ),
                }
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
