//! Moonveil Shoals, based on PC Aquarium by Ahmet Şahin.
#![allow(dead_code, unused_macros, unused_imports)]
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

// Tanılama çıktıları ve hata iletileri için iki dilli metin makroları. Her biri önce Türkçe,
// sonra İngilizce kalıbı alır: dil Türkçeyse Türkçesi, öteki bütün dillerde İngilizcesi yazılır.
// Arayüzün kendisi (panel, kartlar, bildirimler, simge menüsü) sekiz dildedir ve metinleri
// `lang` modülündeki çeviri tablosundan alır. Makrolar modüllerden önce tanımlanır ki bütün
// modüller kullanabilsin.

/// Tanılama satırı (stderr).
macro_rules! note {
    ($tr:literal, $en:literal $(, $arg:expr)* $(,)?) => {
        if $crate::sys::is_turkish() { eprintln!($tr $(, $arg)*) } else { eprintln!($en $(, $arg)*) }
    };
}

/// Çıktı satırı (stdout).
macro_rules! tell {
    ($tr:literal, $en:literal $(, $arg:expr)* $(,)?) => {
        if $crate::sys::is_turkish() { println!($tr $(, $arg)*) } else { println!($en $(, $arg)*) }
    };
}

/// Biçimlenmiş metin (`String`).
macro_rules! text2 {
    ($tr:literal, $en:literal $(, $arg:expr)* $(,)?) => {
        if $crate::sys::is_turkish() { format!($tr $(, $arg)*) } else { format!($en $(, $arg)*) }
    };
}

mod ambient;
mod app;
mod cove;
mod dive;
mod fish;
mod flags;
mod gfx;
mod hud;
mod island;
mod lang;
mod rtx;
mod scene;
mod sim;
mod streamline;
mod survey;
mod sys;
mod trace;
mod tune;
mod util;
mod valheim;
fn export_report(data:&str)->Result<(),String>{
    use std::io::Write;
    let mut args=std::env::args_os().skip(1);
    if args.any(|arg|arg=="--valheim-output"){
        let path=args.next().ok_or("Provide a new JSON output path")?;
        let mut file=std::fs::OpenOptions::new().write(true).create_new(true).open(&path)
            .map_err(|e|format!("Cannot create report {path:?}: {e}"))?;
        writeln!(file,"{data}").map_err(|e|e.to_string())
    } else {writeln!(std::io::stdout().lock(),"{data}").map_err(|e|e.to_string())}
}
mod artwork;
fn main() {
    if let Some(result)=valheim::cli(){
        if let Err(e)=result.and_then(|r|export_report(&r)){eprintln!("{e}");std::process::exit(2)}
        return
    }
    lang::set(Some(lang::Lang::En));
    let result = island::run();
    if let Err(e) = result {
        eprintln!("{e}");
        if !std::env::args().any(|s| matches!(s.as_str(), "--verify-window" | "--verify-wallpaper" |
            "--tour-frames" | "--survey" | "--cove-review" | "--cove-bench" | "--island-review" | "--island-film" | "--island-smoke")) {
            use windows_sys::Win32::UI::WindowsAndMessaging::{MessageBoxW, MB_ICONERROR, MB_OK};
            let wide = |s: &str| s.encode_utf16().chain(Some(0)).collect::<Vec<u16>>();
            unsafe {
                MessageBoxW(
                    std::ptr::null_mut(),
                    wide(&e).as_ptr(),
                    wide("Moonveil Shoals 45").as_ptr(),
                    MB_OK | MB_ICONERROR,
                );
            }
        }
        std::process::exit(1);
    }
}
