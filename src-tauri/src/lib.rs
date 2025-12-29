// src/lib.rs
mod command;
mod commands; // 新增：用于冲突解决的新模块
mod config;
mod git;
mod wiki;

// 导入命令
use command::*;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    // 修复 Linux 下的白屏问题
    #[cfg(target_os = "linux")]
    std::env::set_var("WEBKIT_DISABLE_COMPOSITING_MODE", "1");

    let builder = tauri::Builder::default();

    #[cfg(debug_assertions)]
    let builder = builder.setup(|app| {
        use tauri::Manager;
        if let Some(window) = app.get_webview_window("main") {
            window.open_devtools();
        }
        Ok(())
    });

    builder
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            // --- 下面是你之前实现的所有功能，一个都没少 ---
            get_wiki_file_structure,
            get_wiki_list,
            create_local_wiki,
            create_remote_wiki,
            delete_wiki,
            create_file,
            create_folder,
            read_file,
            save_file,
            git_sync,
            git_commit_and_sync,
            git_check_status,
            git_set_user_config,
            git_get_user_config,
            setup_remote_repo,
            get_remote_repo_config,

            // --- 下面是新增的冲突解决功能，和你的代码和平共处 ---
            commands::git_add_resolved_files,
            commands::git_commit_conflicts,
            commands::git_push_to_remote,
            commands::complete_conflict_resolution
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}