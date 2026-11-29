pub mod commands;
pub mod database;
pub mod diagnostics;
pub mod errors;
pub mod graph;
pub mod models;
pub mod parsers;
pub mod reports;
pub mod repositories;
pub mod resolution;
pub mod scanner;
pub mod settings;

use commands::{
    add_repository, cancel_scan, get_app_info, get_database_status, get_dependency_graph,
    get_repository_overview, list_repositories, remove_repository, scan_repository,
    select_repository, AppState, ScanRegistry,
};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let state = match AppState::new() {
        Ok(state) => state,
        Err(err) => {
            eprintln!("CodeAtlas failed to initialize: {}", err);
            std::process::exit(1);
        }
    };

    tauri::Builder::default()
        .manage(state)
        .manage(ScanRegistry::default())
        .invoke_handler(tauri::generate_handler![
            get_app_info,
            get_database_status,
            select_repository,
            list_repositories,
            add_repository,
            remove_repository,
            scan_repository,
            cancel_scan,
            get_repository_overview,
            get_dependency_graph
        ])
        .run(tauri::generate_context!())
        .expect("error while running CodeAtlas");
}
