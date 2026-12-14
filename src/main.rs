use dirs::home_dir;
use regex::Regex;
use std::collections::HashMap;
use std::env;
use std::fs::{self, File};
use std::io::{BufRead, BufReader};
use std::path::PathBuf;
use std::process::{Command, Stdio};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().collect();
    if args.len() != 2 {
        eprintln!("Usage: {} <wallpaper_path>", args[0]);
        std::process::exit(1);
    }
    let wallpaper_path = &args[1];

    // awww set wallpaper
    Command::new("awww")
        .arg("img")
        .arg(wallpaper_path)
        .arg("--transition-type")
        .arg("wipe")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()?;

    // wal color gen
    Command::new("wal")
        .arg("-i")
        .arg(wallpaper_path)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()?;

    // load colors from wal for kitty/alacritty
    let kitty_colors_path = home_dir()
        .expect("Cannot find home directory")
        .join(".cache/wal/colors-kitty.conf");

    let file = File::open(&kitty_colors_path)?;
    let reader = BufReader::new(file);
    let re = Regex::new(r"^(foreground|background|cursor|color\d+)\s+(#[a-fA-F0-9]{6})")?;
    let mut colors: HashMap<String, String> = HashMap::new();
    for line in reader.lines() {
        if let Ok(line) = line {
            if let Some(caps) = re.captures(&line) {
                colors.insert(caps[1].to_string(), caps[2].to_string());
            }
        }
    }

    // update Alacritty
    let alacritty_path = home_dir()
        .expect("Cannot find home directory")
        .join(".config/alacritty/alacritty.toml");
    let original = fs::read_to_string(&alacritty_path)?;
    let mut filtered: Vec<&str> = Vec::new();
    let mut skip = false;
    for line in original.lines() {
        if line.trim().starts_with("[colors") {
            skip = true;
        } else if skip && line.trim().starts_with("[") {
            skip = false;
            filtered.push(line);
        } else if !skip {
            filtered.push(line);
        }
    }

    let toml_colors = format!(
        r#"[colors.primary]
background = "{}"
foreground = "{}"

[colors.normal]
black = "{}"
red = "{}"
green = "{}"
yellow = "{}"
blue = "{}"
magenta = "{}"
cyan = "{}"
white = "{}"

[colors.bright]
black = "{}"
red = "{}"
green = "{}"
yellow = "{}"
blue = "{}"
magenta = "{}"
cyan = "{}"
white = "{}"
"#,
        colors["background"],
        colors["foreground"],
        colors["color0"],
        colors["color1"],
        colors["color2"],
        colors["color3"],
        colors["color4"],
        colors["color5"],
        colors["color6"],
        colors["color7"],
        colors["color8"],
        colors["color9"],
        colors["color10"],
        colors["color11"],
        colors["color12"],
        colors["color13"],
        colors["color14"],
        colors["color15"]
    );

    let new_content = format!("{}\n{}", filtered.join("\n"), toml_colors);
    fs::write(&alacritty_path, new_content)?;
    println!("Alacritty config updated");

    // Hyprland Lua config update
    let hyprland_path = home_dir()
    .expect("Cannot find home directory")
    .join(".config/hypr/hyprland.lua");

    let original = fs::read_to_string(&hyprland_path)?;

    let fg_no_hash = &colors["foreground"][1..];

    let mut lines: Vec<String> = original
    .lines()
    .map(|s| s.to_string())
    .collect();

    let mut new_lines = Vec::new();
    let mut i = 0;

    while i < lines.len() {
        let line = &lines[i];

        // Update Thematics wallpaper
        if line.contains("-- Theseus") {
            new_lines.push(line.clone());
            i += 1;

            if i < lines.len()
                && lines[i].contains("thematics")
                && lines[i].contains("exec_cmd")
                {
                    new_lines.push(format!(
                        "hl.exec_cmd(\"~/World/Line/thematics/target/release/thematics {}\")",
                                           wallpaper_path
                    ));
                    i += 1;
                }

                continue;
        }

        // Update active and inactive borders (Achilles)
        if line.contains("-- Achilles") {
            new_lines.push(line.clone());
            i += 1;

            if i < lines.len()
                && lines[i].contains("active_border")
                {
                    new_lines.push(format!(
                        "            active_border = \"rgba({}99)\",",
                                           fg_no_hash
                    ));
                    i += 1;
                }

                if i < lines.len()
                    && lines[i].contains("inactive_border")
                    {
                        new_lines.push(format!(
                            "            inactive_border = \"rgba({}11)\",",
                                               fg_no_hash
                        ));
                        i += 1;
                    }

                    continue;
        }

        // Update shadow color (Hector)
        if line.contains("-- Hector") {
            new_lines.push(line.clone());
            i += 1;

            if i < lines.len() && lines[i].contains("color") {
                new_lines.push(format!(
                    "            color = \"rgba({}99)\",",
                                       fg_no_hash
                ));
                i += 1;
            }

            continue;
        }

        new_lines.push(line.clone());
        i += 1;
    }

    fs::write(&hyprland_path, new_lines.join("\n"))?;

    println!("Hyprland Lua config updated");

    // rofi
    let rofi_theme_path = PathBuf::from("/home/jupiter/.config/rofi/theme.rasi");
    let lines = fs::read_to_string(&rofi_theme_path)?;
    let lines: Vec<String> = lines.lines().map(|s| s.to_string()).collect();

    let mut start = None;
    let mut end = None;
    for (i, line) in lines.iter().enumerate() {
        if line.contains("Ajax") {
            start = Some(i);
        } else if line.contains("Tecmessa") {
            end = Some(i);
            break;
        }
    }

    if let (Some(start), Some(end)) = (start, end) {
        let mut updated: Vec<String> = Vec::new();
        updated.push("configuration {".to_string());
        updated.push(" show-icons: true;".to_string());
        updated.push(" display-drun: \"\";".to_string());
        updated.push(" disable-history: false;".to_string());
        updated.push("}".to_string());
        updated.push("".to_string());
        updated.push("* {".to_string());
        updated.push(lines[start].clone());
        updated.push(format!(" wal-bgd: {}99;", colors["background"]));
        updated.push(format!(" wal-cur: {}99;", colors["cursor"]));
        updated.push(format!(" wal-fgd: {};", colors["foreground"]));
        updated.push(format!(" wal-cmt: {};", colors["color8"]));
        updated.push(format!(" wal-cya: {};", colors["color6"]));
        updated.push(format!(" wal-grn: {};", colors["color2"]));
        updated.push(format!(" wal-ora: {};", colors["color9"]));
        updated.push(format!(" wal-pnk: {};", colors["color13"]));
        updated.push(format!(" wal-pur: {}CC;", colors["color5"]));
        updated.push(format!(" wal-red: {};", colors["color1"]));
        updated.push(format!(" wal-yel: {};", colors["color3"]));
        updated.extend_from_slice(&lines[end..]);
        fs::write(rofi_theme_path, updated.join("\n"))?;
        println!("Rofi theme updated");
    } else {
        println!("Could not find both Ajax and Tecmessa markers in Rofi theme.");
    }

    // highbar
    let highbar_theme_path =
        PathBuf::from("/home/jupiter/World/Line/HighBar/styles/themes/colors.scss");

    let fg = &colors["foreground"];
    let accent = &colors["color2"];
    let bg = &colors["background"];

    let highbar_theme = format!(
        r#"
    $bg-alpha2: 0.75;
    $fg-main: {};
    $fg-primary: rgba($fg-main, $bg-alpha2);
    $accent-hover: {};
    $bg-solid: {};
    $bg-alpha: 0.3;
    $bg-base: rgba($bg-solid, $bg-alpha);
    "#,
        fg, accent, bg
    );

    fs::write(&highbar_theme_path, highbar_theme)?;
    println!("HighBar colors.css updated");

    // reloads
    /*Command::new("hyprctl")
        .arg("reload")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()?;
    println!("Hyprland reloaded");

    Command::new("pkill")
        .arg("waybar")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()?;
    Command::new("waybar")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()?;
    println!("Waybar restarted");
    */

    /*Command::new("pkill")
        .arg("-f")
        .arg("nwg-dock-hyprland")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()?;
    Command::new("nwg-dock-hyprland")
        .args(["-i", "20", "-f", "-mb", "5", "-mr", "6", "-ml", "6", "-x", "-d", "-a", "start"])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()?;
    println!("nwg-dock-hyprland restarted");
    */

    Command::new("ags")
        .arg("quit")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()?;

    Command::new("ags")
        .arg("run")
        .arg("/home/jupiter/World/Line/HighBar/app.ts")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()?;

    println!("HighBar restarted");

    Ok(())
}
