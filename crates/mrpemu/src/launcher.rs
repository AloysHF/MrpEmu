//! GUI launcher used when `mrpemu` is started without command-line arguments.
//!
//! Any argument (including `--help`, `--version`, a game path, or a headless
//! flag) keeps the existing CLI path untouched. Only the bare executable opens
//! the shared [`emu_shell`] window, which spawns this same executable with
//! explicit CLI arguments.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

use clap::CommandFactory;
use emu_shell::{ArgCategory, ArgSpec, FirmwareState, LaunchRequest, LauncherSpec, SystemDirMode};

/// Open the launcher window.
pub fn run() -> anyhow::Result<()> {
    emu_shell::run(launcher_spec()).map_err(anyhow::Error::msg)
}

fn launcher_spec() -> LauncherSpec {
    LauncherSpec {
        app_id: "mrpemu",
        window_title: "MrpEmu 启动器".to_string(),
        heading: "MrpEmu 启动器".to_string(),
        intro: "选择 MRP 应用后启动。命令行用法保持不变：mrpemu --help。".to_string(),
        models: Vec::new(),
        default_model: None,
        system_dir_mode: SystemDirMode::Optional,
        default_system_dir: PathBuf::new(),
        system_dir_label: "系统目录（可选）".to_string(),
        firmware_hint: "可选：存放 Mythroad 插件（plugins/）和字体（system/）等设备文件；\
                        留空时从应用所在目录查找，缺失文件会被跳过并使用内置资源。"
            .to_string(),
        game_label: "MRP 应用 (.mrp)".to_string(),
        game_extensions: vec!["mrp".to_string()],
        allow_launch_without_game: false,
        game_accepts_directory: false,
        args: cli_arg_specs(),
        firmware_check: firmware_state,
        build_args,
    }
}

struct ArgMeta {
    help: &'static str,
    value_hint: Option<&'static str>,
    category: ArgCategory,
}

fn arg_meta(long: &str) -> Option<ArgMeta> {
    let (help, value_hint, category) = match long {
        "scale" => (
            "手机屏幕的正整数缩放倍数（默认 1，原生像素）",
            Some("整数"),
            ArgCategory::Interactive,
        ),
        "system-dir" => (
            "由上方「系统目录（可选）」设置",
            Some("目录"),
            ArgCategory::Managed,
        ),
        "resolution" => (
            "模拟屏幕分辨率：auto 或 WIDTHxHEIGHT（例如 320x480）",
            Some("auto 或 WxH"),
            ArgCategory::Interactive,
        ),
        "headless" => ("不打开窗口运行", None, ArgCategory::Batch),
        "frames" => ("无窗口模式运行的帧数", Some("帧数"), ArgCategory::Batch),
        "instruction-limit" => (
            "启动及无窗口帧的访客指令总数预算，0 表示不限（仅无窗口和截图运行生效）",
            Some("指令数"),
            ArgCategory::Batch,
        ),
        "screenshot" => (
            "保存呈现帧的 PNG 并退出（隐含无窗口）",
            Some("PNG 路径"),
            ArgCategory::Batch,
        ),
        "screenshot-frames" => ("截图前运行的帧数", Some("帧数"), ArgCategory::Batch),
        "volume" => (
            "播放音量百分比（0–100）",
            Some("0–100"),
            ArgCategory::Interactive,
        ),
        "persist-dir" => (
            "访客创建文件的持久化目录（运行前加载，结束时写回）",
            Some("目录"),
            ArgCategory::Interactive,
        ),
        "load-state" => (
            "在首帧前恢复机器快照（必须为此应用包保存）",
            Some("快照文件"),
            ArgCategory::Interactive,
        ),
        "save-state" => (
            "结束时写出机器快照（最后一帧后或关闭窗口时）",
            Some("快照文件"),
            ArgCategory::Interactive,
        ),
        "press" => (
            "在指定帧按下手机按键（frame:key，可重复；仅无窗口和截图运行生效）",
            Some("FRAME:KEY"),
            ArgCategory::Batch,
        ),
        "virtual-keypad" => (
            "在游戏屏幕周围显示可交互的手机键盘",
            None,
            ArgCategory::Interactive,
        ),
        "remap" => (
            "将访客按键重新映射为主机按键（GUEST_KEY:KEY，可重复）",
            Some("GUEST_KEY:KEY"),
            ArgCategory::Interactive,
        ),
        "verbose" => ("输出调试日志", None, ArgCategory::Interactive),
        _ => return None,
    };
    Some(ArgMeta {
        help,
        value_hint,
        category,
    })
}

/// Build the launcher's option list from the real CLI definition so the
/// picker, autocomplete and validation never drift from `mrpemu --help`.
fn cli_arg_specs() -> Vec<ArgSpec> {
    let command = crate::Args::command();
    let mut specs = Vec::new();
    for arg in command.get_arguments() {
        let id = arg.get_id().as_str();
        if arg.is_positional() || arg.is_hide_set() || matches!(id, "help" | "version") {
            continue;
        }
        let Some(long) = arg.get_long() else {
            continue;
        };
        let meta = arg_meta(long);
        let takes_value = arg.get_action().takes_values();
        let category = meta
            .as_ref()
            .map(|meta| meta.category)
            .unwrap_or(ArgCategory::Interactive);
        let value_name = if takes_value {
            Some(
                meta.as_ref()
                    .and_then(|meta| meta.value_hint)
                    .map(str::to_string)
                    .or_else(|| {
                        arg.get_value_names()
                            .and_then(|names| names.first())
                            .map(|name| name.to_string())
                    })
                    .unwrap_or_else(|| id.to_ascii_uppercase()),
            )
        } else {
            None
        };
        let choices = arg
            .get_possible_values()
            .into_iter()
            .filter(|value| !value.is_hide_set())
            .map(|value| value.get_name().to_string())
            .collect();
        let default = arg
            .get_default_values()
            .first()
            .map(|value| value.to_string_lossy().into_owned())
            .filter(|value| !value.is_empty());
        let help = meta
            .as_ref()
            .map(|meta| meta.help.to_string())
            .or_else(|| arg.get_help().map(|help| help.to_string()))
            .unwrap_or_default();
        let multiple = matches!(
            arg.get_action(),
            clap::ArgAction::Append | clap::ArgAction::Count
        );
        specs.push(ArgSpec {
            long: long.to_string(),
            short: arg.get_short(),
            takes_value,
            value_name,
            choices,
            default,
            multiple,
            help,
            category,
        });
    }
    specs
}

fn firmware_state(_model_id: &str, _system_dir: &Path) -> FirmwareState {
    FirmwareState::NotRequired
}

fn build_args(request: &LaunchRequest) -> Vec<OsString> {
    let mut args = Vec::new();
    if let Some(game) = &request.game_file {
        args.push(game.as_os_str().to_os_string());
    }
    if !request.system_dir.as_os_str().is_empty() {
        args.push(OsString::from("--system-dir"));
        args.push(request.system_dir.as_os_str().to_os_string());
    }
    args
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn build_args_maps_request_and_omits_empty_system_dir() {
        let with_dir = LaunchRequest {
            model: None,
            system_dir: PathBuf::from("D:/device-files"),
            game_file: Some(PathBuf::from("D:/apps/demo.mrp")),
            firmware_only: false,
        };
        assert_eq!(
            build_args(&with_dir),
            vec![
                OsString::from("D:/apps/demo.mrp"),
                OsString::from("--system-dir"),
                OsString::from("D:/device-files"),
            ]
        );

        let without_dir = LaunchRequest {
            system_dir: PathBuf::new(),
            ..with_dir
        };
        assert_eq!(
            build_args(&without_dir),
            vec![OsString::from("D:/apps/demo.mrp")]
        );
    }

    #[test]
    fn arg_specs_cover_every_cli_option() {
        let specs = cli_arg_specs();
        let mut cli_longs: Vec<String> = crate::Args::command()
            .get_arguments()
            .filter(|arg| !arg.is_positional() && !arg.is_hide_set())
            .filter_map(|arg| arg.get_long().map(str::to_string))
            .filter(|long| long != "help" && long != "version")
            .collect();
        cli_longs.sort();
        let mut spec_longs: Vec<String> = specs.iter().map(|spec| spec.long.clone()).collect();
        spec_longs.sort();
        assert_eq!(spec_longs, cli_longs);

        let scale = specs
            .iter()
            .find(|spec| spec.long == "scale")
            .expect("--scale missing");
        assert_eq!(scale.category, ArgCategory::Interactive);
        assert_eq!(scale.default.as_deref(), Some("1"));

        let system_dir = specs
            .iter()
            .find(|spec| spec.long == "system-dir")
            .expect("--system-dir missing");
        assert_eq!(system_dir.category, ArgCategory::Managed);

        let resolution = specs
            .iter()
            .find(|spec| spec.long == "resolution")
            .expect("--resolution missing");
        assert_eq!(resolution.default.as_deref(), Some("auto"));

        let headless = specs
            .iter()
            .find(|spec| spec.long == "headless")
            .expect("--headless missing");
        assert_eq!(headless.category, ArgCategory::Batch);

        let instruction_limit = specs
            .iter()
            .find(|spec| spec.long == "instruction-limit")
            .expect("--instruction-limit missing");
        assert_eq!(instruction_limit.category, ArgCategory::Batch);
        assert_eq!(instruction_limit.default.as_deref(), Some("512000000"));

        let screenshot = specs
            .iter()
            .find(|spec| spec.long == "screenshot")
            .expect("--screenshot missing");
        assert_eq!(screenshot.short, Some('S'));
        assert_eq!(screenshot.category, ArgCategory::Batch);
        assert!(screenshot.help.contains("PNG"), "{}", screenshot.help);

        let press = specs
            .iter()
            .find(|spec| spec.long == "press")
            .expect("--press missing");
        assert!(press.multiple);
        assert_eq!(press.category, ArgCategory::Batch);
        assert_eq!(press.value_name.as_deref(), Some("FRAME:KEY"));

        let volume = specs
            .iter()
            .find(|spec| spec.long == "volume")
            .expect("--volume missing");
        assert_eq!(volume.category, ArgCategory::Interactive);
        assert_eq!(volume.default.as_deref(), Some("100"));

        let remap = specs
            .iter()
            .find(|spec| spec.long == "remap")
            .expect("--remap missing");
        assert!(remap.multiple);
        assert_eq!(remap.category, ArgCategory::Interactive);

        let verbose = specs
            .iter()
            .find(|spec| spec.long == "verbose")
            .expect("--verbose missing");
        assert_eq!(verbose.short, Some('v'));
        assert_eq!(verbose.category, ArgCategory::Interactive);
    }

    #[test]
    fn launcher_spec_exposes_optional_system_dir_and_empty_models() {
        let spec = launcher_spec();
        assert_eq!(spec.app_id, "mrpemu");
        assert_eq!(spec.system_dir_mode, SystemDirMode::Optional);
        assert!(spec.models.is_empty());
        assert_eq!(spec.default_model, None);
        assert!(spec.default_system_dir.as_os_str().is_empty());
        assert!(!spec.game_accepts_directory);
        assert!(!spec.allow_launch_without_game);
        assert!(
            spec.firmware_hint.contains("可选"),
            "{}",
            spec.firmware_hint
        );
        assert_eq!(
            (spec.firmware_check)("anything", Path::new("missing")),
            FirmwareState::NotRequired
        );
        assert_eq!(
            firmware_state("anything", Path::new("missing")),
            FirmwareState::NotRequired
        );
    }
}
