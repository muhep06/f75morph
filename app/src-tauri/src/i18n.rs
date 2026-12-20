//! Tray and notification text. The window has its own locale files in `app/ui`.

use crate::dto::{DeviceState, LinkDto, ModeDto, Problem};

pub struct Text {
    pub this_computer: &'static str,
    pub auto_mode: &'static str,
    pub switch_now: &'static str,
    pub refresh: &'static str,
    pub start_at_login: &'static str,
    pub settings: &'static str,
    pub quit: &'static str,
    not_connected: &'static str,
    not_answering: &'static str,
    unreachable: &'static str,
    unknown_mode: &'static str,
    cable: &'static str,
}

pub const APP_NAME: &str = "F75 Morph";

const EN: Text = Text {
    this_computer: "This computer",
    auto_mode: "Automatic mode",
    switch_now: "Switch now",
    refresh: "Refresh",
    start_at_login: "Start at login",
    settings: "Settings…",
    quit: "Quit",
    not_connected: "F75 not connected",
    not_answering: "not answering (asleep?)",
    unreachable: "not reachable",
    unknown_mode: "mode unknown",
    cable: "Cable",
};

const TR: Text = Text {
    this_computer: "Bu bilgisayar",
    auto_mode: "Otomatik mod",
    switch_now: "Şimdi geç",
    refresh: "Yenile",
    start_at_login: "Açılışta başlat",
    settings: "Ayarlar…",
    quit: "Çıkış",
    not_connected: "F75 bağlı değil",
    not_answering: "cevap vermiyor (uyuyor olabilir)",
    unreachable: "ulaşılamıyor",
    unknown_mode: "mod bilinmiyor",
    cable: "Kablo",
};

pub fn current() -> &'static Text {
    match sys_locale::get_locale() {
        Some(l) if l.to_ascii_lowercase().starts_with("tr") => &TR,
        _ => &EN,
    }
}

impl Text {
    pub const fn mode(mode: ModeDto) -> &'static str {
        match mode {
            ModeDto::Windows => "Windows",
            ModeDto::Mac => "Mac",
            ModeDto::Android => "Android",
        }
    }

    const fn link(&self, link: LinkDto) -> &'static str {
        match link {
            LinkDto::Receiver => "2.4G",
            LinkDto::Bluetooth => "Bluetooth",
            LinkDto::Wired => self.cable,
        }
    }

    pub fn status(&self, state: &DeviceState) -> String {
        let Some(link) = state.link else {
            return self.not_connected.into();
        };
        let detail = match (state.problem, state.mode) {
            (Some(Problem::NotAnswering), _) => self.not_answering,
            (Some(Problem::Unreachable), _) => self.unreachable,
            (None, Some(mode)) => Self::mode(mode),
            (None, None) => self.unknown_mode,
        };
        format!("F75 · {} · {detail}", self.link(link))
    }

    pub fn tooltip(&self, state: &DeviceState) -> String {
        format!("{APP_NAME}\n{}", self.status(state))
    }
}
