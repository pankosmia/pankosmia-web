#[doc(hidden)]
use rocket::{Build, Rocket};
use serde_json::{Value, json};
use std::collections::{BTreeMap, VecDeque};
use std::env;
use std::path::Path;
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex};

mod structs;
mod utils;
use crate::utils::bootstrap::{
    build_client_record, build_clients_and_i18n, copy_and_customize_webfonts,
    initialize_working_dir, load_configs, maybe_make_repo_dir, merged_clients,
};
use crate::utils::files::load_json;
use crate::utils::json::{get_string_value_by_key, maybe_get_string_value_by_key};
use crate::utils::launch::{
    add_app_settings, add_catchers, add_logging, add_routes, add_static_routes,
};
use crate::utils::paths::{
    OS_SLASH, check_sys_path_string_components, home_dir_string, source_local_setup_path,
    webfonts_path,
};
pub mod endpoints;
mod static_vars;
#[allow(unused_imports)]
use crate::static_vars::{DEBUG_IS_ENABLED, NET_IS_ENABLED};
use crate::structs::ClientConfigSection;

#[warn(unused_imports)]

type MsgQueue = Arc<Mutex<VecDeque<String>>>;

pub fn rocket(launch_config: Value) -> Rocket<Build> {
    println!("OS = '{}'", env::consts::OS);

    // Get product JSON
    let binary_path = env::current_exe().expect("binary path from env");
    let binary_parent_dir_path = binary_path
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .to_str()
        .unwrap();
    let mut product_path = format!(
        "{}{}lib{}app_resources{}product{}product.json",
        binary_parent_dir_path, OS_SLASH, OS_SLASH, OS_SLASH, OS_SLASH,
    );
    let app_resources_path = format!("{:?}", std::path::absolute(get_string_value_by_key(&launch_config, "app_resources_path")).expect("abs app resources path")).replace("\"", "");
    if !std::fs::exists(&product_path).expect("product exists") {
        product_path = format!(
            "{}{}product{}product.json",
            &app_resources_path, OS_SLASH, OS_SLASH,
        );
    };
    let product_json = match load_json(product_path.as_str()) {
        Ok(j) => j,
        Err(e) => panic!(
            "Could not read and parse product as json from {}: {}",
            product_path, e
        ),
    };
    let product_short_name = product_json["short_name"]
        .as_str()
        .expect("product short name")
        .to_string();
    println!("Product = '{}'", &product_short_name);

    let product_homepage = match product_json["homepage"].clone() {
        Value::String(h) => h.to_string(),
        _ => "dashboard".to_string(),
    };

    // Maybe enable net according to start_online setting
    if !product_json["start_offline"].as_bool().unwrap_or(true) {
        NET_IS_ENABLED.store(true, Ordering::Relaxed);
    }

    // Maybe get client_config JSON
    let client_config_path = format!(
        "{}{}lib{}app_resources{}product{}client_config.json",
        binary_parent_dir_path, OS_SLASH, OS_SLASH, OS_SLASH, OS_SLASH,
    );
    let client_config_json = match load_json(client_config_path.as_str()) {
        Ok(j) => j,
        Err(_e) => {
            let client_config_path2 = format!(
                "{}{}app_resources{}product{}client_config.json",
                &app_resources_path, OS_SLASH, OS_SLASH, OS_SLASH,
            );
            match load_json(client_config_path2.as_str()) {
                Ok(j) => j,
                Err(_) => {
                    println!(
                        "WARNING: No client config file found at '{}' or '{}'",
                        &client_config_path, &client_config_path2
                    );
                    json!({})
                }
            }
        }
    };
    let mut client_config = BTreeMap::new();
    let client_config_json_object = client_config_json
        .as_object()
        .expect("client config as object");
    for (section_k, section_v) in client_config_json_object {
        let section: Vec<ClientConfigSection> =
            serde_json::from_value(section_v.clone()).expect("client config as struct");
        client_config.insert(section_k.to_string(), section);
    }

    // Default workspace path
    let root_path = home_dir_string() + OS_SLASH;
    let mut working_dir_path = format!(
        "{}pankosmia{}{}",
        root_path.clone(),
        OS_SLASH,
        &product_short_name
    );

    // Override default if another value is supplied
    let launch_working_dir = get_string_value_by_key(&launch_config, "working_dir");
    if launch_working_dir.len() > 3 {
        // Try not to mangle entire FS with empty path strings
        working_dir_path = launch_working_dir.clone();
    };

    // Delete existing working dir if config flag is set
    let launch_delete_working_dir = match launch_config["delete_working_dir"].as_bool() {
        Some(b) => b,
        None => false,
    };
    if launch_delete_working_dir && Path::new(&working_dir_path).is_dir() {
        println!("INFO: Deleting working dir at {}", &working_dir_path);
        match std::fs::remove_dir_all(&working_dir_path) {
            Ok(_) => {}
            Err(e) => panic!(
                "Could not delete existing working dir at {}: {}",
                &working_dir_path, e
            ),
        }
    }

    // Make new working dir if necessary, otherwise clear temp dir
    if !Path::new(&working_dir_path).is_dir() {
        let app_resources_dir = get_string_value_by_key(&launch_config, "app_resources_path");
        let local_setup_json = load_json(source_local_setup_path(app_resources_dir).as_str())
            .expect("local setup json");
        let repo_dir = maybe_get_string_value_by_key(&launch_config, "repo_dir");
        initialize_working_dir(
            &local_setup_json["local_pankosmia_path"]
                .as_str()
                .unwrap()
                .to_string(),
            &app_resources_dir,
            &working_dir_path,
            repo_dir,
        );
    } else {
        let temp_dir_path = format!("{}{}temp", &working_dir_path, OS_SLASH);
        if Path::new(&temp_dir_path).exists() {
            match std::fs::remove_dir_all(&temp_dir_path) {
                Ok(_) => (),
                Err(e) => panic!("Could not delete temp directory: {}", e),
            }
        }
        match std::fs::create_dir(&temp_dir_path) {
            Ok(_) => (),
            Err(e) => panic!("Could not create temp directory: {}", e),
        }
    }

    // Load the config JSONs
    let (app_setup_json, user_settings_json, app_state_json) =
        load_configs(&working_dir_path, &launch_config);

    // Find or make repo_dir
    let repo_dir_path = get_string_value_by_key(&user_settings_json, "repo_dir");
    maybe_make_repo_dir(&repo_dir_path);
    // Check for app_resources_dir
    let app_resources_dir_path = match &user_settings_json["app_resources_dir"] {
        Value::Null => panic!("app_resources_dir does not exist in user_settings.json"),
        Value::String(s) => s.to_string(),
        _ => panic!("app_resources_dir exists in user_settings.json but is not a string"),
    };
    if !Path::new(&app_resources_dir_path).is_dir() {
        panic!(
            "app_resources_dir setting '{}' in user_settings.json is not a directory",
            app_resources_dir_path
        );
    }

    // Copy web fonts from path in local config
    let template_webfonts_dir_path = get_string_value_by_key(&launch_config, "webfont_path");
    let webfonts_dir_path = webfonts_path(&working_dir_path);
    copy_and_customize_webfonts(
        template_webfonts_dir_path,
        &webfonts_dir_path,
        &user_settings_json,
    );

    // Merge client config (from app setup and user settings) into settings JSON
    let client_records_merged_array = merged_clients(&app_setup_json, &user_settings_json);

    // Construct clients as Values
    let mut clients_merged_array: Vec<Value> = Vec::new();
    for client_record in client_records_merged_array.iter() {
        clients_merged_array.push(build_client_record(&app_resources_dir_path, &client_record));
    }

    // Get i18n overrides
    let mut i18n_overrides_path = format!(
        "{}{}lib{}app_resources{}product{}i18n-overrides.json",
        binary_parent_dir_path, OS_SLASH, OS_SLASH, OS_SLASH, OS_SLASH,
    );
    let i18n_overrides_json: Value;
    if !std::fs::exists(&i18n_overrides_path).expect("i18n_overrides_path exists test") {
        let app_resources_path = get_string_value_by_key(&launch_config, "app_resources_path");
        i18n_overrides_path = format!(
            "{}{}app_resources{}product{}i18n-overrides.json",
            app_resources_path, OS_SLASH, OS_SLASH, OS_SLASH,
        );
    }
    i18n_overrides_json = match load_json(i18n_overrides_path.as_str()) {
        Ok(j) => j,
        Err(e) => {
            println!(
                "WARNING: Could not read and parse i18n_overrides as json from {}: {}",
                i18n_overrides_path, e
            );
            json!({})
        }
    };

    // Build complete clients with i18n
    let clients = build_clients_and_i18n(
        clients_merged_array,
        &app_resources_dir_path,
        &working_dir_path,
        &i18n_overrides_json,
        product_homepage,
    );

    // Build server i18n BTreeMap
    // concat second and third levels to have single BTreeMap
    // - Reread built i18n file as Value to get overrides
    let i18n_template_path = format!("{}templates/i18n.json", app_resources_dir_path);
    let mut whole_i18n_value = match load_json(&i18n_template_path) {
        Ok(v) => v,
        Err(e) => panic!("Could not load i18n template {}: {}", i18n_template_path, e),
    };
    // - Extract server section as Value
    let server_i18n_value = match whole_i18n_value["server"].as_object_mut() {
        Some(si) => si,
        None => {
            panic!("Could not read server i18n as object");
        }
    };
    // - Read into struct (map of maps)
    let mut server_i18n_lookup = BTreeMap::new();
    for (cat_key, cat_value) in server_i18n_value {
        for (term_key, term_trads) in cat_value.as_object_mut().expect("i18n category as object") {
            let full_key = format!("{}--{}", cat_key, term_key);
            let mut term_trad_tree: BTreeMap<String, String> = BTreeMap::new();
            for (term_lang, term_trad) in term_trads
                .as_object_mut()
                .expect("i18n term languages as object")
            {
                term_trad_tree.insert(
                    term_lang.as_str().to_string(),
                    term_trad.as_str().expect("term trad as str").to_string(),
                );
            }
            server_i18n_lookup.insert(full_key, term_trad_tree);
        }
    }

    // *** LAUNCH ROCKET ***
    let mut my_rocket = rocket::build();

    // Error handlers
    my_rocket = add_catchers(my_rocket);

    // Routes
    my_rocket = add_routes(my_rocket);
    let client_vec = clients.lock().unwrap().clone();
    my_rocket = add_static_routes(
        my_rocket,
        client_vec,
        &app_resources_dir_path,
        &webfonts_dir_path,
    );

    // Logging
    let log_path = match launch_config["log_path"].as_str() {
        Some(s) => {
            if !check_sys_path_string_components(s.to_string()) {
                panic!("Provided log path '{}' is potentially unsafe", &s);
            };
            if s == "" { None } else { Some(s.to_string()) }
        }
        None => None,
    };
    let truncate_log_flag = match launch_config["truncate_log"].as_bool() {
        Some(tl) => tl,
        None => false,
    };
    my_rocket = add_logging(my_rocket, log_path.clone(), truncate_log_flag);

    // State
    my_rocket = add_app_settings(
        my_rocket,
        &repo_dir_path,
        &app_resources_dir_path,
        &template_webfonts_dir_path,
        &working_dir_path,
        &user_settings_json,
        &app_state_json,
        &product_json,
        client_config,
        log_path,
        server_i18n_lookup,
    );
    let msg_queue = MsgQueue::new(Mutex::new(VecDeque::new()));
    my_rocket = my_rocket.manage(msg_queue).manage(clients);

    my_rocket
}
