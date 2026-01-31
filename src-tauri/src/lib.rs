//! Coda Toolbox - FFmpeg 封装工具箱
//!
//! 提供视频压制和格式转换的用户友好界面

pub mod commands;
pub mod ffmpeg;
pub mod types;

use commands::{
    concat_videos, delete_preset, detect_system_ffmpeg, export_preset, extract_tracks,
    generate_command_preview, get_app_version, get_media_info, get_presets, import_preset,
    load_settings, mix_streams, open_presets_folder, save_preset, save_settings, start_transcode,
    validate_ffmpeg_path,
};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_process::init())
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_clipboard_manager::init())
        .invoke_handler(tauri::generate_handler![
            detect_system_ffmpeg,
            validate_ffmpeg_path,
            get_app_version,
            generate_command_preview,
            start_transcode,
            get_media_info,
            extract_tracks,
            mix_streams,
            concat_videos,
            load_settings,
            save_settings,
            get_presets,
            save_preset,
            delete_preset,
            export_preset,
            import_preset,
            open_presets_folder,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
