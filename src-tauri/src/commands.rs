//! Tauri 命令定义

use std::io::{BufReader, Read};
use std::process::{Command, Stdio};
use std::thread;

use tauri::{command, AppHandle, Emitter, Manager};

use crate::ffmpeg::FFmpegManager;
use crate::types::transcode::{TranscodeConfig, TranscodeProgress, TranscodeResult};
use crate::types::FFmpegDetectionResult;

/// 检测系统 FFmpeg（异步执行，不阻塞主线程）
#[command]
pub async fn detect_system_ffmpeg() -> Result<FFmpegDetectionResult, String> {
    tokio::task::spawn_blocking(|| FFmpegManager::detect_system_ffmpeg())
        .await
        .map_err(|e| format!("检测 FFmpeg 失败: {}", e))
}

/// 验证自定义 FFmpeg 路径（异步执行，不阻塞主线程）
#[command]
pub async fn validate_ffmpeg_path(
    ffmpeg_path: String,
    ffprobe_path: String,
) -> Result<FFmpegDetectionResult, String> {
    tokio::task::spawn_blocking(move || {
        FFmpegManager::validate_ffmpeg_path(&ffmpeg_path, &ffprobe_path)
    })
    .await
    .map_err(|e| format!("验证 FFmpeg 路径失败: {}", e))
}

/// 获取应用版本
#[command]
pub fn get_app_version() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}

/// 生成命令预览
#[command]
pub fn generate_command_preview(
    ffmpeg_path: String,
    input_path: String,
    config: TranscodeConfig,
) -> Result<String, String> {
    let output_path = config.generate_output_path(&input_path);
    let args = config.to_ffmpeg_args(&input_path, &output_path);

    // 构建命令预览字符串
    let mut cmd_parts = vec![ffmpeg_path];
    cmd_parts.extend(args);

    Ok(cmd_parts.join(" "))
}

/// 开始转码任务（支持并行执行）
#[command]
pub async fn start_transcode(
    app: AppHandle,
    task_id: String,
    ffmpeg_path: String,
    input_path: String,
    output_path: String,
    config: TranscodeConfig,
) -> Result<TranscodeResult, String> {
    let args = config.to_ffmpeg_args(&input_path, &output_path);

    // 获取源文件时长用于计算进度
    let duration = get_video_duration(&ffmpeg_path, &input_path);

    let task_id_clone = task_id.clone();
    let app_clone = app.clone();

    // 使用 tokio spawn_blocking 在线程池中执行阻塞的 FFmpeg 进程
    let result = tokio::task::spawn_blocking(move || {
        run_ffmpeg_task(
            &ffmpeg_path,
            &args,
            duration,
            &task_id_clone,
            &output_path,
            &app_clone,
        )
    })
    .await
    .map_err(|e| format!("任务执行失败: {}", e))?;

    result
}

/// 执行 FFmpeg 任务
fn run_ffmpeg_task(
    ffmpeg_path: &str,
    args: &[String],
    duration: Option<f64>,
    task_id: &str,
    output_path: &str,
    app: &AppHandle,
) -> Result<TranscodeResult, String> {
    let mut cmd = Command::new(ffmpeg_path);
    cmd.args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped());

    // Windows 上隐藏控制台窗口
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x08000000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }

    let mut child = cmd.spawn().map_err(|e| format!("无法启动 FFmpeg: {}", e))?;

    let stderr = child.stderr.take().ok_or("无法获取 stderr")?;

    // 使用字节级别读取，因为 FFmpeg 使用 \r 来更新进度行
    let mut reader = BufReader::new(stderr);
    let mut buffer = Vec::new();
    let mut byte = [0u8; 1];

    loop {
        match reader.read(&mut byte) {
            Ok(0) => break, // EOF
            Ok(_) => {
                if byte[0] == b'\r' || byte[0] == b'\n' {
                    if !buffer.is_empty() {
                        let line = String::from_utf8_lossy(&buffer).to_string();
                        if let Some(progress) = parse_ffmpeg_progress(&line, duration, task_id) {
                            let _ = app.emit("transcode-progress", &progress);
                        }
                        buffer.clear();
                    }
                } else {
                    buffer.push(byte[0]);
                }
            }
            Err(_) => break,
        }
    }

    let status = child.wait().map_err(|e| format!("等待进程失败: {}", e))?;

    if status.success() {
        // 获取输出文件大小
        let output_size = std::fs::metadata(output_path).ok().map(|m| m.len());

        Ok(TranscodeResult {
            task_id: task_id.to_string(),
            success: true,
            output_path: Some(output_path.to_string()),
            output_size,
            error: None,
        })
    } else {
        Err(format!("FFmpeg 退出码: {:?}", status.code()))
    }
}

/// 获取视频时长（秒）
fn get_video_duration(ffmpeg_path: &str, input_path: &str) -> Option<f64> {
    // 使用 ffprobe 获取时长，处理 .exe 后缀
    let ffprobe_path = if ffmpeg_path.to_lowercase().ends_with(".exe") {
        ffmpeg_path
            .replace("ffmpeg.exe", "ffprobe.exe")
            .replace("FFmpeg.exe", "ffprobe.exe")
    } else {
        ffmpeg_path.replace("ffmpeg", "ffprobe")
    };

    let mut cmd = Command::new(&ffprobe_path);
    cmd.args([
        "-v",
        "error",
        "-show_entries",
        "format=duration",
        "-of",
        "default=noprint_wrappers=1:nokey=1",
        input_path,
    ]);

    // Windows 上隐藏控制台窗口
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x08000000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }

    let output = cmd.output().ok()?;
    let duration_str = String::from_utf8_lossy(&output.stdout);
    duration_str.trim().parse::<f64>().ok()
}

/// 解析 FFmpeg 进度输出
fn parse_ffmpeg_progress(
    line: &str,
    duration: Option<f64>,
    task_id: &str,
) -> Option<TranscodeProgress> {
    // FFmpeg 进度行格式: frame=  123 fps= 30 q=28.0 size=    1024kB time=00:00:10.00 bitrate= 838.9kbits/s speed=1.5x
    if !line.contains("time=") {
        return None;
    }

    let mut progress = TranscodeProgress {
        task_id: task_id.to_string(),
        progress: 0.0,
        frame: None,
        fps: None,
        time: None,
        speed: None,
        size: None,
        bitrate: None,
    };

    // 解析 time=HH:MM:SS.ms
    if let Some(time_start) = line.find("time=") {
        let time_str = &line[time_start + 5..];
        if let Some(end) = time_str.find(|c: char| c.is_whitespace()) {
            let time_value = &time_str[..end];
            progress.time = Some(time_value.to_string());
            // 计算进度百分比
            if let Some(total_duration) = duration {
                if total_duration > 0.0 {
                    if let Some(current_time) = parse_time_to_seconds(time_value) {
                        progress.progress =
                            ((current_time / total_duration) * 100.0).min(100.0) as f32;
                    }
                }
            }
        }
    }

    // 解析 speed=1.5x，转换为倍速显示
    if let Some(speed_start) = line.find("speed=") {
        let speed_str = &line[speed_start + 6..];
        let speed_val: String = speed_str
            .chars()
            .take_while(|c| !c.is_whitespace())
            .collect();
        if !speed_val.is_empty() && speed_val != "N/A" {
            progress.speed = Some(speed_val);
        }
    }

    // 解析 frame=123
    if let Some(frame_start) = line.find("frame=") {
        let frame_str = &line[frame_start + 6..];
        let frame_val: String = frame_str
            .chars()
            .skip_while(|c| c.is_whitespace())
            .take_while(|c| c.is_ascii_digit())
            .collect();
        progress.frame = frame_val.parse().ok();
    }

    // 解析 fps=30
    if let Some(fps_start) = line.find("fps=") {
        let fps_str = &line[fps_start + 4..];
        let fps_val: String = fps_str
            .chars()
            .skip_while(|c| c.is_whitespace())
            .take_while(|c| c.is_ascii_digit() || *c == '.')
            .collect();
        progress.fps = fps_val.parse().ok();
    }

    // 解析 size=1024kB 或 size=   1024kB
    if let Some(size_start) = line.find("size=") {
        let size_str = &line[size_start + 5..];
        // 跳过空格，提取数字
        let size_val: String = size_str
            .chars()
            .skip_while(|c| c.is_whitespace())
            .take_while(|c| c.is_ascii_digit())
            .collect();
        if let Ok(kb) = size_val.parse::<u64>() {
            progress.size = Some(kb * 1024);
        }
    }

    // 解析 bitrate=838.9kbits/s
    if let Some(bitrate_start) = line.find("bitrate=") {
        let bitrate_str = &line[bitrate_start + 8..];
        let bitrate_val: String = bitrate_str
            .chars()
            .skip_while(|c| c.is_whitespace())
            .take_while(|c| !c.is_whitespace())
            .collect();
        if !bitrate_val.is_empty() && bitrate_val != "N/A" {
            progress.bitrate = Some(bitrate_val);
        }
    }

    Some(progress)
}

/// 将时间字符串转换为秒数
fn parse_time_to_seconds(time_str: &str) -> Option<f64> {
    // 格式: HH:MM:SS.ms 或 HH:MM:SS
    let parts: Vec<&str> = time_str.split(':').collect();
    if parts.len() != 3 {
        return None;
    }

    let hours: f64 = parts[0].parse().ok()?;
    let minutes: f64 = parts[1].parse().ok()?;
    let seconds: f64 = parts[2].parse().ok()?;

    Some(hours * 3600.0 + minutes * 60.0 + seconds)
}

/// 获取媒体文件信息
#[command]
pub fn get_media_info(
    ffprobe_path: String,
    file_path: String,
) -> Result<crate::types::MediaInfo, String> {
    use crate::types::{AudioStreamInfo, MediaInfo, SubtitleStreamInfo, VideoStreamInfo};
    use std::collections::HashMap;

    let output = Command::new(&ffprobe_path)
        .args([
            "-v",
            "quiet",
            "-print_format",
            "json",
            "-show_format",
            "-show_streams",
            &file_path,
        ])
        .output()
        .map_err(|e| format!("无法执行 ffprobe: {}", e))?;

    if !output.status.success() {
        return Err("ffprobe 执行失败".to_string());
    }

    let json_str = String::from_utf8_lossy(&output.stdout);
    let json: serde_json::Value =
        serde_json::from_str(&json_str).map_err(|e| format!("解析 JSON 失败: {}", e))?;

    // 解析格式信息
    let format = json.get("format").ok_or("缺少 format 信息")?;

    let file_name = std::path::Path::new(&file_path)
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or(&file_path)
        .to_string();

    let file_size = format
        .get("size")
        .and_then(|v| v.as_str())
        .and_then(|s| s.parse::<u64>().ok())
        .unwrap_or(0);

    let format_name = format
        .get("format_name")
        .and_then(|v| v.as_str())
        .unwrap_or("unknown")
        .to_string();

    let format_long_name = format
        .get("format_long_name")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();

    let duration = format
        .get("duration")
        .and_then(|v| v.as_str())
        .and_then(|s| s.parse::<f64>().ok())
        .unwrap_or(0.0);

    let bitrate = format
        .get("bit_rate")
        .and_then(|v| v.as_str())
        .and_then(|s| s.parse::<u64>().ok())
        .unwrap_or(0);

    // 解析元数据
    let mut metadata = HashMap::new();
    if let Some(tags) = format.get("tags").and_then(|t| t.as_object()) {
        for (key, value) in tags {
            if let Some(v) = value.as_str() {
                metadata.insert(key.clone(), v.to_string());
            }
        }
    }

    // 解析流信息
    let mut video_streams = Vec::new();
    let mut audio_streams = Vec::new();
    let mut subtitle_streams = Vec::new();

    if let Some(streams) = json.get("streams").and_then(|s| s.as_array()) {
        for stream in streams {
            let codec_type = stream
                .get("codec_type")
                .and_then(|v| v.as_str())
                .unwrap_or("");
            let index = stream.get("index").and_then(|v| v.as_u64()).unwrap_or(0) as u32;

            match codec_type {
                "video" => {
                    let tags = stream.get("tags");
                    video_streams.push(VideoStreamInfo {
                        index,
                        codec: stream
                            .get("codec_name")
                            .and_then(|v| v.as_str())
                            .unwrap_or("")
                            .to_string(),
                        codec_long_name: stream
                            .get("codec_long_name")
                            .and_then(|v| v.as_str())
                            .unwrap_or("")
                            .to_string(),
                        profile: stream
                            .get("profile")
                            .and_then(|v| v.as_str())
                            .map(|s| s.to_string()),
                        width: stream.get("width").and_then(|v| v.as_u64()).unwrap_or(0) as u32,
                        height: stream.get("height").and_then(|v| v.as_u64()).unwrap_or(0) as u32,
                        display_aspect_ratio: stream
                            .get("display_aspect_ratio")
                            .and_then(|v| v.as_str())
                            .unwrap_or("N/A")
                            .to_string(),
                        pixel_format: stream
                            .get("pix_fmt")
                            .and_then(|v| v.as_str())
                            .unwrap_or("")
                            .to_string(),
                        frame_rate: parse_frame_rate(
                            stream
                                .get("r_frame_rate")
                                .and_then(|v| v.as_str())
                                .unwrap_or("0/1"),
                        ),
                        bitrate: stream
                            .get("bit_rate")
                            .and_then(|v| v.as_str())
                            .and_then(|s| s.parse().ok()),
                        duration: stream
                            .get("duration")
                            .and_then(|v| v.as_str())
                            .and_then(|s| s.parse().ok())
                            .unwrap_or(duration),
                        language: tags
                            .and_then(|t| t.get("language"))
                            .and_then(|v| v.as_str())
                            .map(|s| s.to_string()),
                        title: tags
                            .and_then(|t| t.get("title"))
                            .and_then(|v| v.as_str())
                            .map(|s| s.to_string()),
                    });
                }
                "audio" => {
                    let tags = stream.get("tags");
                    audio_streams.push(AudioStreamInfo {
                        index,
                        codec: stream
                            .get("codec_name")
                            .and_then(|v| v.as_str())
                            .unwrap_or("")
                            .to_string(),
                        codec_long_name: stream
                            .get("codec_long_name")
                            .and_then(|v| v.as_str())
                            .unwrap_or("")
                            .to_string(),
                        sample_rate: stream
                            .get("sample_rate")
                            .and_then(|v| v.as_str())
                            .and_then(|s| s.parse().ok())
                            .unwrap_or(0),
                        channels: stream.get("channels").and_then(|v| v.as_u64()).unwrap_or(0)
                            as u8,
                        channel_layout: stream
                            .get("channel_layout")
                            .and_then(|v| v.as_str())
                            .unwrap_or("")
                            .to_string(),
                        bitrate: stream
                            .get("bit_rate")
                            .and_then(|v| v.as_str())
                            .and_then(|s| s.parse().ok()),
                        duration: stream
                            .get("duration")
                            .and_then(|v| v.as_str())
                            .and_then(|s| s.parse().ok())
                            .unwrap_or(duration),
                        language: tags
                            .and_then(|t| t.get("language"))
                            .and_then(|v| v.as_str())
                            .map(|s| s.to_string()),
                        title: tags
                            .and_then(|t| t.get("title"))
                            .and_then(|v| v.as_str())
                            .map(|s| s.to_string()),
                    });
                }
                "subtitle" => {
                    let tags = stream.get("tags");
                    subtitle_streams.push(SubtitleStreamInfo {
                        index,
                        codec: stream
                            .get("codec_name")
                            .and_then(|v| v.as_str())
                            .unwrap_or("")
                            .to_string(),
                        language: tags
                            .and_then(|t| t.get("language"))
                            .and_then(|v| v.as_str())
                            .map(|s| s.to_string()),
                        title: tags
                            .and_then(|t| t.get("title"))
                            .and_then(|v| v.as_str())
                            .map(|s| s.to_string()),
                    });
                }
                _ => {}
            }
        }
    }

    Ok(MediaInfo {
        file_path,
        file_name,
        file_size,
        format: format_name,
        format_long_name,
        duration,
        bitrate,
        video_streams,
        audio_streams,
        subtitle_streams,
        metadata,
    })
}

/// 解析帧率字符串 (如 "30000/1001")
fn parse_frame_rate(fps_str: &str) -> f64 {
    let parts: Vec<&str> = fps_str.split('/').collect();
    if parts.len() == 2 {
        let num: f64 = parts[0].parse().unwrap_or(0.0);
        let den: f64 = parts[1].parse().unwrap_or(1.0);
        if den != 0.0 {
            return num / den;
        }
    }
    fps_str.parse().unwrap_or(0.0)
}

/// 轨道信息用于抽取和混流
#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
pub struct TrackSpec {
    /// 源文件路径
    pub file_path: String,
    /// 轨道索引（在原始文件中的索引）
    pub track_index: u32,
    /// 轨道类型 (video, audio, subtitle)
    pub track_type: String,
    /// 输出文件扩展名（用于抽取）
    pub output_ext: Option<String>,
}

/// 抽取轨道结果
#[derive(Debug, Clone, serde::Serialize)]
pub struct ExtractResult {
    pub success: bool,
    pub output_paths: Vec<String>,
    pub error: Option<String>,
}

/// 抽取轨道
#[command]
pub async fn extract_tracks(
    app: AppHandle,
    task_id: String,
    ffmpeg_path: String,
    input_path: String,
    tracks: Vec<TrackSpec>,
    output_dir: String,
    copy_codec: bool,
) -> Result<ExtractResult, String> {
    use std::path::Path;

    let file_stem = Path::new(&input_path)
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("output");

    let mut output_paths = Vec::new();
    let total_tracks = tracks.len();
    let app_clone = app.clone();
    let task_id_clone = task_id.clone();

    for (idx, track) in tracks.iter().enumerate() {
        // 确定输出扩展名
        let ext = track
            .output_ext
            .clone()
            .unwrap_or_else(|| match track.track_type.as_str() {
                "video" => "mp4".to_string(),
                "audio" => "aac".to_string(),
                "subtitle" => "srt".to_string(),
                _ => "bin".to_string(),
            });

        let output_path = format!(
            "{}\\{}_{}_track{}.{}",
            output_dir, file_stem, track.track_type, track.track_index, ext
        );

        let mut args = vec![
            "-y".to_string(),
            "-i".to_string(),
            input_path.clone(),
            "-map".to_string(),
            format!("0:{}", track.track_index),
        ];

        if copy_codec {
            args.push("-c".to_string());
            args.push("copy".to_string());
        }

        args.push(output_path.clone());

        let mut cmd = Command::new(&ffmpeg_path);
        cmd.args(&args)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::piped());

        #[cfg(target_os = "windows")]
        {
            use std::os::windows::process::CommandExt;
            const CREATE_NO_WINDOW: u32 = 0x08000000;
            cmd.creation_flags(CREATE_NO_WINDOW);
        }

        let child = cmd.spawn().map_err(|e| format!("无法启动 FFmpeg: {}", e))?;
        let output = child
            .wait_with_output()
            .map_err(|e| format!("等待进程失败: {}", e))?;

        if !output.status.success() {
            return Err(format!(
                "抽取轨道 {} 失败: {}",
                track.track_index,
                String::from_utf8_lossy(&output.stderr)
            ));
        }

        output_paths.push(output_path);

        // 发送进度
        let progress = ((idx + 1) as f32 / total_tracks as f32) * 100.0;
        let _ = app_clone.emit(
            "extract-progress",
            serde_json::json!({
                "task_id": task_id_clone,
                "progress": progress,
                "current": idx + 1,
                "total": total_tracks
            }),
        );
    }

    Ok(ExtractResult {
        success: true,
        output_paths,
        error: None,
    })
}

/// 混流结果
#[derive(Debug, Clone, serde::Serialize)]
pub struct MixResult {
    pub success: bool,
    pub output_path: Option<String>,
    pub output_size: Option<u64>,
    pub error: Option<String>,
}

/// 混流多个轨道到一个文件
#[command]
pub async fn mix_streams(
    app: AppHandle,
    task_id: String,
    ffmpeg_path: String,
    tracks: Vec<TrackSpec>,
    output_path: String,
    copy_codec: bool,
) -> Result<MixResult, String> {
    // 收集所有唯一的输入文件
    let mut input_files: Vec<String> = Vec::new();
    for track in &tracks {
        if !input_files.contains(&track.file_path) {
            input_files.push(track.file_path.clone());
        }
    }

    let mut args = vec!["-y".to_string()];

    // 添加所有输入文件
    for file in &input_files {
        args.push("-i".to_string());
        args.push(file.clone());
    }

    // 添加映射
    for track in &tracks {
        let file_index = input_files
            .iter()
            .position(|f| f == &track.file_path)
            .unwrap_or(0);
        args.push("-map".to_string());
        args.push(format!("{}:{}", file_index, track.track_index));
    }

    // 编码设置
    if copy_codec {
        args.push("-c".to_string());
        args.push("copy".to_string());
    }

    args.push(output_path.clone());

    let task_id_clone = task_id.clone();
    let app_clone = app.clone();

    // 获取第一个输入的时长
    let duration = get_video_duration(&ffmpeg_path, &input_files[0]);

    let result = thread::spawn(move || {
        let mut cmd = Command::new(&ffmpeg_path);
        cmd.args(&args)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::piped());

        #[cfg(target_os = "windows")]
        {
            use std::os::windows::process::CommandExt;
            const CREATE_NO_WINDOW: u32 = 0x08000000;
            cmd.creation_flags(CREATE_NO_WINDOW);
        }

        let mut child = cmd.spawn().map_err(|e| format!("无法启动 FFmpeg: {}", e))?;
        let stderr = child.stderr.take().ok_or("无法获取 stderr")?;

        let mut reader = BufReader::new(stderr);
        let mut buffer = Vec::new();
        let mut byte = [0u8; 1];

        loop {
            match reader.read(&mut byte) {
                Ok(0) => break,
                Ok(_) => {
                    if byte[0] == b'\r' || byte[0] == b'\n' {
                        if !buffer.is_empty() {
                            let line = String::from_utf8_lossy(&buffer).to_string();
                            if let Some(progress) =
                                parse_ffmpeg_progress(&line, duration, &task_id_clone)
                            {
                                let _ = app_clone.emit("mix-progress", &progress);
                            }
                            buffer.clear();
                        }
                    } else {
                        buffer.push(byte[0]);
                    }
                }
                Err(_) => break,
            }
        }

        let status = child.wait().map_err(|e| format!("等待进程失败: {}", e))?;

        if status.success() {
            let output_size = std::fs::metadata(&output_path).ok().map(|m| m.len());
            Ok(MixResult {
                success: true,
                output_path: Some(output_path),
                output_size,
                error: None,
            })
        } else {
            Err("混流失败".to_string())
        }
    })
    .join()
    .map_err(|_| "线程执行失败".to_string())?;

    result
}

/// 拼接结果
#[derive(Debug, Clone, serde::Serialize)]
pub struct ConcatResult {
    pub success: bool,
    pub output_path: Option<String>,
    pub output_size: Option<u64>,
    pub error: Option<String>,
}

/// 拼接多个视频文件
#[command]
pub async fn concat_videos(
    app: AppHandle,
    task_id: String,
    ffmpeg_path: String,
    input_paths: Vec<String>,
    output_path: String,
    use_filter: bool,
) -> Result<ConcatResult, String> {
    let task_id_clone = task_id.clone();
    let app_clone = app.clone();

    // 计算总时长
    let total_duration: f64 = input_paths
        .iter()
        .filter_map(|p| get_video_duration(&ffmpeg_path, p))
        .sum();

    let result = if use_filter {
        // 使用 filter_complex 方式（支持不同格式）
        let mut args = vec!["-y".to_string()];

        for path in &input_paths {
            args.push("-i".to_string());
            args.push(path.clone());
        }

        // 构建 filter_complex
        let n = input_paths.len();
        let mut filter = String::new();
        for i in 0..n {
            filter.push_str(&format!("[{}:v][{}:a]", i, i));
        }
        filter.push_str(&format!("concat=n={}:v=1:a=1[outv][outa]", n));

        args.push("-filter_complex".to_string());
        args.push(filter);
        args.push("-map".to_string());
        args.push("[outv]".to_string());
        args.push("-map".to_string());
        args.push("[outa]".to_string());
        args.push(output_path.clone());

        run_ffmpeg_with_progress(
            &ffmpeg_path,
            &args,
            total_duration,
            &task_id_clone,
            &app_clone,
            "concat-progress",
        )
    } else {
        // 使用 concat demuxer 方式（更快，但要求格式一致）
        let temp_list = std::env::temp_dir().join(format!("concat_{}.txt", task_id));
        let mut list_content = String::new();
        for path in &input_paths {
            // 转义路径中的特殊字符
            let escaped_path = path.replace('\\', "/").replace("'", "'\\''");
            list_content.push_str(&format!("file '{}'\n", escaped_path));
        }
        std::fs::write(&temp_list, &list_content)
            .map_err(|e| format!("无法创建临时文件列表: {}", e))?;

        let args = vec![
            "-y".to_string(),
            "-f".to_string(),
            "concat".to_string(),
            "-safe".to_string(),
            "0".to_string(),
            "-i".to_string(),
            temp_list.to_string_lossy().to_string(),
            "-c".to_string(),
            "copy".to_string(),
            output_path.clone(),
        ];

        let result = run_ffmpeg_with_progress(
            &ffmpeg_path,
            &args,
            total_duration,
            &task_id_clone,
            &app_clone,
            "concat-progress",
        );

        // 清理临时文件
        let _ = std::fs::remove_file(&temp_list);

        result
    };

    result.map(|_| {
        let output_size = std::fs::metadata(&output_path).ok().map(|m| m.len());
        ConcatResult {
            success: true,
            output_path: Some(output_path),
            output_size,
            error: None,
        }
    })
}

/// 运行 FFmpeg 并发送进度事件
fn run_ffmpeg_with_progress(
    ffmpeg_path: &str,
    args: &[String],
    duration: f64,
    task_id: &str,
    app: &AppHandle,
    event_name: &str,
) -> Result<(), String> {
    let mut cmd = Command::new(ffmpeg_path);
    cmd.args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped());

    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x08000000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }

    let mut child = cmd.spawn().map_err(|e| format!("无法启动 FFmpeg: {}", e))?;
    let stderr = child.stderr.take().ok_or("无法获取 stderr")?;

    let mut reader = BufReader::new(stderr);
    let mut buffer = Vec::new();
    let mut byte = [0u8; 1];

    loop {
        match reader.read(&mut byte) {
            Ok(0) => break,
            Ok(_) => {
                if byte[0] == b'\r' || byte[0] == b'\n' {
                    if !buffer.is_empty() {
                        let line = String::from_utf8_lossy(&buffer).to_string();
                        if let Some(progress) =
                            parse_ffmpeg_progress(&line, Some(duration), task_id)
                        {
                            let _ = app.emit(event_name, &progress);
                        }
                        buffer.clear();
                    }
                } else {
                    buffer.push(byte[0]);
                }
            }
            Err(_) => break,
        }
    }

    let status = child.wait().map_err(|e| format!("等待进程失败: {}", e))?;

    if status.success() {
        Ok(())
    } else {
        Err("FFmpeg 执行失败".to_string())
    }
}

// ============================================================================
// 设置持久化
// ============================================================================

use crate::types::settings::AppSettings;
use crate::types::transcode::TranscodePreset;
use std::fs;
use std::path::PathBuf;

/// 获取应用数据目录
fn get_app_data_dir(app: &AppHandle) -> Result<PathBuf, String> {
    app.path()
        .app_data_dir()
        .map_err(|e| format!("无法获取应用数据目录: {}", e))
}

/// 获取预设目录
fn get_presets_dir(app: &AppHandle) -> Result<PathBuf, String> {
    let mut path = get_app_data_dir(app)?;
    path.push("presets");
    if !path.exists() {
        fs::create_dir_all(&path).map_err(|e| format!("无法创建预设目录: {}", e))?;
    }
    Ok(path)
}

/// 加载应用设置
#[command]
pub fn load_settings(app: AppHandle) -> Result<Option<AppSettings>, String> {
    let mut path = get_app_data_dir(&app)?;
    path.push("settings.json");

    if !path.exists() {
        return Ok(None);
    }

    let content = fs::read_to_string(&path).map_err(|e| format!("读取设置文件失败: {}", e))?;

    let settings: AppSettings =
        serde_json::from_str(&content).map_err(|e| format!("解析设置失败: {}", e))?;

    Ok(Some(settings))
}

/// 保存应用设置
#[command]
pub fn save_settings(app: AppHandle, settings: AppSettings) -> Result<(), String> {
    let mut path = get_app_data_dir(&app)?;

    // 确保目录存在
    if !path.exists() {
        fs::create_dir_all(&path).map_err(|e| format!("无法创建数据目录: {}", e))?;
    }

    path.push("settings.json");

    let content =
        serde_json::to_string_pretty(&settings).map_err(|e| format!("序列化设置失败: {}", e))?;

    fs::write(&path, content).map_err(|e| format!("写入设置文件失败: {}", e))?;

    Ok(())
}

// ============================================================================
// 预设管理
// ============================================================================

/// 获取所有预设
#[command]
pub fn get_presets(app: AppHandle) -> Result<Vec<TranscodePreset>, String> {
    let presets_dir = get_presets_dir(&app)?;
    let mut presets = Vec::new();

    let entries = fs::read_dir(&presets_dir).map_err(|e| format!("读取预设目录失败: {}", e))?;

    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().map_or(false, |ext| ext == "json") {
            if let Ok(content) = fs::read_to_string(&path) {
                if let Ok(preset) = serde_json::from_str::<TranscodePreset>(&content) {
                    presets.push(preset);
                }
            }
        }
    }

    Ok(presets)
}

/// 保存预设
#[command]
pub fn save_preset(app: AppHandle, preset: TranscodePreset) -> Result<(), String> {
    let mut path = get_presets_dir(&app)?;
    path.push(format!("{}.json", preset.id));

    let content =
        serde_json::to_string_pretty(&preset).map_err(|e| format!("序列化预设失败: {}", e))?;

    fs::write(&path, content).map_err(|e| format!("保存预设失败: {}", e))?;

    Ok(())
}

/// 删除预设
#[command]
pub fn delete_preset(app: AppHandle, preset_id: String) -> Result<(), String> {
    let mut path = get_presets_dir(&app)?;
    path.push(format!("{}.json", preset_id));

    if path.exists() {
        fs::remove_file(&path).map_err(|e| format!("删除预设失败: {}", e))?;
    }

    Ok(())
}

/// 导出预设为 JSON 字符串（用于分享）
#[command]
pub fn export_preset(app: AppHandle, preset_id: String) -> Result<String, String> {
    let mut path = get_presets_dir(&app)?;
    path.push(format!("{}.json", preset_id));

    let content = fs::read_to_string(&path).map_err(|e| format!("读取预设失败: {}", e))?;

    Ok(content)
}

/// 导入预设（从 JSON 字符串）
#[command]
pub fn import_preset(app: AppHandle, json_content: String) -> Result<TranscodePreset, String> {
    let mut preset: TranscodePreset =
        serde_json::from_str(&json_content).map_err(|e| format!("解析预设失败: {}", e))?;

    // 生成新 ID 避免冲突
    preset.id = format!("imported_{}", chrono::Utc::now().timestamp_millis());

    // 保存预设
    save_preset(app, preset.clone())?;

    Ok(preset)
}

/// 打开预设目录
#[command]
pub fn open_presets_folder(app: AppHandle) -> Result<String, String> {
    let path = get_presets_dir(&app)?;
    Ok(path.to_string_lossy().to_string())
}
