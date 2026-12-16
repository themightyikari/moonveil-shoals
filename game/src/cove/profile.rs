//! Private Cove settings. Import Studio once, then keep the two installations independent.
//! Only the settings model crosses this boundary. Process snapshots, live counts, camera
//! poses, temporary render scaling and device availability do not belong in the profile.

use crate::{
    app::{Core, Options},
    scene::Reef,
    sys::settings::Settings,
    tune::{
        self, CAP, DENSITY, DYNAMIC, ENABLE, FG, NR, OUTPUT, PASSES, RENDER, RT_ON, SCALE, STAGE,
        STRUCTURE, TONE,
    },
};
use std::{
    fs, io,
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

const SETTINGS: &str = "settings-v1.txt";
const PRESETS: &str = "presets.json";
const PIN: &str = "wallpaper-dlss5.txt";

fn directory() -> Option<PathBuf> {
    std::env::var_os("LOCALAPPDATA").map(|dir| PathBuf::from(dir).join("Moonveil Cove"))
}

pub(crate) fn presets_path() -> Option<PathBuf> {
    // Rendering checks may exercise menu hit targets too. The checks never
    // open the user's slot library, even if they navigate into the Save page.
    if cfg!(test)
        || std::env::args_os()
            .any(|a| a == "--verify-wallpaper" || a == "--verify-window" || a == "--cove-review")
    {
        return None;
    }
    directory().map(|dir| dir.join(PRESETS))
}

fn defaults(opts: &Options) -> Settings {
    // Fresh installs use Vivid Pre, one neural pass, dynamic wallpaper interpolation
    // and 720p input scaled to the display. The presenter negotiates actual support.
    let mut t = opts.tune;
    for (key, value) in [
        (SCALE, 50),
        (OUTPUT, 0),
        (RENDER, 4),
        (CAP, 30),
        (DYNAMIC, 1),
        (FG, 2),
        (ENABLE, 1),
        (NR, 100),
        (STRUCTURE, 100),
        (TONE, 100),
        (PASSES, 1),
        (STAGE, 1),
        (RT_ON, 1),
    ] {
        t.0[key] = value;
    }
    Settings {
        tune: t,
        reef: Reef::Moonveil,
        panel: false,
        tod: Some(3),
        ..Default::default()
    }
}

fn put(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let tmp = path.with_extension(format!("{}.tmp", std::process::id()));
    fs::write(&tmp, bytes)?;
    fs::rename(tmp, path)
}

fn read_settings(path: &Path) -> io::Result<Settings> {
    let text = fs::read_to_string(path)?;
    if !text.lines().any(|l| l.starts_with("tune=")) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "Missing aquarium tuning",
        ));
    }
    Ok(Settings::parse(&text))
}

fn load_or_import(dir: &Path, studio: Option<&Path>, fresh: &Settings) -> io::Result<Settings> {
    let target = dir.join(SETTINGS);
    match read_settings(&target) {
        Ok(s) => return Ok(s),
        Err(e) if e.kind() == io::ErrorKind::NotFound => {}
        Err(e) => return Err(e),
    }
    fs::create_dir_all(dir)?;
    let mut first = fresh.clone();
    if let Some(old) = studio {
        if let Ok(previous) = read_settings(&old.join("settings.txt")) {
            first = previous;
            // The explorable volume needs residents behind the opening camera too.
            // Preserve Cove's initial population only on the first migration.
            first.tune.0[DENSITY] = fresh.tune.0[DENSITY];
            first.reef = Reef::Moonveil;
            first.layout.rows = 0;
            first.panel = false;
            eprintln!("Imported Studio graphics, lighting, creatures and scene memories into Cove");
        }
        // Preserve legacy slot lengths verbatim. The Studio library decoder upgrades
        // them in memory and validates them before any preset is applied.
        for name in [PRESETS, PIN] {
            let dst = dir.join(name);
            let src = old.join(name);
            if !dst.try_exists()? && src.try_exists()? {
                put(&dst, &fs::read(src)?)?;
            }
        }
    }
    put(&target, first.to_text().as_bytes())?;
    Ok(first)
}

fn snapshot(core: &Core) -> Settings {
    let dock = &core.hud.dock;
    let mut extras = dock.extras();
    // Live census changes and guide navigation must never trigger an autosave.
    let looks = extras.creatures.looks;
    extras.creatures = Default::default();
    extras.creatures.looks = looks;
    Settings {
        extras,
        layout: dock.floating.layout,
        tune: dock.tune,
        reef: Reef::Moonveil,
        glow: core.studio.glow,
        garden: core.studio.garden,
        life: core.studio.life,
        labels: core.hud.labels,
        panel: false,
        tod: core.tod(),
        ..Default::default()
    }
}

const INTERVAL: Duration = Duration::from_millis(300);

pub(super) struct Profile {
    file: Option<PathBuf>,
    saved: Settings,
    pending: Option<Settings>,
    next: Instant,
}

impl Profile {
    pub(super) fn load(opts: &mut Options, wallpaper: bool, persist: bool) -> Self {
        let fresh = defaults(opts);
        let mut s = fresh.clone();
        let mut file = None;
        if let Some(dir) = directory().filter(|_| persist) {
            let old =
                std::env::var_os("APPDATA").map(|p| PathBuf::from(p).join("PC Aquarium Studio"));
            match load_or_import(&dir, old.as_deref(), &fresh) {
                Ok(profile) => {
                    file = Some(dir.join(SETTINGS));
                    s = profile;
                    if wallpaper {
                        // A wallpaper pin supplies only the neural fields. The regular
                        // display, lighting, ray and pacing preferences remain intact.
                        tune::wallpaper_default(&mut s.tune);
                    }
                }
                Err(e) => eprintln!("Cove profile unavailable. Session settings only. {e}"),
            }
        }
        opts.extras = s.extras.clone();
        opts.layout = s.layout;
        opts.tune = s.tune;
        opts.studio.reef = Reef::Moonveil;
        opts.studio.glow = s.glow;
        opts.studio.garden = s.garden;
        opts.studio.life = s.life;
        opts.labels = s.labels;
        opts.hour = None;
        opts.tod = s.tod;
        opts.panel = false;
        opts.scale = Some(s.tune.factor(SCALE));
        Self {
            file,
            saved: s,
            pending: None,
            next: Instant::now(),
        }
    }

    pub(super) fn update(&mut self, core: &Core) {
        if self.file.is_none() || Instant::now() < self.next {
            return;
        }
        self.next = Instant::now() + INTERVAL;
        self.record(snapshot(core), false);
    }

    pub(super) fn flush(&mut self, core: &Core) {
        if self.file.is_some() {
            self.record(snapshot(core), true);
        }
    }

    fn record(&mut self, state: Settings, flush: bool) {
        let Some(path) = &self.file else { return };
        if state == self.saved {
            self.pending = None;
        } else if !flush && self.pending.as_ref() != Some(&state) {
            // Wait for the same snapshot twice while a slider is moving.
            self.pending = Some(state);
        } else {
            match put(path, state.to_text().as_bytes()) {
                Ok(()) => {
                    self.saved = state;
                    self.pending = None;
                }
                Err(e) => {
                    eprintln!("Could not save Cove tuning. Retrying in 10 seconds. {e}");
                    self.next = Instant::now() + Duration::from_secs(10);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cove::options;
    use crate::tune::{BLOOM, FISH, RT_SAMPLES};
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn diagnostic_profile_is_isolated_and_starts_with_720p_vivid_pre() {
        let mut opts = options(false);
        let profile = Profile::load(&mut opts, true, false);
        assert!(profile.file.is_none());
        assert!(presets_path().is_none());
        assert!(!opts.demo && !opts.panel);
        assert_eq!(opts.studio.reef, Reef::Moonveil);
        assert_eq!(opts.hour, None);
        assert_eq!(opts.tod, Some(3));
        let t = opts.tune;
        assert_eq!(t.neural(), [1, 100, 100, 100, 1, 1, 1]);
        assert_eq!(t.0[RT_ON], 1);
        for screen in [(1920, 1080), (2560, 1440)] {
            let out = t.target(screen, true);
            assert_eq!(out, screen);
            assert_eq!(t.scene(out), (1280, 720));
        }
    }

    #[test]
    fn migrate_once_debounce_then_restore_without_touching_studio() {
        let tmp = std::env::temp_dir().join(format!(
            "cove-profile-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let studio = tmp.join("legacy");
        let cove = tmp.join("cove");
        fs::create_dir_all(&studio).unwrap();
        let mut opts = options(false);
        let base = defaults(&opts);
        let mut old = base.clone();
        old.reef = Reef::Ruins;
        old.tune.0[DENSITY] = 20;
        old.tune.0[FISH] = 48;
        old.tune.0[OUTPUT] = 7;
        old.tune.0[RT_SAMPLES] = 2;
        old.tune.0[BLOOM] = 85;
        old.layout.rows = 2;
        old.extras.volume = 25;
        old.extras.link.limit = 15;
        let original = old.to_text();
        fs::write(studio.join("settings.txt"), &original).unwrap();
        fs::write(studio.join(PIN), b"2").unwrap();
        let presets = serde_json::json!({
            "DLSS 5": [null, ["Vivid pre", &old.tune.0[..30]], null, null, null, null]
        })
        .to_string();
        fs::write(studio.join(PRESETS), &presets).unwrap();

        let initial = load_or_import(&cove, Some(&studio), &base).unwrap();
        assert_eq!(initial.reef, Reef::Moonveil);
        assert_eq!(initial.layout.rows, 0);
        assert_eq!(initial.tune.0[DENSITY], base.tune.0[DENSITY]);
        assert_eq!(initial.tune.0[FISH], 48);
        assert_eq!(initial.tune.0[BLOOM], 85);
        assert_eq!(initial.extras, old.extras);
        assert_eq!(initial.tune.target((1920, 1080), true), (2560, 1440));
        assert_eq!(initial.tune.scene((2560, 1440)), (1280, 720));
        assert_eq!(fs::read_to_string(cove.join(PRESETS)).unwrap(), presets);
        assert_eq!(fs::read(cove.join(PIN)).unwrap(), b"2");

        let mut p = Profile::load(&mut opts, true, false);
        p.file = Some(cove.join(SETTINGS));
        p.saved = initial.clone();
        let mut changed = initial.clone();
        changed.tune.0[DENSITY] = 55;
        changed.tune.0[PASSES] = 2;
        changed.tune.0[STAGE] = 2;
        changed.glow = false;
        changed.tod = Some(2);
        p.record(changed.clone(), false);
        assert_eq!(read_settings(&cove.join(SETTINGS)).unwrap(), initial);
        p.record(changed.clone(), false);
        assert_eq!(read_settings(&cove.join(SETTINGS)).unwrap(), changed);
        changed.tune.0[RT_ON] = 0;
        p.record(changed.clone(), true);
        fs::write(cove.join(PIN), b"0").unwrap();
        let next = load_or_import(&cove, Some(&studio), &base).unwrap();
        assert_eq!(next, changed);
        assert_eq!(fs::read(cove.join(PIN)).unwrap(), b"0");
        assert_eq!(fs::read(studio.join(PIN)).unwrap(), b"2");
        assert_eq!(
            fs::read_to_string(studio.join("settings.txt")).unwrap(),
            original
        );
        assert_eq!(fs::read_to_string(studio.join(PRESETS)).unwrap(), presets);
        fs::remove_dir_all(tmp).unwrap();
    }
}
