//! Runs `linux/install.sh` in a made-up home folder, with a made-up systemctl that only writes down what it was asked.

use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const ID: &str = "io.github.lutralutraq77.FileDrop";

fn write(path: &Path, text: &str) {
    std::fs::write(path, text).unwrap();
    std::fs::set_permissions(path, PermissionsExt::from_mode(0o755)).unwrap();
}

/// A home folder with a space in its name.
fn home(name: &str, systemd: bool) -> PathBuf {
    let home = std::env::temp_dir().join(format!("file drop {name} {}", std::process::id()));
    _ = std::fs::remove_dir_all(&home);
    for dir in ["built", "tools"] {
        std::fs::create_dir_all(home.join(dir)).unwrap();
    }
    write(&home.join("built/file-drop-window"), "window");
    write(&home.join("built/file-drop-background"), "background");
    let systemctl = if systemd {
        "#!/bin/sh\n[ $2 = show-environment ] || echo \"$@\" >>\"$HOME/asked\"\n"
    } else {
        "#!/bin/sh\nexit 1\n"
    };
    write(&home.join("tools/systemctl"), systemctl);
    home
}

fn install(home: &Path, options: &[&str]) -> Output {
    let path = format!("{}:{}", home.join("tools").display(), std::env::var("PATH").unwrap());
    Command::new("bash")
        .arg(concat!(env!("CARGO_MANIFEST_DIR"), "/../../linux/install.sh"))
        .args(options)
        .env("HOME", home)
        .env("PATH", path)
        .env("XDG_RUNTIME_DIR", home.join("run"))
        .env("FILE_DROP_BUILT", home.join("built"))
        .env_remove("XDG_DATA_HOME")
        .env_remove("XDG_CONFIG_HOME")
        .output()
        .unwrap()
}

fn installed(home: &Path) -> [PathBuf; 5] {
    [
        home.join(".local/bin/file-drop-window"),
        home.join(".local/bin/file-drop-background"),
        home.join(".config/systemd/user/file-drop.service"),
        home.join(format!(".local/share/applications/{ID}.desktop")),
        home.join(format!(".local/share/icons/hicolor/scalable/apps/{ID}.svg")),
    ]
}

#[test]
fn it_installs_updates_and_removes() {
    let home = home("all", true);
    // Twice: the second time is an update.
    for text in ["window", "newer window"] {
        write(&home.join("built/file-drop-window"), text);
        let run = install(&home, &[]);
        assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
        let files = installed(&home);
        assert_eq!(std::fs::read_to_string(&files[0]).unwrap(), text);
        assert!(files.iter().all(|f| f.exists()));
    }
    let [window, background, service, entry, _] = installed(&home);
    assert_eq!(window.metadata().unwrap().permissions().mode() & 0o777, 0o755);
    let service = std::fs::read_to_string(service).unwrap();
    assert!(service.contains(&format!("ExecStart=\"{}\"\n", background.display())), "{service}");
    let entry = std::fs::read_to_string(entry).unwrap();
    assert!(entry.contains(&format!("Exec=\"{}\"\n", window.display())), "{entry}");
    let asked = std::fs::read_to_string(home.join("asked")).unwrap();
    assert!(
        asked.contains(
            "--user enable file-drop.service\n--user stop file-drop.service\n--user start file-drop.service\n"
        ),
        "{asked}"
    );

    write(&home.join(".local/bin/other"), "not ours");
    let run = install(&home, &["--remove"]);
    assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
    assert!(installed(&home).iter().all(|f| !f.exists()));
    assert!(home.join(".local/bin/other").exists());
    let asked = std::fs::read_to_string(home.join("asked")).unwrap();
    assert!(asked.contains("--user disable file-drop.service\n--user stop file-drop.service\n"), "{asked}");
    std::fs::remove_dir_all(home).unwrap();
}

#[test]
fn without_systemd_it_says_how_to_start_it() {
    let home = home("sway", false);
    // One that a window or Sway started. The update has to end it, or it would go on as the old version.
    std::fs::create_dir(home.join("run")).unwrap();
    let mut old = Command::new(env!("CARGO_BIN_EXE_file-drop-background"))
        .env("XDG_RUNTIME_DIR", home.join("run"))
        .spawn()
        .unwrap();
    let there = || std::fs::read_to_string(home.join("run/file-drop/lock")).is_ok_and(|pid| pid.ends_with('\n'));
    while !there() {
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    let run = install(&home, &[]);
    assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
    use std::os::unix::process::ExitStatusExt;
    assert_eq!(old.wait().unwrap().signal(), Some(15), "it was ended");
    assert!(installed(&home).iter().all(|f| f.exists()));
    assert!(String::from_utf8_lossy(&run.stdout).contains("exec "));
    assert_eq!(install(&home, &["--remvoe"]).status.code(), Some(2));
    assert!(installed(&home).iter().all(|f| f.exists()), "a mistyped word changes nothing");
    std::fs::remove_dir_all(home).unwrap();
}
