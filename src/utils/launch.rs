use crate::endpoints;
use crate::structs::{
    AppSettings, Client, ClientConfigSection, ProductSpec, ProjectIdentifier, SelectedWord,
};
use crate::utils::paths::{source_app_resources_path, client_build_path};
use rocket::fs::FileServer;
use rocket::{catchers, routes, Build, Rocket};
use rocket_slogger::{o, Drain, Logger, Slogger};
use serde_json::{json, Value};
use slog_term::{FullFormat, PlainSyncDecorator};
use std::collections::BTreeMap;
use std::sync::Mutex;

pub(crate) fn add_routes(rocket_instance: Rocket<Build>) -> Rocket<Build> {
    rocket_instance
    .mount(
        "/",
        routes![
                endpoints::clients::redirect_root,
                endpoints::clients::redirect_main,
                endpoints::clients::serve_root_favicon,
                endpoints::clients::serve_root_favicon2,
        ]
    )
        .mount(
            "/api",
            routes![
                endpoints::clients::serve_root_favicon,
                endpoints::clients::serve_root_favicon2,
                endpoints::clients::list_clients,
                endpoints::clients::client_interfaces,
                endpoints::version::get_version,
                endpoints::clients::client_config,
                endpoints::clients::get_client_settings,
                endpoints::clients::post_client_settings,
            ],
        )
        .mount("/api/notifications", routes![
            endpoints::sse::notifications_stream
        ])
        .mount(
            "/api/settings",
            routes![
                endpoints::settings::get_languages::get_languages,
                endpoints::settings::post_languages::post_languages,
                endpoints::settings::get_new_auth_token::get_new_auth_token,
                endpoints::settings::get_typography::get_typography,
                endpoints::settings::post_typography::post_typography,
                endpoints::settings::post_typography_feature::post_typography_feature,
                endpoints::settings::post_dev_setting::post_dev_setting,
                endpoints::settings::post_dev_setting::post_clear_dev_setting
            ],
        )
        .mount("/api/net", routes![
            endpoints::atomics::net::net_status,
            endpoints::atomics::net::net_enable,
            endpoints::atomics::net::net_disable
        ])
        .mount("/api/debug", routes![
            endpoints::atomics::debug::debug_status,
            endpoints::atomics::debug::debug_enable,
            endpoints::atomics::debug::debug_disable
        ])
        .mount("/api/beta", routes![
            endpoints::atomics::beta::beta_status,
            endpoints::atomics::beta::beta_enable,
            endpoints::atomics::beta::beta_disable
        ])
        .mount("/api/temp", routes![
            endpoints::temp_file::read_temp_file::read_temp_file,
            endpoints::temp_file::write_temp_file::write_temp_file,
            endpoints::temp_file::read_temp_file::read_temp_file_as_html
        ])
        .mount("/api/llm", routes![
            endpoints::llm::list_llm_models::list_llm_models,
            endpoints::llm::post_rag_prompt::post_rag_prompt
        ])
        .mount(
            "/api/i18n",
            routes![
                endpoints::i18n::post_i18n::post_i18n,
                endpoints::i18n::raw_i18n::raw_i18n,
                endpoints::i18n::negotiated_i18n::negotiated_i18n,
                endpoints::i18n::flat_i18n::flat_i18n,
                endpoints::i18n::untranslated_i18n::untranslated_i18n,
                endpoints::i18n::used_languages::used_languages
            ],
        )
        .mount("/api/navigation", routes![
            endpoints::navigation::get_bcv,
            endpoints::navigation::post_bcv,
            endpoints::navigation::post_bcv_range
        ])
        .mount("/api/app-state", routes![
            endpoints::app_state::get_current_project,
            endpoints::app_state::post_current_project,
            endpoints::app_state::post_empty_current_project,
            endpoints::app_state::get_alignment,
            endpoints::app_state::post_snippet,
            endpoints::app_state::post_word,
            endpoints::app_state::post_empty_alignment,
        ])
        .mount("/api/gitea", routes![
            endpoints::gitea::gitea_remote_repos::gitea_remote_repos,
            endpoints::gitea::gitea_remote_repo_search::gitea_remote_repo_search,
            endpoints::gitea::gitea_user_remote_repos::gitea_user_remote_repos,
            endpoints::gitea::get_gitea_endpoints::get_gitea_endpoints,
            endpoints::gitea::gitea_proxy_login::gitea_proxy_login,
            endpoints::gitea::gitea_proxy_logout::gitea_proxy_logout,
            endpoints::gitea::get_my_collaborators::get_my_collaborators,
            endpoints::gitea::gitea_remote_repo_branches::gitea_remote_repo_branches,
            endpoints::gitea::gitea_users::gitea_users,
            endpoints::gitea::gitea_orgs::gitea_orgs,

        ])
        .mount(
            "/api/git",
            routes![
                endpoints::git::new_text_translation::new_text_translation_repo,
                endpoints::git::new_audio_translation::new_audio_translation_repo,
                endpoints::git::new_bcv_resource::new_bcv_resource_repo,
                endpoints::git::new_obs_resource::new_obs_resource_repo,
                endpoints::git::clone_repo::clone_repo,
                endpoints::git::list_local_repos::list_local_repos,
                endpoints::git::delete_repo::delete_repo,
                endpoints::git::add_and_commit::add_and_commit,
                endpoints::git::status::git_status,
                endpoints::git::new_scripture_book::new_scripture_book,
                endpoints::git::copy_repo::copy_repo,
                endpoints::git::fork_repo::fork_repo,
                endpoints::git::remotes::list_remotes_for_repo,
                endpoints::git::add_remote::add_remote_to_repo,
                endpoints::git::delete_remote::delete_remote_from_repo,
                endpoints::git::push::push_repo,
                endpoints::git::log::log_repo,
                endpoints::git::branches::list_branches_for_repo,
                endpoints::git::set_branch::set_branch,
                endpoints::git::create_and_set_branch::create_and_set_branch,
                endpoints::git::delete_branch::delete_branch,
                endpoints::git::pull_repo::pull_repo,
                endpoints::git::new_bcv_resource_book::new_bcv_resource_book,
                endpoints::git::new_translation_plan_resource::new_translation_plan_resource_repo,
                endpoints::git::new_print_spec_resource::new_print_spec_resource_repo

            ],
        )
        .mount(
            "/api/content-utils",
            routes![
                endpoints::content_utils::list_content_templates::list_content_templates,
                endpoints::content_utils::content_metadata_template::content_metadata_template,
                endpoints::content_utils::list_content_template_filenames::list_content_template_filenames,
                endpoints::content_utils::content_template::content_template,
                endpoints::content_utils::list_versifications::list_versifications,
                endpoints::content_utils::versification::versification,
                endpoints::content_utils::product_content::product_content_catalog,
            ]
        )
        .mount(
            "/api/burrito",
            routes![
                endpoints::burrito::raw_text_ingredient::raw_text_ingredient,
                endpoints::burrito::raw_text_ingredients::raw_text_ingredients,
                endpoints::burrito::raw_bytes_ingredient::raw_bytes_ingredient,
                endpoints::burrito::post_raw_ingredient::post_raw_ingredient,
                endpoints::burrito::post_bytes_ingredient::post_bytes_ingredient,
                endpoints::burrito::post_delete_ingredient::post_delete_ingredient,
                endpoints::burrito::post_delete_ingredients::post_delete_ingredients,
                endpoints::burrito::post_copy_ingredient::copy_ingredient,
                endpoints::burrito::post_revert_ingredient::post_revert_ingredient,
                endpoints::burrito::raw_metadata::raw_metadata,
                endpoints::burrito::summary_metadata::summary_metadata,
                endpoints::burrito::summary_metadatas::summary_metadatas,
                endpoints::burrito::get_repo_file_paths::get_repo_file_paths,
                endpoints::burrito::get_repo_file_info::get_repo_file_paths_info,
                endpoints::burrito::audit::audit,
                endpoints::burrito::post_remake_ingredients_metadata::remake_ingredients_metadata,
                endpoints::burrito::post_zipped_ingredient::post_zipped_ingredient,
                endpoints::burrito::get_zipped_ingredients::raw_zipped_ingredient,
                endpoints::burrito::get_zipped_repo::get_zipped_repo,
                endpoints::burrito::post_zipped_repo::post_zipped_repo,
                endpoints::burrito::post_edit_metadata::post_edit_metadata

            ],
        )
    .mount(
        "/api/video",
        routes![
            endpoints::video::obs_para::obs_para_video,
            endpoints::video::obs_story::obs_story_video
        ]
    )
    .mount(
        "/api/html",
        routes![
            endpoints::html::framed_client::framed_client,
        ]
    )
    .mount(
        "/api/audio",
        routes![
            endpoints::audio::compile_audio::compile_audio,
            endpoints::audio::compile_chapter_audio::compile_chapter_audio,
            endpoints::audio::ffmpeg_path::ffmpeg_path
        ]
    )
    .mount(
        "/api/system",
        routes![
            endpoints::system::shutdown::shutdown,
            endpoints::system::log::raw_log
        ]
    )
}

pub(crate) fn add_catchers(rocket_instance: Rocket<Build>) -> Rocket<Build> {
    rocket_instance.register(
        "/",
        catchers![
            endpoints::error::not_found_catcher,
            endpoints::error::default_catcher
        ],
    )
}

pub(crate) fn add_app_settings(
    rocket_instance: Rocket<Build>,
    repo_dir_path: &String,
    app_resources_dir_path: &String,
    working_dir_path: &String,
    user_settings_json: &Value,
    app_state_json: &Value,
    product_json: &Value,
    client_config: BTreeMap<String, Vec<ClientConfigSection>>,
    log_path: Option<String>,
    i18n: BTreeMap<std::string::String, BTreeMap<std::string::String, std::string::String>>
) -> Rocket<Build> {
    let default_bcv_json = json!({
    "book_code": "TIT",
    "chapter": 1,
    "verse": 1,
    "to_verse": 1
    });
    rocket_instance.manage(AppSettings {
        repo_dir: Mutex::new(repo_dir_path.clone()),
        app_resources_dir: app_resources_dir_path.clone(),
        working_dir: working_dir_path.clone(),
        languages: Mutex::new(
            user_settings_json["languages"]
                .as_array()
                .unwrap()
                .into_iter()
                .map(|i| {
                    i.as_str()
                        .expect("Non-string in user_settings language array")
                        .to_string()
                })
                .collect(),
        ),
        auth_tokens: match user_settings_json["auth_tokens"].clone() {
            Value::Object(v) => Mutex::new(serde_json::from_value(Value::Object(v)).unwrap()),
            _ => Mutex::new(BTreeMap::new()),
        },
        auth_requests: Mutex::new(BTreeMap::new()),
        gitea_endpoints: match user_settings_json["gitea_endpoints"].clone() {
            Value::Object(v) => serde_json::from_value(Value::Object(v)).unwrap(),
            _ => BTreeMap::new(),
        },
        typography: match user_settings_json["typography"].clone() {
            Value::Object(v) => serde_json::from_value(Value::Object(v)).unwrap(),
            _ => {
                panic!("Could not read typography from parsed user settings file");
            }
        },
        bcv: match app_state_json["bcv"].clone() {
            Value::Object(v) => match serde_json::from_value(Value::Object(v)) {
                Ok(fv) => fv,
                Err(_) => serde_json::from_value(default_bcv_json).unwrap(),
            },
            _ => serde_json::from_value(default_bcv_json).unwrap(),
        },
        current_project: match app_state_json["current_project"].clone() {
            Value::Object(p) => Mutex::new(Some(ProjectIdentifier {
                source: p["source"].as_str().unwrap().to_string(),
                organization: p["organization"].as_str().unwrap().to_string(),
                project: p["project"].as_str().unwrap().to_string(),
            })),
            _ => Mutex::new(None),
        },
        snippet: match app_state_json["snippet"].clone() {
            Value::String(s) => Mutex::new(Some(s.as_str().to_string())),
            _ => Mutex::new(None),
        },
        word: match app_state_json["word"].clone() {
            Value::Object(w) => Mutex::new(Some(SelectedWord {
                target: match w["target"].as_str() {
                    Some(t) => Some(t.to_string()),
                    None => None,
                },
                source: match w["source"].as_str() {
                    Some(s) => Some(s.to_string()),
                    None => None,
                },
                lemma: match w["lemma"].as_str() {
                    Some(l) => Some(l.to_string()),
                    None => None,
                },
            })),
            _ => Mutex::new(None),
        },
        product: ProductSpec {
            name: product_json["name"].as_str().unwrap().to_string(),
            short_name: product_json["short_name"].as_str().unwrap().to_string(),
            version: product_json["version"].as_str().unwrap().to_string(),
            date_time: product_json["datetime"].as_str().unwrap().to_string(),
            homepage: product_json["homepage"].as_str().unwrap().to_string(),
            flavor_roles: match serde_json::from_value(product_json["flavor_roles"].clone()) {
                Ok(fr) => fr,
                Err(e) => panic!("Could not read product.json flavor_role: {}", e)
            }
        },
        client_config,
        dev_settings: Mutex::new(json!({"force_os": null})),
        log_path: log_path,
        i18n: i18n
    })
}

pub(crate) fn add_static_routes(
    rocket_instance: Rocket<Build>,
    client_vec: Vec<Client>,
    app_resources_path: &String,
    webfonts_dir_path: &String,
) -> Rocket<Build> {
    let mut my_rocket =
        rocket_instance.mount("/api/webfonts", FileServer::from(webfonts_dir_path.clone()));
    let app_resources_path = source_app_resources_path(&app_resources_path);
    my_rocket = my_rocket.mount("/api/app-resources", FileServer::from(app_resources_path));
    for client_record in client_vec {
        my_rocket = my_rocket.mount(
            client_record.url.clone(),
            FileServer::from(client_build_path(&client_record.path)),
        );
    }
    my_rocket
}

pub(crate) fn add_logging(rocket_instance: Rocket<Build>, log_path: Option<String>, truncate_log: bool) -> Rocket<Build> {
    let logger = match log_path {
        Some(lp) => {
            let file = match std::fs::OpenOptions::new()
                .create(true)
                .write(true)
                .truncate(truncate_log)
                .open(&lp){
                    Ok(f)=> f,
                    Err(e) => panic!("Could not open log file '{}': {}", &lp, e)
                };
            let decorator = slog_term::PlainDecorator::new(file);
            let drain = slog_term::FullFormat::new(decorator).build().fuse();
            let async_drain = slog_async::Async::new(drain).build().fuse();
            slog::Logger::root(async_drain, o!())
        }
        None => {
            let plain = PlainSyncDecorator::new(std::io::stdout());
            Logger::root(FullFormat::new(plain).build().fuse(), o!())
        }
    };
    let fairing = Slogger::from_logger(logger);
    rocket_instance.attach(fairing)
}
