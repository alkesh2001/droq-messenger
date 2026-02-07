// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod commands;
mod network;

use commands::discovery::start_discovery;
use tauri::Manager;

fn main() {
    // src_tauri_lib::run();

    // tauri::Builder::default()
    //
    //     .run(tauri::generate_context!())
    //     .expect("error while running tauri app");

    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![start_discovery])
        .run(tauri::generate_context!())
        .expect("error while running tauri app");
        // .setup(|app| {
        //     let splash = app.get_webview_window("splash").unwrap();
        //     let main = app.get_webview_window("main").unwrap();

        //     std::thread::spawn(move || {
        //         std::thread::sleep(std::time::Duration::from_secs(4));

        //         splash.close().unwrap();
        //         main.show().unwrap();
        //     });

        //     Ok(())
        // })
        // .run(tauri::generate_context!())
        // .expect("error while running tauri app");
}
