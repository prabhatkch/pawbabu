pub fn play_native_chime() {
    std::thread::spawn(|| {
        #[cfg(target_os = "macos")]
        {
            let _ = std::process::Command::new("afplay")
                .arg("/System/Library/Sounds/Glass.aiff")
                .status();
        }

        #[cfg(target_os = "windows")]
        {
            use std::os::windows::process::CommandExt;
            const CREATE_NO_WINDOW: u32 = 0x08000000;
            let _ = std::process::Command::new("powershell")
                .args([
                    "-NoProfile",
                    "-WindowStyle",
                    "Hidden",
                    "-Command",
                    "[System.Media.SystemSounds]::Asterisk.Play()",
                ])
                .creation_flags(CREATE_NO_WINDOW)
                .status();
        }
    });
}
