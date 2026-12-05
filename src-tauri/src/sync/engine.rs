use std::error::Error;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use dirs;

use crate::config::LocalConfig;
use crate::db::paths::{resolve_paths, CONFIG_FILE_NAME, DB_FILE_NAME};

use super::checkpoint;
use super::mirror;
use super::snapshot;

/// 与 tauri.conf.json 的 identifier 保持一致
pub const APP_IDENTIFIER: &str = "com.taurisqliteskeleton";

/// 同步方向与动作
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SyncCommand {
    Push,
    Pull,
    Checkpoint,
}

impl SyncCommand {
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "push" => Some(Self::Push),
            "pull" => Some(Self::Pull),
            "checkpoint" => Some(Self::Checkpoint),
            _ => None,
        }
    }
}

/// 解析应用数据根目录（identifier 目录）
fn app_base_dir() -> Result<PathBuf, Box<dyn Error>> {
    let data = dirs::data_dir().ok_or("无法解析应用数据目录")?;
    Ok(data.join(APP_IDENTIFIER))
}

/// 库文件的 WAL 副档路径
fn sidecar_paths(db_path: &Path) -> [PathBuf; 2] {
    [
        PathBuf::from(format!("{}-wal", db_path.to_string_lossy())),
        PathBuf::from(format!("{}-shm", db_path.to_string_lossy())),
    ]
}

/// 读取文件修改时间
fn mtime(path: &Path) -> Option<SystemTime> {
    fs::metadata(path).and_then(|m| m.modified()).ok()
}

/// 列出目录下的文件名（仅文件）
fn read_dir_names(dir: &Path) -> Vec<String> {
    fs::read_dir(dir)
        .map(|entries| {
            entries
                .filter_map(|e| e.ok())
                .filter(|e| e.path().is_file())
                .filter_map(|e| e.file_name().to_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_default()
}

/// 命令行确认
fn confirm(prompt: &str) -> bool {
    println!("{prompt} (y/N)");
    let mut input = String::new();
    if io::stdin().read_line(&mut input).is_err() {
        return false;
    }
    matches!(input.trim().to_ascii_lowercase().as_str(), "y" | "yes")
}

/// 同步入口
pub async fn run(command: SyncCommand, yes: bool) -> Result<(), Box<dyn Error>> {
    let base_dir = app_base_dir()?;
    let resolved = resolve_paths(&base_dir)?;
    let local_db = match resolved.target.file_path() {
        Some(path) => path.to_path_buf(),
        None => return Err("内存库不支持同步".into()),
    };

    if command == SyncCommand::Checkpoint {
        checkpoint::checkpoint(&local_db).await?;
        println!("checkpoint 完成");
        return Ok(());
    }

    let config = LocalConfig::load(&resolved.config_path);
    let remote_dir = PathBuf::from(config.effective_remote_data_dir());

    match command {
        SyncCommand::Push => {
            push(
                &base_dir,
                &local_db,
                &remote_dir,
                &resolved.config_path,
                yes,
            )
            .await
        }
        SyncCommand::Pull => {
            pull(
                &base_dir,
                &local_db,
                &remote_dir,
                &resolved.config_path,
                yes,
            )
            .await
        }
        SyncCommand::Checkpoint => unreachable!(),
    }
}

/// 复制库文件（含副档）；stage 为真时先写临时文件再替换，避免失败丢目标库
fn copy_db_files(src: &Path, dest: &Path, stage: bool) -> Result<(), Box<dyn Error>> {
    if let Some(parent) = dest.parent() {
        fs::create_dir_all(parent)?;
    }
    let copy_one = |from: &Path, to: &Path| -> Result<(), Box<dyn Error>> {
        if stage {
            let tmp = PathBuf::from(format!("{}.partial", to.to_string_lossy()));
            fs::copy(from, &tmp)?;
            fs::rename(&tmp, to)?;
        } else {
            fs::copy(from, to)?;
        }
        Ok(())
    };
    copy_one(src, dest)?;
    for suffix in ["-wal", "-shm"] {
        let from = PathBuf::from(format!("{}{suffix}", src.to_string_lossy()));
        if from.exists() {
            let to = PathBuf::from(format!("{}{suffix}", dest.to_string_lossy()));
            copy_one(&from, &to)?;
        }
    }
    Ok(())
}

/// push：本地库 → 云盘新快照
async fn push(
    base_dir: &Path,
    local_db: &Path,
    remote_dir: &Path,
    config_path: &Path,
    yes: bool,
) -> Result<(), Box<dyn Error>> {
    if !local_db.exists() {
        return Err(format!("本地库不存在: {}", local_db.display()).into());
    }
    if sidecar_paths(local_db).iter().any(|p| p.exists()) {
        eprintln!("警告：本地存在 -wal/-shm，应用可能仍在运行");
        if !yes {
            return Err("已中止，请先关闭应用或执行 checkpoint".into());
        }
    }

    fs::create_dir_all(remote_dir)?;
    // 先镜像非受管文件（资产、附件等），主库与配置随后单独处理
    mirror::mirror(base_dir, remote_dir)?;
    let remote_names = read_dir_names(remote_dir);

    if let Some(latest) = snapshot::pick_latest(&remote_names) {
        let remote_latest = remote_dir.join(&latest);
        if let (Some(local_t), Some(remote_t)) = (mtime(local_db), mtime(&remote_latest)) {
            if remote_t > local_t {
                eprintln!("警告：云盘快照比本地新，push 后将成为云盘最新，后续 pull 会拉回此份");
                if !yes && !confirm("确认仍要 push？") {
                    return Ok(());
                }
            }
        }
    }

    let name = snapshot::allocate_name(|candidate| remote_dir.join(candidate).exists());
    let dest = remote_dir.join(&name);
    println!("推送快照: {} -> {}", local_db.display(), dest.display());
    copy_db_files(local_db, &dest, false)?;

    for old in snapshot::prunable(&read_dir_names(remote_dir), snapshot::SNAPSHOT_KEEP) {
        let old_path = remote_dir.join(&old);
        for suffix in ["", "-wal", "-shm"] {
            let p = PathBuf::from(format!("{}{suffix}", old_path.to_string_lossy()));
            let _ = fs::remove_file(p);
        }
    }

    let remote_config = remote_dir.join(CONFIG_FILE_NAME);
    fs::copy(config_path, &remote_config)?;
    println!("同步完成");
    Ok(())
}

/// pull：云盘最新快照 → 本地库
async fn pull(
    base_dir: &Path,
    local_db: &Path,
    remote_dir: &Path,
    config_path: &Path,
    yes: bool,
) -> Result<(), Box<dyn Error>> {
    if !remote_dir.exists() {
        return Err(format!("云盘目录不存在: {}", remote_dir.display()).into());
    }
    let names = read_dir_names(remote_dir);
    let remote_db = match snapshot::pick_latest(&names) {
        Some(name) => remote_dir.join(name),
        None => {
            let legacy = remote_dir.join(DB_FILE_NAME);
            if legacy.exists() {
                legacy
            } else {
                return Err("云盘上没有任何快照".into());
            }
        }
    };

    if sidecar_paths(&remote_db).iter().any(|p| p.exists()) {
        eprintln!("警告：云盘快照带 -wal/-shm（上次未关闭应用就同步）");
        if !yes {
            return Err("已中止".into());
        }
    }

    if let (Some(local_t), Some(remote_t)) = (mtime(local_db), mtime(&remote_db)) {
        if local_t > remote_t {
            eprintln!("警告：本地比云盘新，pull 将覆盖本地");
            if !yes && !confirm("确认仍要 pull？") {
                return Ok(());
            }
        }
    }

    if !yes
        && !confirm(&format!(
            "pull 将覆盖本地 {}，是否继续？",
            local_db.display()
        ))
    {
        return Ok(());
    }

    if let Some(parent) = local_db.parent() {
        fs::create_dir_all(parent)?;
    }
    // 先镜像非受管资产（云盘 → 本地），再替换主库
    mirror::mirror(remote_dir, base_dir)?;
    copy_db_files(&remote_db, local_db, true)?;

    // 合并配置：云盘上的 remoteDataDir 写回本机
    let remote_config = remote_dir.join(CONFIG_FILE_NAME);
    if remote_config.exists() {
        let incoming = LocalConfig::load(&remote_config);
        let mut local = LocalConfig::load(config_path);
        if let Some(remote_dir_value) = incoming.remote_data_dir_nonempty() {
            local.remote_data_dir = remote_dir_value.to_string();
        }
        local.save(config_path)?;
    }

    println!("同步完成");
    Ok(())
}
