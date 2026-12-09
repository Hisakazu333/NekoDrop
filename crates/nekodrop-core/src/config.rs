#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReceivePolicy {
    AlwaysAsk,
    AutoAcceptTrusted,
    BlockAll,
}

/// 跨网收件模式：默认关闭；Direct 纯打洞直连（零第三方）；Relay 经 n0 公共中继（仅密文，可见元数据）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IrohReceiveMode {
    Off,
    Direct,
    Relay,
}

impl IrohReceiveMode {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Off => "off",
            Self::Direct => "direct",
            Self::Relay => "relay",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "off" => Some(Self::Off),
            "direct" => Some(Self::Direct),
            "relay" => Some(Self::Relay),
            _ => None,
        }
    }
}

/// 远程工作区被控端设置：默认全部关闭。配对不代表允许远程访问；
/// 共享文件夹只能在本机选择，远程终端需要单独开启。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RemoteAccessHostConfig {
    pub enabled: bool,
    pub shared_root: Option<String>,
    pub terminal_enabled: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppConfig {
    pub device_name: String,
    pub receive_dir: String,
    pub receive_port: u16,
    pub launch_at_login: bool,
    pub tray_enabled: bool,
    pub discovery_enabled: bool,
    pub receive_policy: ReceivePolicy,
    /// 发送限速（KB/s），0 = 不限
    pub send_limit_kbps: u32,
    /// 接收后按发送设备名归档到子目录
    pub organize_receive_by_device: bool,
    /// 跨网收件（iroh）：off / direct / relay
    pub iroh_receive_mode: IrohReceiveMode,
    /// 远程工作区被控端：默认关闭
    pub remote_access: RemoteAccessHostConfig,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            device_name: "这台电脑".to_string(),
            receive_dir: "~/Downloads/NekoDrop".to_string(),
            receive_port: 45821,
            launch_at_login: false,
            tray_enabled: false,
            discovery_enabled: true,
            receive_policy: ReceivePolicy::AlwaysAsk,
            send_limit_kbps: 0,
            organize_receive_by_device: false,
            iroh_receive_mode: IrohReceiveMode::Off,
            remote_access: RemoteAccessHostConfig::default(),
        }
    }
}
