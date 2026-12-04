use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub enum Action {
    Key { vk: u32, down: bool },
    Button { btn: u8, down: bool }, // 0=L 1=R 2=M 3=X1 4=X2
    Move { x: i32, y: i32 },
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug)]
pub struct RecEvent {
    pub t_us: u64,
    pub action: Action,
}

pub const REC_IDLE: u8 = 0;
pub const REC_RECORDING: u8 = 1;
pub const REC_PLAYING: u8 = 2;

fn path() -> PathBuf {
    let mut p = dirs::config_dir().unwrap_or_else(|| PathBuf::from("."));
    p.push("RazeClicker");
    p.push("recording.json");
    p
}

pub fn load() -> Vec<RecEvent> {
    std::fs::read_to_string(path())
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

pub fn save(track: &[RecEvent]) -> std::io::Result<()> {
    use std::io::Write;

    let data = serde_json::to_vec(track).map_err(std::io::Error::other)?;
    let target = path();
    std::fs::create_dir_all(target.parent().unwrap())?;
    let tmp = target.with_extension("tmp");
    let result = (|| {
        let mut f = std::fs::File::create(&tmp)?;
        f.write_all(&data)?;
        f.sync_all()?;
        drop(f);
        std::fs::rename(&tmp, &target)
    })();
    if result.is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
    result
}
