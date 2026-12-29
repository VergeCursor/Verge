include!("../../src/config.rs");
const EDGES: [&str; 4] = ["right", "left", "bottom", "top"];
pub fn save(c: Config) -> std::io::Result<()> {
    let path = std::env::current_exe()?.with_file_name("ipad.conf");
    let tmp = path.with_extension("conf.new");
    std::fs::write(
        &tmp,
        format!(
            "edge={}\nsensitivity={}\nscroll={}\nreverse={}\nwidth={}\nheight={}\naudio={}\nclipboard={}\nvolume={}\nstart_paused={}\npause_sharing={}\nctrl_command={}\nhide_keyboard={}\n",
            EDGES[c.edge as usize],
            c.speed,
            c.scroll,
            c.reverse,
            c.width,
            c.height,
            c.audio,
            c.clipboard,
            c.volume,
            c.start_paused,
            c.pause_sharing,
            c.ctrl_command,
            c.hide_keyboard
        ),
    )?;
    std::fs::rename(tmp, path)
}
