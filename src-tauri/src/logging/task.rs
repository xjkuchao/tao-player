use super::build_log_path;
use crate::config::LoggingConfig;
use anyhow::{Context, Result};
use chrono::{Duration as ChronoDuration, Local, NaiveDate};
use flate2::write::GzEncoder;
use flate2::Compression;
use std::fs::{self, File, OpenOptions};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;
use tracing::error;

/// 启动日志维护后台线程: 定期清理 + 午夜翻滚
pub(super) fn spawn_log_maintenance_task(config: LoggingConfig, rotate_requested: Arc<AtomicBool>) {
    std::thread::Builder::new()
        .name("log-maintenance".to_string())
        .spawn(move || {
            if let Err(err) = ensure_current_log_file(&config) {
                error!("初始化当前日志文件失败: {}", err);
            }
            if let Err(err) = cleanup_logs(&config) {
                error!("启动时清理日志失败: {}", err);
            }

            let check_interval = Duration::from_secs(config.cleanup_interval_seconds.min(60));
            let mut last_cleanup = std::time::Instant::now();
            let mut last_date = Local::now().date_naive();

            loop {
                std::thread::sleep(check_interval);

                let now_date = Local::now().date_naive();

                // 日期翻滚: 跨天时触发
                if now_date != last_date {
                    if let Err(err) = rotate_current_log(&config) {
                        error!("日志翻滚失败: {}", err);
                    } else {
                        rotate_requested.store(true, Ordering::Release);
                    }
                    last_date = now_date;
                }

                // 定期清理
                if last_cleanup.elapsed().as_secs() >= config.cleanup_interval_seconds {
                    if let Err(err) = cleanup_logs(&config) {
                        error!("清理日志失败: {}", err);
                    }
                    last_cleanup = std::time::Instant::now();
                }
            }
        })
        .ok();
}

fn ensure_current_log_file(config: &LoggingConfig) -> Result<()> {
    let directory = Path::new(&config.directory);
    fs::create_dir_all(directory)?;
    let today = Local::now().date_naive();
    let current_path = build_log_path(directory, &config.file_prefix, today);
    OpenOptions::new()
        .create(true)
        .append(true)
        .open(&current_path)
        .with_context(|| format!("创建当前日志文件失败: {}", current_path.display()))?;
    Ok(())
}

fn rotate_current_log(config: &LoggingConfig) -> Result<()> {
    let directory = Path::new(&config.directory);
    fs::create_dir_all(directory)?;

    let today = Local::now().date_naive();
    let current_path = build_log_path(directory, &config.file_prefix, today);
    OpenOptions::new()
        .create(true)
        .append(true)
        .open(&current_path)
        .with_context(|| format!("创建当前日期日志文件失败: {}", current_path.display()))?;

    Ok(())
}

/// 清理过期日志, 压缩历史日志
fn cleanup_logs(config: &LoggingConfig) -> Result<()> {
    let directory = Path::new(&config.directory);
    if !directory.exists() {
        return Ok(());
    }

    let today = Local::now().date_naive();
    let cutoff = today - ChronoDuration::days(config.retention_days);

    for entry in fs::read_dir(directory)? {
        let entry = entry?;
        let file_name = entry.file_name().to_string_lossy().to_string();
        let file_path = entry.path();

        let parsed = parse_rotated_log_name(&file_name, &config.file_prefix);
        let (date, compressed) = match parsed {
            Some(value) => value,
            None => continue,
        };

        if date < cutoff {
            let _ = fs::remove_file(&file_path);
            continue;
        }

        if config.compress_history && !compressed && date < today {
            let _ = compress_to_gz(&file_path);
        }
    }

    Ok(())
}

fn compress_to_gz(path: &Path) -> Result<()> {
    let gz_path = PathBuf::from(format!("{}.gz", path.display()));
    if gz_path.exists() {
        return Ok(());
    }

    let mut input =
        File::open(path).with_context(|| format!("打开待压缩日志失败: {}", path.display()))?;
    let output = File::create(&gz_path)
        .with_context(|| format!("创建压缩日志失败: {}", gz_path.display()))?;
    let mut encoder = GzEncoder::new(output, Compression::default());

    let mut buf = [0u8; 8 * 1024];
    loop {
        let n = input.read(&mut buf)?;
        if n == 0 {
            break;
        }
        encoder.write_all(&buf[..n])?;
    }

    encoder.finish()?;
    fs::remove_file(path).with_context(|| format!("删除已压缩日志失败: {}", path.display()))?;
    Ok(())
}

fn parse_rotated_log_name(file_name: &str, prefix: &str) -> Option<(NaiveDate, bool)> {
    let with_prefix = file_name.strip_prefix(prefix)?;
    let with_dot = with_prefix.strip_prefix('.')?;

    if let Some(date_part) = with_dot.strip_suffix(".log") {
        let date = parse_date(date_part)?;
        return Some((date, false));
    }

    if let Some(date_part) = with_dot.strip_suffix(".log.gz") {
        let date = parse_date(date_part)?;
        return Some((date, true));
    }

    None
}

fn parse_date(value: &str) -> Option<NaiveDate> {
    if value.len() != 10 {
        return None;
    }
    NaiveDate::parse_from_str(value, "%Y-%m-%d").ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn test_parse_rotated_log_name() {
        let prefix = "tao-player";

        let parsed = parse_rotated_log_name("tao-player.2026-02-22.log", prefix);
        assert_eq!(
            parsed,
            NaiveDate::from_ymd_opt(2026, 2, 22).map(|d| (d, false))
        );

        let parsed = parse_rotated_log_name("tao-player.2026-02-22.log.gz", prefix);
        assert_eq!(
            parsed,
            NaiveDate::from_ymd_opt(2026, 2, 22).map(|d| (d, true))
        );

        let parsed = parse_rotated_log_name("tao-player.log", prefix);
        assert!(parsed.is_none());
    }

    #[test]
    fn test_ensure_current_log_file() {
        let dir = TempDir::new().expect("创建临时目录失败");
        let config = LoggingConfig {
            level: "info".to_string(),
            directory: dir.path().to_string_lossy().to_string(),
            file_prefix: "tao-player".to_string(),
            retention_days: 30,
            compress_history: true,
            cleanup_interval_seconds: 3600,
        };

        let result = ensure_current_log_file(&config);
        assert!(result.is_ok(), "创建当前日志文件失败: {:?}", result.err());

        let today = Local::now().date_naive();
        let path = build_log_path(Path::new(&config.directory), &config.file_prefix, today);
        assert!(path.exists(), "当前日志文件应存在");
    }
}
