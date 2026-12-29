#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Config {
    pub edge: u8,
    pub speed: f64,
    pub volume: u8,
    pub scroll: f64,
    pub reverse: bool,
    pub start_paused: bool,
    pub pause_sharing: bool,
    pub ctrl_command: bool,
    pub hide_keyboard: bool,
    pub audio: bool,
    pub clipboard: bool,
    pub width: f64,
    pub height: f64,
}
impl Config {
    pub fn sharing_enabled(self, paused: bool) -> bool {
        (self.clipboard || self.audio) && !(paused && self.pause_sharing)
    }
    pub fn load() -> Option<Self> {
        let p = std::env::current_exe().ok()?.with_file_name("ipad.conf");
        if !p.try_exists().ok()? {
            return Self::parse("");
        }
        Self::parse(&std::fs::read_to_string(p).ok()?)
    }
    pub fn parse(contents: &str) -> Option<Self> {
        let mut cfg = Self {
            edge: 0,
            speed: 1.,
            volume: 100,
            scroll: 1.,
            reverse: false,
            start_paused: false,
            pause_sharing: false,
            ctrl_command: true,
            hide_keyboard: true,
            audio: false,
            clipboard: false,
            width: 1366.,
            height: 1024.,
        };
        for line in contents.trim_start_matches('\u{feff}').lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let (k, v) = line.split_once('=')?;
            match k.trim() {
                "edge" => {
                    cfg.edge = match v.trim() {
                        "right" => 0,
                        "left" => 1,
                        "bottom" => 2,
                        "top" => 3,
                        _ => return None,
                    }
                }
                "volume" => cfg.volume = v.trim().parse::<u8>().ok()?.min(100),
                "sensitivity" => cfg.speed = v.trim().parse().ok()?,
                "scroll" => cfg.scroll = v.trim().parse().ok()?,
                "audio" => cfg.audio = v.trim().parse().ok()?,
                "clipboard" => cfg.clipboard = v.trim().parse().ok()?,
                "start_paused" => cfg.start_paused = v.trim().parse().ok()?,
                "pause_sharing" => cfg.pause_sharing = v.trim().parse().ok()?,
                "hide_keyboard" => cfg.hide_keyboard = v.trim().parse().ok()?,
                "ctrl_command" => cfg.ctrl_command = v.trim().parse().ok()?,
                "reverse" => cfg.reverse = v.trim().parse().ok()?,
                "width" => cfg.width = v.trim().parse().ok()?,
                "height" => cfg.height = v.trim().parse().ok()?,
                _ => return None,
            }
        }
        ((0.1..=4.).contains(&cfg.scroll)
            && (0.1..=8.).contains(&cfg.speed)
            && (300.0..=10000.).contains(&cfg.width)
            && (300.0..=10000.).contains(&cfg.height))
        .then_some(cfg)
    }
}

#[cfg(test)]
mod config_tests {
    use super::Config;

    #[test]
    fn sharing_requires_opt_in() {
        let defaults = Config::parse("").unwrap();
        assert!(!defaults.audio && !defaults.clipboard);
        let cfg = Config::parse("\u{feff}# local\nclipboard = true\nvolume=220").unwrap();
        assert!(cfg.clipboard && !cfg.audio);
        assert_eq!(cfg.volume, 100);
    }

    #[test]
    fn pause_behavior_is_opt_in() {
        let cfg = Config::parse("audio=true").unwrap();
        assert!(cfg.ctrl_command && !cfg.start_paused && cfg.sharing_enabled(true));
        let cfg = Config::parse(
            "clipboard=true\nstart_paused=true\npause_sharing=true\nctrl_command=false",
        )
        .unwrap();
        assert!(cfg.start_paused && !cfg.ctrl_command);
        assert!(!cfg.sharing_enabled(true));
        assert!(cfg.sharing_enabled(false));
    }
    #[test]
    fn hide_keyboard_defaults_on_for_existing_profiles() {
        assert!(Config::parse("ctrl_command=false").unwrap().hide_keyboard);
        assert!(!Config::parse("hide_keyboard=false").unwrap().hide_keyboard);
        assert!(Config::parse("hide_keyboard=yes").is_none());
    }
    #[test]
    fn rejects_invalid_settings() {
        for value in [
            "edge=center",
            "sensitivity=NaN",
            "scroll=0",
            "audio=yes",
            "width=0",
            "unknown=true",
        ] {
            assert!(Config::parse(value).is_none());
        }
    }
}
