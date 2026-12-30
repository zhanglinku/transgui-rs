use crate::theme::ThemeTokens;
use core_model::TorrentStatus;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatusIconKind {
    Downloading,
    Seeding,
    Checking,
    Queued,
    Stopped,
    Error,
}

impl StatusIconKind {
    pub fn from_status(status: TorrentStatus) -> Self {
        match status {
            TorrentStatus::Downloading => Self::Downloading,
            TorrentStatus::Seeding => Self::Seeding,
            TorrentStatus::Checking => Self::Checking,
            TorrentStatus::CheckWait | TorrentStatus::DownloadWait | TorrentStatus::SeedWait => {
                Self::Queued
            }
            TorrentStatus::Stopped => Self::Stopped,
            TorrentStatus::Error => Self::Error,
        }
    }

    pub fn svg_asset_path(self) -> &'static str {
        match self {
            Self::Downloading => "assets/icons/downloading.svg",
            Self::Seeding => "assets/icons/seeding.svg",
            Self::Checking => "assets/icons/checking.svg",
            Self::Queued => "assets/icons/queued.svg",
            Self::Stopped => "assets/icons/stopped.svg",
            Self::Error => "assets/icons/error.svg",
        }
    }

    /// 获取该图标在当前皮肤下的圆形底色 HEX
    pub fn tint_color(self, theme: &ThemeTokens) -> u32 {
        match self {
            Self::Downloading => theme.status_downloading,
            Self::Seeding => theme.status_seeding,
            Self::Checking => theme.accent_primary,
            Self::Queued | Self::Stopped => theme.status_muted,
            Self::Error => theme.status_error,
        }
    }
}

pub const STATUS_ICON_SPECS: [StatusIconKind; 6] = [
    StatusIconKind::Downloading,
    StatusIconKind::Seeding,
    StatusIconKind::Checking,
    StatusIconKind::Queued,
    StatusIconKind::Stopped,
    StatusIconKind::Error,
];
